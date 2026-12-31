// SPDX-License-Identifier: MIT
//! LBF Hub — find, launch and set up LBF tools. Optional: no tool needs it.
#![windows_subsystem = "windows"]

mod catalog;

use catalog::{TOOLS, Tool};
use lbf_core::{AppPaths, CommonSettings, ThemePref, ToolInfo, settings as cfg, single_instance};
use lbf_i18n::{Arg, num, tr, tr_args};
use lbf_ui::layout::Rect;
use lbf_ui::listview::Align;
use lbf_ui::theme::TextColor;
use lbf_ui::window::{self, WindowSpec};
use lbf_ui::{Ctl, Flow, Handler, ListView, NMHDR, Win};
use lbf_win::registry::{HKEY_CURRENT_USER, RegKey};
use std::path::PathBuf;
use windows::Win32::Foundation::{LPARAM, LRESULT};
use windows::Win32::UI::Controls::{NM_CUSTOMDRAW, NM_DBLCLK};

const TOOL: ToolInfo = ToolInfo { id: "hub", name: "LBF Hub", version: env!("CARGO_PKG_VERSION") };
const WINDOW_CLASS: &str = "LBF.Hub.Main";
const FTL: &[(&str, &str)] = &[("en", include_str!("../i18n/en/lbfhub.ftl")), ("fa", include_str!("../i18n/fa/lbfhub.ftl"))];
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

const ID_LIST: u16 = 100;
const ID_OPEN: u16 = 101;
const ID_STARTUP: u16 = 102;
const ID_GET: u16 = 103;
const ID_REFRESH: u16 = 104;
const ID_LANG_LABEL: u16 = 110;
const ID_LANG_BASE: u16 = 111; // 3 buttons
const ID_THEME_LABEL: u16 = 120;
const ID_THEME_BASE: u16 = 121; // 3 buttons
const ID_STATUS: u16 = 130;
const COL_STATUS: i32 = 2;
const MSG_SCANNED: u32 = lbf_ui::WM_TOOL + 1;

struct Row {
    tool: &'static Tool,
    path: Option<PathBuf>,
    version: String,
}

struct Ui {
    list: ListView,
    buttons: Vec<Ctl>,
    lang_label: Ctl,
    langs: Vec<Ctl>,
    theme_label: Ctl,
    themes: Vec<Ctl>,
    status: Ctl,
}

#[derive(Default)]
struct App {
    common: CommonSettings,
    rows: Vec<Row>,
    ui: Option<Ui>,
}

/// Where Windows remembers programs that were switched off in the Task Manager.
const APPROVED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

fn autostart(t: &Tool) -> bool {
    // An odd first byte means switched off.
    let approved = RegKey::open(HKEY_CURRENT_USER, APPROVED_KEY).ok().flatten().and_then(|k| k.get_binary(t.run_value()).ok().flatten());
    let off = approved.is_some_and(|b| b.first().is_some_and(|b| b & 1 == 1));
    !off && lbf_win::registry::read_string(HKEY_CURRENT_USER, RUN_KEY, t.run_value()).is_some()
}

fn set_autostart(t: &Tool, exe: &std::path::Path, on: bool) {
    if let Ok(k) = RegKey::create(HKEY_CURRENT_USER, RUN_KEY) {
        if on {
            let _ = k.set_string(t.run_value(), &format!("\"{}\" --background", exe.display()));
            if let Ok(a) = RegKey::create(HKEY_CURRENT_USER, APPROVED_KEY) {
                let _ = a.delete_value(t.run_value());
            }
        } else {
            let _ = k.delete_value(t.run_value());
        }
    }
}

impl App {
    fn ui(&self) -> &Ui {
        self.ui.as_ref().expect("created")
    }

    /// Scans on a worker thread (PATH and version resources can be slow); results arrive as MSG_SCANNED.
    fn rescan(&self, w: Win) {
        let ui = w.handle();
        std::thread::spawn(move || {
            let found: Vec<(Option<PathBuf>, String)> = TOOLS
                .iter()
                .map(|t| {
                    let path = catalog::locate(t);
                    let version = path.as_deref().map(catalog::version_of).unwrap_or_default();
                    (path, version)
                })
                .collect();
            ui.post(MSG_SCANNED, found);
        });
    }

