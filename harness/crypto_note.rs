//! What the decrypt chain says, kept where the logs page can read it back.
//!
//! The keys side of the recovery has no way to reach the kernel log while it
//! works: its lines go through `skyward_crypto::log`, which `main` points at
//! `kmsg`. A phone with no cable attached only gives those lines once, so the
//! same words are also kept here, in memory for the page and on the persist
//! partition so they outlive the start.

use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock};

/// How many lines are kept in memory: enough to see a start to end run, small
/// enough that a phone left running for hours cannot grow without bound.
const KEPT: usize = 400;

/// Where the kept lines live on the phone, beside the recovery's own logs.
const ON_PERSIST: &str = "/mnt/vendor/persist/skyward/logs/live/crypto.log";

/// How much of that file is kept: the same run, written once more.
const ON_PERSIST_BYTES: u64 = 64 * 1024;

fn kept() -> &'static Mutex<Vec<String>> {
    static KEPT_LINES: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    KEPT_LINES.get_or_init(|| Mutex::new(Vec::new()))
}

/// Keep one line the decrypt chain said.
pub fn note(line: &str) {
    let Ok(mut lines) = kept().lock() else { return };
    if lines.len() == KEPT {
        lines.remove(0);
    }
    lines.push(line.to_string());
    drop(lines);
    append(line);
}

/// Keep what the data partition came to, once it has been opened or has failed
/// to, in the words the page shows.
pub fn write(how: &str) {
    let mut line = String::new();
    let _ = write!(line, "the data partition: {how}");
    note(&line);
}

/// The lines kept so far, oldest first.
#[allow(dead_code)]
pub fn lines() -> Vec<String> {
    match kept().lock() {
        Ok(lines) => lines.clone(),
        Err(_) => Vec::new(),
    }
}

/// Add `line` to the file the lines are kept in, trimming it when it grows past
/// what is worth keeping. Nothing here is worth failing a start over.
fn append(line: &str) {
    use std::io::Write as _;
    let path = std::path::Path::new(ON_PERSIST);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(path).map(|m| m.len() > ON_PERSIST_BYTES).unwrap_or(false) {
        let _ = std::fs::remove_file(path);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}
