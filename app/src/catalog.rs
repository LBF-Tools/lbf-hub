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

fn candidates(exe: &str) -> Vec<PathBuf> {
    let file = format!("{exe}.exe");
    let here = lbf_win::process::exe_dir();
    let mut v = vec![here.join(&file)];
    // Portable zips extracted side by side: ..\lbfhash-0.1.0-x64\lbfhash.exe, ..\lbf-hash\lbfhash.exe
    if let Some(parent) = here.parent()
        && let Ok(rd) = std::fs::read_dir(parent)
    {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_ascii_lowercase();
            if e.path().is_dir() && (n.starts_with(exe) || n.starts_with(&format!("lbf-{}", exe.trim_start_matches("lbf")))) {
                v.push(e.path().join(&file));
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        v.push(local.join(r"Microsoft\WinGet\Links").join(&file));
        let pkgs = local.join(r"Microsoft\WinGet\Packages");
        if let Ok(rd) = std::fs::read_dir(&pkgs) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with("LBF-Tools.") {
                    v.push(e.path().join(&file));
                }
            }
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        v.extend(std::env::split_paths(&path).map(|p| p.join(&file)));
    }
    v
}

/// First existing executable for `exe`.
pub fn locate(exe: &str) -> Option<PathBuf> {
    candidates(exe).into_iter().find(|p| p.is_file())
}

pub fn version_of(p: &Path) -> String {
    lbf_win::fileinfo::version_string(p, "ProductVersion").unwrap_or_default()
}
