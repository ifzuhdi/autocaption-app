//! Brings the owner's recents, templates and names over from the app's old data folder, once.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const FILES: [&str; 3] = ["recent.json", "templates.json", "names.json"];
const DONE: &str = "carried-over";

/// Copies the old files the new folder doesn't have yet. The old folder is never changed, and a
/// failure only means trying again at the next start: it never stops the app.
pub fn carry_over(old: &Path, new: &Path) {
    if !old.is_dir() || new.join(DONE).exists() || fs::create_dir_all(new).is_err() {
        return;
    }
    let mut all = true;
    for name in FILES {
        let target = new.join(name);
        if target.exists() {
            continue;
        }
        match fs::read(old.join(name)) {
            Ok(bytes) => all &= crate::project::write_atomic(&target, &bytes).is_ok(),
            Err(e) => all &= e.kind() == ErrorKind::NotFound,
        }
    }
    if all {
        let _ = fs::write(new.join(DONE), b"");
    }
}
