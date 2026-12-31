// SPDX-License-Identifier: MIT
//! The LBF tools the Hub knows about, and where to find them.

use std::path::{Path, PathBuf};

pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub exe: &'static str,
    /// Runs in the background (tray) and can start with Windows.
    pub resident: bool,
}

pub const TOOLS: &[Tool] = &[
    Tool { id: "hash", name: "LBF Hash", exe: "lbfhash", resident: false },
    Tool { id: "menu", name: "LBF Menu", exe: "lbfmenu", resident: false },
    Tool { id: "clip", name: "LBF Clip", exe: "lbfclip", resident: true },
    Tool { id: "controls", name: "LBF Controls", exe: "lbfctl", resident: true },
    Tool { id: "pad", name: "LBF Pad", exe: "lbfpad", resident: false },
    Tool { id: "view", name: "LBF View", exe: "lbfview", resident: false },
    Tool { id: "clock", name: "LBF Clock", exe: "lbfclock", resident: true },
    Tool { id: "shot", name: "LBF Shot", exe: "lbfshot", resident: true },
    Tool { id: "keys", name: "LBF Keys", exe: "lbfkeys", resident: false },
    Tool { id: "space", name: "LBF Space", exe: "lbfspace", resident: false },
    Tool { id: "layout", name: "LBF Layout", exe: "lbflayout", resident: true },
    Tool { id: "type", name: "LBF Type", exe: "lbftype", resident: true },
    Tool { id: "find", name: "LBF Find", exe: "lbffind", resident: true },
    Tool { id: "glance", name: "LBF Glance", exe: "lbfglance", resident: true },
    Tool { id: "copy", name: "LBF Copy", exe: "lbfcopy", resident: false },
    Tool { id: "apps", name: "LBF Apps", exe: "lbfapps", resident: false },
    Tool { id: "calc", name: "LBF Calc", exe: "lbfcalc", resident: false },
    Tool { id: "glyph", name: "LBF Glyph", exe: "lbfglyph", resident: false },
    Tool { id: "notes", name: "LBF Notes", exe: "lbfnotes", resident: true },
    Tool { id: "rename", name: "LBF Rename", exe: "lbfrename", resident: false },
    Tool { id: "pack", name: "LBF Pack", exe: "lbfpack", resident: false },
    Tool { id: "meter", name: "LBF Meter", exe: "lbfmeter", resident: true },
    Tool { id: "rec", name: "LBF Rec", exe: "lbfrec", resident: false },
    Tool { id: "admin", name: "LBF Admin", exe: "lbfadmin", resident: false },
    Tool { id: "mail", name: "LBF Mail", exe: "lbfmail", resident: false },
    Tool { id: "files", name: "LBF Files", exe: "lbffiles", resident: false },
];

impl Tool {
    pub fn repo_url(&self) -> String {
        format!("https://github.com/LBF-Tools/lbf-{}", self.id)
    }
    /// HKCU Run value name used by the tool itself.
    pub fn run_value(&self) -> &'static str {
        self.name
    }
}

/// Whether a folder next to the Hub may hold the tool: `lbfhash-0.1.0-x64`, `lbfhash`, `lbf-hash`, `LBF Hash`.
fn folder_fits(name: &str, id: &str, exe: &str) -> bool {
    let n = name.to_lowercase();
    let after = |start: &str| n.strip_prefix(start).is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric()));
    after(exe) || after(&format!("lbf-{id}")) || after(&format!("lbf {id}")) || after(&format!("lbf{id}"))
}

/// "0.10.2" → [0, 10, 2], so that 0.10 is newer than 0.9.
fn version_key(v: &str) -> Vec<u32> {
    v.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect()
}

fn newest(found: Vec<PathBuf>) -> Option<PathBuf> {
    found.into_iter().filter(|p| p.is_file()).max_by_key(|p| version_key(&version_of(p)))
}

/// The program of a tool: next to the Hub, else the newest one in a folder beside it, else from winget, else on PATH.
pub fn locate(t: &Tool) -> Option<PathBuf> {
    let file = format!("{}.exe", t.exe);
    let here = lbf_win::process::exe_dir();
    let mine = here.join(&file);
    if mine.is_file() {
        return Some(mine);
    }
    let folders = |dir: &Path, fits: &dyn Fn(&str) -> bool| -> Vec<PathBuf> {
        let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
        rd.flatten().filter(|e| fits(&e.file_name().to_string_lossy())).map(|e| e.path().join(&file)).collect()
    };
    if let Some(p) = here.parent().and_then(|p| newest(folders(p, &|n| folder_fits(n, t.id, t.exe)))) {
        return Some(p);
    }
    if let Some(winget) = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join(r"Microsoft\WinGet")) {
        let link = winget.join("Links").join(&file);
        if link.is_file() {
            return Some(link);
        }
        if let Some(p) = newest(folders(&winget.join("Packages"), &|n| n.starts_with("LBF-Tools."))) {
            return Some(p);
        }
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|p| p.join(&file)).find(|p| p.is_file())
}

pub fn version_of(p: &Path) -> String {
    lbf_win::fileinfo::version_string(p, "ProductVersion").unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_and_versions() {
        for n in ["lbfctl-0.3.0-x64", "lbf-controls", "LBF Controls", "lbfcontrols", "LBFCTL"] {
            assert!(folder_fits(n, "controls", "lbfctl"), "{n}");
        }
        for (n, id, exe) in [("lbfrename-0.1.0-x64", "rec", "lbfrec"), ("lbf-clipper", "clip", "lbfclip"), ("other", "pad", "lbfpad")] {
            assert!(!folder_fits(n, id, exe), "{n}");
        }
        assert!(version_key("0.10.0") > version_key("0.9.3"));
        assert!(version_key("1.0.0") > version_key(""));
    }
}
