//! Reading-screen actions: opening, notes autosave, copy, export, delete and toasts.

use super::new_reading;
use crate::copy;
use crate::state::{Dialog, Route, Toast, ToastKind, Ui};
use crate::store::{history_io, schedule_save};
use iching::{Reading, ReadingId, export, labels};
use rune::{FileDialogOptions, Tx};

/// Notes are written this long after the last keystroke (SPEC §4).
pub const NOTES_DEBOUNCE: f64 = 0.6;
/// How long the faint "Saved" stays in the meta line.
pub const SAVED_FLASH: f64 = 1.6;
/// Toasts leave after this long (SPEC §6).
pub const TOAST_SECS: f64 = 2.4;

/// The reading on screen, if the route is one.
pub fn current(ui: &Ui) -> Option<&Reading> {
    match &ui.route {
        Route::Reading(id) => ui.history.find(id),
        _ => None,
    }
}

/// Shows `id`: the route, the selection and a fresh notes field. Pending notes of the reading
/// being left are written first.
pub fn open_reading(ui: &mut Ui, id: &ReadingId) {
    commit_notes(ui);
    let Some(r) = ui.history.find(id) else { return };
    let notes = r.notes.clone();
    ui.notes.edit.replace_text(notes);
    ui.notes.for_id = Some(id.clone());
    ui.notes.due = None;
    ui.notes.flash_until = None;
    ui.expanded = [false; 2];
    ui.selected = Some(id.clone());
    ui.route = Route::Reading(id.clone());
}

/// The notes field changed: restart the 600 ms countdown (latest edit wins).
pub fn notes_changed(ui: &mut Ui, tx: &mut Tx) {
    let due = tx.clock() + NOTES_DEBOUNCE;
    ui.notes.due = Some(due);
    ui.notes.flash_until = None;
    tx.wake_at(due);
}

/// Copies the notes field into its reading and schedules a save. True when anything changed.
fn commit(ui: &mut Ui) -> bool {
    ui.notes.due = None;
    let Some(id) = ui.notes.for_id.clone() else {
        return false;
    };
    let text = ui.notes.edit.text.clone();
    let Some(r) = ui.history.readings.iter_mut().find(|r| r.id == id) else {
        return false;
    };
    if r.notes == text {
        return false;
    }
    r.notes = text;
    schedule_save(ui);
    true
}

/// Writes pending notes now (before leaving, copying or exporting).
pub fn commit_notes(ui: &mut Ui) {
    if ui.notes.due.is_some() {
        commit(ui);
    }
}

fn autosave(ui: &mut Ui, tx: &mut Tx) {
    if commit(ui) {
        let until = tx.clock() + SAVED_FLASH;
        ui.notes.flash_until = Some(until);
        tx.wake_at(until);
    }
}

/// Timers of this screen: the notes countdown, the "Saved" flash and the toast. Re-arms the wake
/// for whichever is next. True when something visible changed.
pub fn poll_timers(ui: &mut Ui, now: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    if ui.notes.due.is_some_and(|d| now >= d) {
        autosave(ui, tx);
        changed = true;
    }
    if ui.notes.flash_until.is_some_and(|d| now >= d) {
        ui.notes.flash_until = None;
        changed = true;
    }
    if ui.toast.as_ref().is_some_and(|t| now >= t.due) {
        ui.toast = None;
        changed = true;
    }
    let next = [
        ui.notes.due,
        ui.notes.flash_until,
        ui.toast.as_ref().map(|t| t.due),
    ]
    .into_iter()
    .flatten()
    .filter(|t| t.is_finite())
    .reduce(f64::min);
    if let Some(t) = next {
        tx.wake_at(t);
    }
    changed
}

/// Shows a toast, replacing any on screen, for 2.4 s.
pub fn show_toast(ui: &mut Ui, tx: &mut Tx, kind: ToastKind, text: &str) {
    ui.toast_seq += 1;
    let due = tx.clock() + TOAST_SECS;
    ui.toast = Some(Toast {
        id: ui.toast_seq,
        kind,
        text: text.to_string(),
        due,
    });
    tx.wake_at(due);
}

fn offset(ui: &Ui, r: &Reading) -> i32 {
    ui.clock.utc_offset(r.created_at_ms)
}

/// "Copy for chat": the whole reading in the chat format (DOMAIN §7.1) to the clipboard.
pub fn copy_for_chat(ui: &mut Ui, tx: &mut Tx) {
    if let Some(id) = current(ui).map(|r| r.id.clone()) {
        copy_chat_of(ui, tx, &id);
    }
}

/// "Copy for chat" for any reading (the sidebar's context menu).
pub fn copy_chat_of(ui: &mut Ui, tx: &mut Tx, id: &ReadingId) {
    commit_notes(ui);
    let Some(r) = ui.history.find(id) else { return };
    let text = export::chat(r, ui.lib, ui.settings.translation, offset(ui, r));
    tx.copy(text.clone());
    ui.last_copied = Some(text);
    show_toast(ui, tx, ToastKind::Info, copy::TOAST_COPIED);
}

/// "Copy question": the trimmed question alone. Nothing happens for an untitled reading.
pub fn copy_question(ui: &mut Ui, tx: &mut Tx) {
    if let Some(id) = current(ui).map(|r| r.id.clone()) {
        copy_question_of(ui, tx, &id);
    }
}