    fn show_rows(&mut self, found: Vec<(Option<PathBuf>, String)>) {
        self.rows = TOOLS.iter().zip(found).map(|(tool, (path, version))| Row { tool, path, version }).collect();
        let ui = self.ui();
        let sel = ui.list.selected().first().copied();
        ui.list.clear();
        for r in &self.rows {
            let status = match &r.path {
                Some(_) => tr_args("status-installed", &[("version", Arg::from(lbf_i18n::ltr(&r.version)))]),
                None => tr("status-missing"),
            };
            let startup = if !r.tool.resident {
                tr("startup-na")
            } else if autostart(r.tool) {
                tr("startup-yes")
            } else {
                tr("startup-no")
            };
            let loc = r.path.as_ref().map(|p| lbf_i18n::ltr(&p.display().to_string())).unwrap_or_default();
            let i = ui.list.push_row(&[r.tool.name, &tr(&format!("desc-{}", r.tool.id)), &status, &startup, &loc]);
            ui.list.set_row_color(i, if r.path.is_some() { TextColor::Ok } else { TextColor::Muted });
        }
        if let Some(s) = sel {
            ui.list.select_only(s);
        }
        let installed = self.rows.iter().filter(|r| r.path.is_some()).count();
        ui.status.set_text(&tr_args("summary", &[("installed", Arg::Str(num(installed))), ("total", Arg::Str(num(self.rows.len())))]));
        self.update_buttons();
    }

    fn selected(&self) -> Option<&Row> {
        self.ui().list.selected().first().and_then(|&i| self.rows.get(i as usize))
    }

    fn update_buttons(&self) {
        let ui = self.ui();
        let r = self.selected();
        let installed = r.is_some_and(|r| r.path.is_some());
        ui.buttons[0].enable(installed);
        ui.buttons[1].enable(installed && r.is_some_and(|r| r.tool.resident));
        ui.buttons[2].enable(r.is_some());
        let lang = self.common.language.clone().unwrap_or_default();
        for (i, c) in ui.langs.iter().enumerate() {
            c.set_checked(match i {
                0 => lang.is_empty(),
                1 => lang == "en",
                _ => lang == "fa",
            });
        }
        for (i, c) in ui.themes.iter().enumerate() {
            c.set_checked(self.common.theme == [ThemePref::System, ThemePref::Light, ThemePref::Dark][i]);
        }
    }

    fn open_selected(&self) {
        if let Some(Row { path: Some(p), .. }) = self.selected() {
            let _ = lbf_win::process::shell_execute(None, "open", &p.display().to_string(), &[]);
        }
    }
}

impl Handler for App {
    fn on_create(&mut self, w: Win) {
        let list = ListView::create(w, ID_LIST);
        list.set_columns(&[
            (tr("col-tool"), w.s(120), Align::Start),
            (tr("col-what"), w.s(330), Align::Start),
            (tr("col-status"), w.s(130), Align::Start),
            (tr("col-startup"), w.s(130), Align::Start),
            (tr("col-location"), w.s(360), Align::Start),
        ]);
        let buttons = vec![
            Ctl::button(w, ID_OPEN, &tr("open")),
            Ctl::button(w, ID_STARTUP, &tr("toggle-startup")),
            Ctl::button(w, ID_GET, &tr("get")),
            Ctl::button(w, ID_REFRESH, &tr("refresh")),
        ];
        // Radio-like check boxes for shared preferences.
        let lang_label = Ctl::label(w, ID_LANG_LABEL, &format!("{}:", tr("language")));
        let langs = ["lang-system", "lang-en", "lang-fa"].iter().enumerate().map(|(i, k)| Ctl::checkbox(w, ID_LANG_BASE + i as u16, &tr(k), false)).collect();
        let theme_label = Ctl::label(w, ID_THEME_LABEL, &format!("{}:", tr("theme")));
        let themes =
            ["theme-system", "theme-light", "theme-dark"].iter().enumerate().map(|(i, k)| Ctl::checkbox(w, ID_THEME_BASE + i as u16, &tr(k), false)).collect();
        let status = Ctl::label(w, ID_STATUS, "");
        status.set_color(Some(TextColor::Muted));
        self.ui = Some(Ui { list, buttons, lang_label, langs, theme_label, themes, status });
        self.update_buttons();
        self.rescan(w);
    }

