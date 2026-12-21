//! Persistence (ARCHITECTURE §5): where history lives, the async load at startup, and serialised
//! background saves. Scenes, headless runs and tests use `Store::Memory` and never touch a disk.

pub mod history_io;
pub mod settings_io;
#[cfg(test)]
mod tests;

use crate::actions;
use crate::copy;
use crate::state::{HistoryStatus, ToastKind, Ui};
use history_io::Loaded;
use rune::AppHandle;
use rune::dirs::AppDirs;
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

pub const APP_ID: &str = "app.ching-er";

#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)] // one value per run; the spec names `Disk(AppDirs)`
pub enum Store {
    Disk(AppDirs),
    Memory,
}

impl Store {
    /// The store for a real run: the user's folders, unless the process is headless
    /// (`--snap`, `--script`, ...), which must never touch real data.
    pub fn production() -> Store {
        if rune::is_headless() {
            return Store::Memory;
        }
        AppDirs::new(APP_ID).map_or(Store::Memory, Store::Disk)
    }

    /// The history file, for a disk store.
    pub fn history_file(&self) -> Option<PathBuf> {
        match self {
            Store::Disk(dirs) => Some(history_io::path(dirs.data())),
            Store::Memory => None,
        }
    }
}

/// The latest snapshot waiting for the writer, and its wake-up channel. Replacing the slot is
/// "latest wins"; the single worker thread makes the writes serial.
struct Writer {
    slot: Arc<Mutex<Option<(PathBuf, String)>>>,
    wake: Sender<()>,
}

/// Save bookkeeping on `Ui`.
#[derive(Default)]
pub struct Persist {
    /// How many saves have been requested (by every store; tests assert on it).
    pub requested: u32,
    /// The latest JSON handed to the store, so tests and `Memory` can observe it.
    pub last_json: Option<String>,
    /// The danger toast shows once per session.
    warned: bool,
    writer: Option<Writer>,
    /// Settings saves requested, and their serial writer.
    pub settings_saves: u32,
    pub settings_writer: Option<settings_io::Writer>,
}

fn show_failure(ui: &mut Ui, tx: &mut rune::Tx) -> bool {
    if ui.persist.warned {
        return false;
    }
    ui.persist.warned = true;
    actions::show_toast(ui, tx, ToastKind::Danger, copy::TOAST_SAVE_FAILED);
    true
}

fn spawn_writer(handle: Option<AppHandle<Ui>>) -> Option<Writer> {
    let slot: Arc<Mutex<Option<(PathBuf, String)>>> = Arc::default();
    let (wake, rx) = channel::<()>();
    let worker_slot = slot.clone();
    rune::task::serve("history-writer", rx, move |()| {
        let job = worker_slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some((file, json)) = job
            && history_io::write_atomic(&file, &json).is_err()
            && let Some(h) = &handle
        {
            h.update_if(show_failure);
        }
        std::ops::ControlFlow::Continue(())
    })
    .ok()?;
    Some(Writer { slot, wake })
}

/// Writes the whole history after a mutation. The JSON is built here (the data is small); the
/// disk work happens on the writer thread.
pub fn schedule_save(ui: &mut Ui) {
    let json = history_io::serialize(&ui.history.readings);
    ui.persist.requested += 1;
    ui.persist.last_json = Some(json.clone());
    let Some(file) = ui.store.history_file() else {
        return;
    };
    if ui.persist.writer.is_none() {
        ui.persist.writer = spawn_writer(ui.handle.clone());
    }
    if let Some(w) = &ui.persist.writer {
        *w.slot.lock().unwrap_or_else(|e| e.into_inner()) = Some((file, json));
        let _ = w.wake.send(());
    }
}

/// Starts the startup load on a task thread (`App::on_ready`). A `Memory` store is ready at once.
pub fn begin_load(handle: &AppHandle<Ui>, store: &Store) {
    let Store::Disk(dirs) = store else { return };
    let dir = dirs.data().to_path_buf();
    let handle = handle.clone();
    let spawned = rune::task::spawn("load history", {
        let handle = handle.clone();
        move || {
            let loaded = history_io::load(&dir);
            handle.update_if(move |ui, tx| apply_loaded(ui, loaded, tx));
        }
    });
    if spawned.is_err() {
        handle.update_if(|ui, _| {
            ui.history.status = HistoryStatus::Ready;
            true
        });
    }
}

/// Puts a finished load into the state. Readings made while it ran (none, normally) stay on top.
pub fn apply_loaded(ui: &mut Ui, loaded: Loaded, tx: &mut rune::Tx) -> bool {
    let early = std::mem::take(&mut ui.history.readings);
    let mut warn = false;
    match loaded {
        Loaded::Missing => {}
        Loaded::Ok(readings) => ui.history.readings = readings,
        Loaded::Corrupt { .. } => warn = true,
    }
    ui.history.status = HistoryStatus::Ready;
    let had_early = !early.is_empty();
    ui.history.readings.extend(early);
    if had_early {
        schedule_save(ui);
    }
    if warn {
        actions::show_toast(ui, tx, ToastKind::Warning, copy::TOAST_HISTORY_CORRUPT);
    }
    true
}