/// "Copy question" for any reading.
pub fn copy_question_of(ui: &mut Ui, tx: &mut Tx, id: &ReadingId) {
    let Some(r) = ui.history.find(id) else { return };
    let q = r.question.trim().to_string();
    if q.is_empty() {
        return;
    }
    tx.copy(q.clone());
    ui.last_copied = Some(q);
    show_toast(ui, tx, ToastKind::Info, copy::TOAST_QUESTION_COPIED);
}

/// "Export as Markdown…": a native save dialog, then the Markdown file written off the UI thread.
pub fn export_markdown(ui: &mut Ui, tx: &mut Tx) {
    commit_notes(ui);
    let Some(r) = current(ui) else { return };
    let off = offset(ui, r);
    let markdown = export::markdown(r, ui.lib, ui.settings.translation, off);
    let name = copy::export_file_name(&labels::Civil::from_ms(r.created_at_ms, off));
    let options = save_options(name).filter("Markdown", &["md"]);
    tx.save_file(
        options,
        move |ui: &mut Ui, result, tx: &mut Tx| match result {
            Ok(Some(path)) => write_export(ui, path, markdown),
            Ok(None) => {}
            // The dialog couldn't open: say so rather than doing nothing.
            Err(_) => show_toast(ui, tx, ToastKind::Danger, copy::TOAST_EXPORT_FAILED),
        },
    );
}

/// "Export as PDF…": a native save dialog, then the PDF laid out and written off the UI thread.
pub fn export_pdf(ui: &mut Ui, tx: &mut Tx) {
    commit_notes(ui);
    let Some(r) = current(ui) else { return };
    let off = offset(ui, r);
    let reading = r.clone();
    let name = copy::export_pdf_name(&labels::Civil::from_ms(r.created_at_ms, off));
    let options = save_options(name).filter("PDF", &["pdf"]);
    tx.save_file(
        options,
        move |ui: &mut Ui, result, tx: &mut Tx| match result {
            Ok(Some(path)) => write_pdf(ui, path, reading, off),
            Ok(None) => {}
            Err(_) => show_toast(ui, tx, ToastKind::Danger, copy::TOAST_EXPORT_FAILED),
        },
    );
}

fn save_options(name: String) -> FileDialogOptions {
    FileDialogOptions {
        title: copy::EXPORT_TITLE.into(),
        file_name: Some(name),
        ..FileDialogOptions::new()
    }
}

/// Writes the export on a task thread and reports with a toast.
pub fn write_export(ui: &Ui, path: std::path::PathBuf, markdown: String) {
    spawn_write(ui, move || {
        history_io::write_atomic(&path, &markdown).is_ok()
    });
}

/// Typesets the reading and writes the PDF on a task thread; the paper follows the locale.
pub fn write_pdf(ui: &Ui, path: std::path::PathBuf, reading: Reading, offset: i32) {
    let (lib, tr) = (ui.lib, ui.settings.translation);
    spawn_write(ui, move || {
        let paper = crate::paper::detect();
        ching_pdf::reading_pdf(&reading, lib, tr, offset, paper)
            .is_ok_and(|pdf| history_io::write_atomic(&path, pdf).is_ok())
    });
}

fn spawn_write(ui: &Ui, job: impl FnOnce() -> bool + Send + 'static) {
    let handle = ui.handle.clone();
    let _ = rune::task::spawn("export reading", move || {
        let ok = job();
        if let Some(h) = handle {
            h.update_if(move |ui, tx| {
                let (kind, text) = if ok {
                    (ToastKind::Info, copy::TOAST_EXPORTED)
                } else {
                    (ToastKind::Danger, copy::TOAST_EXPORT_FAILED)
                };
                show_toast(ui, tx, kind, text);
                true
            });
        }
    });
}

/// "Cast again": the cast screen (resuming a cast under way).
pub fn cast_again(ui: &mut Ui) {
    new_reading(ui);
}

pub fn request_delete(ui: &mut Ui) {
    if let Route::Reading(id) = &ui.route {
        ui.dialog = Some(Dialog::ConfirmDelete(id.clone()));
    }
}

/// Asks to delete any reading (the sidebar's ⌫ and context menu).
pub fn request_delete_id(ui: &mut Ui, id: &ReadingId) {
    if ui.history.find(id).is_some() {
        ui.dialog = Some(Dialog::ConfirmDelete(id.clone()));
    }
}

pub fn confirm_delete(ui: &mut Ui) {
    if let Some(Dialog::ConfirmDelete(id)) = ui.dialog.take() {
        delete_reading(ui, &id);
    }
}

/// Removes a reading. If it was the one on screen, selection moves to the next newer reading,
/// else the next older, else the cast screen (SPEC §6). Any other screen stays where it is.
pub fn delete_reading(ui: &mut Ui, id: &ReadingId) {
    let Some(i) = ui.history.readings.iter().position(|r| &r.id == id) else {
        return;
    };
    if ui.notes.for_id.as_ref() == Some(id) {
        ui.notes.due = None;
        ui.notes.for_id = None;
    }
    ui.history.readings.remove(i);
    schedule_save(ui);
    if ui.back == Some(Route::Reading(id.clone())) {
        ui.back = None;
    }
    if ui.selected.as_ref() == Some(id) {
        ui.selected = None;
    }
    if ui.route != Route::Reading(id.clone()) {
        return;
    }
    let next = ui
        .history
        .readings
        .get(i)
        .or_else(|| i.checked_sub(1).and_then(|j| ui.history.readings.get(j)))
        .map(|r| r.id.clone());
    match next {
        Some(next) => open_reading(ui, &next),
        None => {
            ui.route = Route::Cast;
            ui.notes = Default::default();
        }
    }
}