    fn layout(&mut self, w: Win, client: Rect) {
        let Some(ui) = &self.ui else { return };
        let mut f = Flow::new(client, w.dpi(), 12, 8);
        let lh = f.line_h();
        for b in &ui.buttons {
            f.place_auto(b);
        }
        f.newline();
        let lw = ui.lang_label.preferred_width() + f.s(6);
        f.place(&ui.lang_label, lw, lh);
        for c in &ui.langs {
            let cw = c.preferred_width() + f.s(8);
            f.place(c, cw, lh);
        }
        f.space(0);
        let tw = ui.theme_label.preferred_width() + f.s(6);
        f.x += f.s(16);
        f.place(&ui.theme_label, tw, lh);
        for c in &ui.themes {
            let cw = c.preferred_width() + f.s(8);
            f.place(c, cw, lh);
        }
        f.newline();
        let list_h = (client.h - f.y - lh - f.gap - f.s(12)).max(f.s(80));
        f.place_fill(&ui.list.ctl(), list_h);
        f.newline();
        f.place_fill(&ui.status, lh);
    }

    fn on_command(&mut self, w: Win, id: u16, _code: u16) {
        match id {
            ID_OPEN => self.open_selected(),
            ID_STARTUP => {
                if let Some(Row { tool, path: Some(p), .. }) = self.selected() {
                    set_autostart(tool, p, !autostart(tool));
                }
                self.rescan(w);
            }
            ID_GET => {
                if let Some(r) = self.selected() {
                    let _ = lbf_win::process::open_with_shell(&r.tool.repo_url());
                }
            }
            ID_REFRESH => self.rescan(w),
            id if (ID_LANG_BASE..ID_LANG_BASE + 3).contains(&id) => {
                self.common.language = match id - ID_LANG_BASE {
                    1 => Some("en".into()),
                    2 => Some("fa".into()),
                    _ => None,
                };
                let _ = cfg::save_common_and_notify(&self.common);
                self.update_buttons();
                self.ui().status.set_text(&tr("applied-language"));
            }
            id if (ID_THEME_BASE..ID_THEME_BASE + 3).contains(&id) => {
                self.common.theme = [ThemePref::System, ThemePref::Light, ThemePref::Dark][(id - ID_THEME_BASE) as usize];
                // Saving broadcasts to every LBF window, including this one.
                let _ = cfg::save_common_and_notify(&self.common);
                self.update_buttons();
                self.ui().status.set_text(&tr("applied-theme"));
                let _ = w;
            }
            _ => {}
        }
    }

    fn on_notify(&mut self, _w: Win, nm: &NMHDR, lparam: LPARAM) -> Option<LRESULT> {
        if nm.idFrom != ID_LIST as usize {
            return None;
        }
        match nm.code {
            NM_CUSTOMDRAW => Some(self.ui().list.custom_draw(lparam, Some(COL_STATUS))),
            NM_DBLCLK => {
                self.open_selected();
                Some(LRESULT(0))
            }
            0xFFFF_FF9B /*LVN_ITEMCHANGED*/ => {
                self.update_buttons();
                None
            }
            _ => None,
        }
    }

    fn on_app(&mut self, _w: Win, msg: u32, _wparam: windows::Win32::Foundation::WPARAM, lparam: LPARAM) {
        if msg == MSG_SCANNED {
            // SAFETY: MSG_SCANNED is only posted with this payload type.
            let found = unsafe { lbf_ui::post::take::<Vec<(Option<PathBuf>, String)>>(lparam) };
            self.show_rows(found);
        }
    }

    fn on_theme_changed(&mut self, _w: Win) {
        if let Some(ui) = &self.ui {
            ui.list.apply_theme();
        }
    }
}

fn main() {
    let paths = AppPaths::new(TOOL.id);
    let mut common: CommonSettings = cfg::load(&paths.common_file);
    let shown_language = std::env::var("LBF_LANG").ok().or(common.language.clone());
    if let Ok(t) = std::env::var("LBF_THEME") {
        common.theme = if t == "dark" { ThemePref::Dark } else { ThemePref::Light };
    }
    lbf_i18n::init(FTL, shown_language.as_deref());
    lbf_core::crash::install(TOOL, &paths);
    let instance = single_instance::SingleInstance::acquire(TOOL.id);
    if !instance.is_primary() && single_instance::forward_to_primary(WINDOW_CLASS, &[]) {
        return;
    }
    let _com = lbf_win::com::ComGuard::sta();
    lbf_ui::init(common.theme);
    let app = App { common, ..Default::default() };
    let spec = WindowSpec {
        class: WINDOW_CLASS.into(),
        title: tr("app-title"),
        width: 1000,
        height: 560,
        min_width: 560,
        min_height: 320,
        accept_files: false,
        main: true,
        popup: false,
    };
    if let Ok(w) = window::create(spec, Box::new(app)) {
        window::show(w);
        lbf_ui::run();
    }
}
