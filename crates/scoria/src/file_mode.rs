//! `--file`: one file opened alone, and the files the desktop hands over.
//!
//! A file opened this way gets its own window and process. Its folder is the
//! vault (see `scoria_cli::resolve_file`), and everything Scoria would keep
//! for a vault (the `.obsidian` settings and layout, the vault list, the
//! window state, the recovery copies) goes to a folder of its own under
//! Scoria's configuration folder, `files/{id}`, one per file. Nothing is
//! written into an `.obsidian` folder, so an Obsidian vault the file sits in
//! is left exactly as it was.
//!
//! On macOS a double-click in the Finder, or `open note.md` in a terminal,
//! starts the app without arguments and hands the file over in an open
//! event. Every such file is passed on to a new `scoria --file` of its own,
//! and an instance that was started only to receive the event quits without
//! a window.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Set once a desktop open event has been passed on.
static FORWARDED: AtomicBool = AtomicBool::new(false);

/// Points this process's state at the file's own folder. Called from
/// `startup`, before any thread exists and before anything reads the
/// variables. `real` is the file with every symbolic link resolved.
pub fn enter(real: &Path) {
    let Some(base) = scoria_vault::registry::config_dir() else {
        return;
    };
    let state = base.join("files").join(id(real));
    let vault_config = state.join("vault");
    if let Err(err) = std::fs::create_dir_all(&vault_config) {
        eprintln!("scoria: cannot make {}: {err}", vault_config.display());
        return;
    }
    // Read by `Vault::open` (the vault's settings) and by the registry (the
    // vault list, window state and recovery copies).
    std::env::set_var("SCORIA_VAULT_CONFIG", &vault_config);
    std::env::set_var("SCORIA_CONFIG_DIR", &state);
}

/// A stable name for a file's state folder: FNV-1a over its real path, so
/// the same file finds its window state again on the next run.
fn id(real: &Path) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in real.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Whether this process was started without any argument, which is how the
/// Finder starts it for a double-clicked file.
pub fn bare_launch() -> bool {
    std::env::args().len() <= 1
}

/// Whether an open event has been passed on since the start.
pub fn forwarded() -> bool {
    FORWARDED.load(Ordering::SeqCst)
}

/// The desktop's open event: each `file://` URL becomes a `scoria --file` of
/// its own. Other URLs (`obsidian://`) are left to the existing handling.
pub fn open_urls(urls: Vec<String>) {
    for url in urls {
        let Some(path) = file_url_path(&url) else {
            continue;
        };
        match spawn_file(&path) {
            Ok(()) => FORWARDED.store(true, Ordering::SeqCst),
            Err(err) => eprintln!("scoria: cannot open {}: {err}", path.display()),
        }
    }
}

/// Starts `scoria --file {path}`. Inside an app bundle it goes through Launch
/// Services (`open -n`), so the new process is a proper app with the menu bar
/// and the focus; outside one the executable is started directly.
fn spawn_file(path: &Path) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let bundle = exe
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .map(Path::to_path_buf);
    let mut command = match bundle {
        Some(app) if cfg!(target_os = "macos") => {
            let mut c = std::process::Command::new("/usr/bin/open");
            c.arg("-n").arg("-a").arg(app).arg("--args");
            c
        }
        _ => std::process::Command::new(exe),
    };
    command
        .arg("--file")
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(drop)
}

/// The path of a `file://` URL, percent-decoded; `None` for other schemes.
fn file_url_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    // `file://localhost/x` and `file:///x` both name `/x`.
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    let path = String::from_utf8(out).ok()?;
    let path = path.trim_end_matches('/');
    Some(PathBuf::from(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_url_is_decoded() {
        assert_eq!(
            file_url_path("file:///Users/r/My%20Notes/log.md"),
            Some(PathBuf::from("/Users/r/My Notes/log.md"))
        );
        assert_eq!(
            file_url_path("file://localhost/tmp/a%C3%A4.md"),
            Some(PathBuf::from("/tmp/a\u{e4}.md"))
        );
        assert_eq!(file_url_path("obsidian://open?vault=x"), None);
    }

    #[test]
    fn the_id_is_stable() {
        assert_eq!(id(Path::new("/a/b.md")), id(Path::new("/a/b.md")));
        assert_ne!(id(Path::new("/a/b.md")), id(Path::new("/a/c.md")));
    }
}
