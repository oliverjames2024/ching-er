//! Reading and writing `history.json` (ARCHITECTURE §5). Everything here blocks on the disk, so
//! it only ever runs on a task thread (`rune::task`), never on the UI thread.

use iching::{HistoryFile, Reading, history};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const FILE: &str = "history.json";

pub fn path(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

/// What the startup load found.
#[derive(Debug)]
pub enum Loaded {
    /// No file yet: an empty history, no warning.
    Missing,
    Ok(Vec<Reading>),
    /// The file was unreadable or invalid. It was set aside as `backup` (when the rename worked)
    /// and the history starts empty.
    Corrupt {
        #[cfg_attr(not(test), allow(dead_code))] // read by tests
        backup: Option<PathBuf>,
    },
}

/// Reads the history in `dir`. A corrupt file is renamed to `history.json.bad-<unix-ms>` so the
/// next save cannot overwrite it.
pub fn load(dir: &Path) -> Loaded {
    let file = path(dir);
    let text = match std::fs::read(&file) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Loaded::Missing,
        Err(e) => Err(e.to_string()),
    };
    match text.and_then(|t| history::parse(&t).map_err(|e| e.to_string())) {
        Ok(file) => Loaded::Ok(file.readings),
        Err(_) => Loaded::Corrupt {
            backup: set_aside(&file),
        },
    }
}

fn set_aside(file: &Path) -> Option<PathBuf> {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let mut name = file.file_name()?.to_os_string();
    name.push(format!(".bad-{ms}"));
    let backup = file.with_file_name(name);
    std::fs::rename(file, &backup).ok().map(|()| backup)
}

pub fn serialize(readings: &[Reading]) -> String {
    HistoryFile {
        readings: readings.to_vec(),
    }
    .serialize()
}

/// Writes `contents` to `file` through a temp file in the same folder: write, fsync, rename. A
/// crash leaves either the old file or the new one, never half of one.
pub fn write_atomic(file: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let dir = file.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir)?;
    let mut tmp_name = file.file_name().unwrap_or_default().to_os_string();
    tmp_name.push(".tmp");
    let tmp = file.with_file_name(tmp_name);
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(contents.as_ref())?;
        f.sync_all()?;
        std::fs::rename(&tmp, file)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return result;
    }
    // Make the rename itself durable. Best effort: some filesystems refuse to sync a folder.
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}
