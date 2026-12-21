use super::*;
use crate::scenes::reading as scene;
use crate::state::{Dialog, Route, ToastKind};
use crate::store::{Store, history_io};
use iching::{ReadingId, export};
use rune::dirs::AppDirs;

fn open_scene(rt: &mut Runtime<Ui>, f: fn(&mut Ui)) {
    rt.update(move |ui, _| f(ui));
    rt.frame(1.0 / 60.0);
}

#[test]
fn six_tosses_complete_a_reading() {
    let mut rt = runtime();
    for _ in 0..6 {
        tap(&mut rt, "cast/toss");
        advance(&mut rt, 2.0);
    }
    advance(&mut rt, 1.0);
    let Route::Reading(id) = rt.state.route.clone() else {
        panic!("route is {:?}", rt.state.route)
    };
    assert_eq!(rt.state.history.readings.len(), 1);
    assert_eq!(rt.state.selected, Some(id.clone()));
    assert!(rt.find(&format!("fig/primary/{}", id.0)).is_some());
    assert!(rt.find("reading/copy").is_some());
    assert!(rt.find(&format!("history/row/{}", id.0)).is_some());
    assert_eq!(rt.state.persist.requested, 1, "saved once on completion");
}

#[test]
fn delete_reading_moves_selection() {
    let mut rt = runtime();
    rt.update(|ui, _| {
        for n in 1..=3 {
            scene::add(ui, n, [7, 7, 7, 7, 7, 8], "", "");
        }
    });
    let ids: Vec<ReadingId> = rt
        .state
        .history
        .readings
        .iter()
        .map(|r| r.id.clone())
        .collect();
    // Open the middle one and delete it through the menu and dialog: the newer one is next.
    rt.update(|ui, _| crate::actions::open_reading(ui, &ReadingId(format!("{:032x}", 2))));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "reading/more");
    advance(&mut rt, 0.3);
    tap(&mut rt, "delete");
    advance(&mut rt, 0.3);
    assert!(matches!(rt.state.dialog, Some(Dialog::ConfirmDelete(_))));
    tap(&mut rt, "reading/delete-cancel");
    advance(&mut rt, 0.3);
    assert_eq!(rt.state.history.readings.len(), 3, "cancel keeps it");
    rt.update(|ui, _| crate::actions::request_delete(ui));
    advance(&mut rt, 0.3);
    tap(&mut rt, "reading/delete-confirm");
    advance(&mut rt, 0.3);
    assert_eq!(rt.state.history.readings.len(), 2);
    assert_eq!(
        rt.state.route,
        Route::Reading(ids[2].clone()),
        "newer first"
    );
    // Delete the newest: the next older.
    rt.update(|ui, _| crate::actions::request_delete(ui));
    advance(&mut rt, 0.3);
    tap(&mut rt, "reading/delete-confirm");
    advance(&mut rt, 0.3);
    assert_eq!(rt.state.route, Route::Reading(ids[0].clone()));
    // Delete the last one: back to Cast.
    rt.update(|ui, _| crate::actions::request_delete(ui));
    advance(&mut rt, 0.3);
    tap(&mut rt, "reading/delete-confirm");
    advance(&mut rt, 0.3);
    assert_eq!(rt.state.route, Route::Cast);
    assert!(rt.state.history.readings.is_empty());
    assert_eq!(rt.state.selected, None);
}

#[test]
fn notes_autosave_debounced() {
    let mut rt = tall_runtime();
    open_scene(&mut rt, scene::none);
    let base = rt.state.persist.requested;
    tap(&mut rt, "reading/notes");
    for ch in ["a", "b", "c"] {
        press(&mut rt, Key::Text(ch.into()));
        advance(&mut rt, 0.2);
    }
    assert_eq!(
        rt.state.persist.requested, base,
        "nothing saved while typing"
    );
    advance(&mut rt, 0.5);
    assert_eq!(rt.state.persist.requested, base + 1, "one save after 0.6 s");
    assert_eq!(rt.state.history.readings[0].notes, "abc");
    assert!(rt.state.notes.flash_until.is_some(), "Saved flashes");
    assert!(rt.find("reading/saved").is_some());
    advance(&mut rt, 2.0);
    assert!(rt.find("reading/saved").is_none());
    assert_eq!(rt.state.persist.requested, base + 1);
}

#[test]
fn copy_for_chat() {
    let mut rt = runtime();
    open_scene(&mut rt, scene::two);
    let expect = {
        let r = &rt.state.history.readings[0];
        export::chat(r, rt.state.lib, rt.state.settings.translation, 0)
    };
    tap(&mut rt, "reading/copy");
    assert_eq!(rt.state.last_copied.as_deref(), Some(expect.as_str()));
    let t = rt.state.toast.clone().expect("toast");
    assert_eq!(t.kind, ToastKind::Info);
    assert_eq!(t.text, crate::copy::TOAST_COPIED);
    advance(&mut rt, 0.5);
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(crate::copy::TOAST_COPIED)
    );
    advance(&mut rt, 2.5);
    assert!(rt.state.toast.is_none(), "toast leaves after 2.4 s");
    // The shortcut does the same.
    rt.update(|ui, _| ui.last_copied = None);
    menu(&mut rt, "copy-chat");
    assert_eq!(rt.state.last_copied.as_deref(), Some(expect.as_str()));
    // Option-Command-C copies the question alone.
    menu(&mut rt, "copy-question");
    assert_eq!(
        rt.state.last_copied.as_deref(),
        Some("Should I take the new job?")
    );
    // An untitled reading copies nothing for the question.
    open_scene(&mut rt, scene::none);
    rt.update(|ui, _| ui.last_copied = None);
    assert!(!menu(&mut rt, "copy-question"), "disabled when untitled");
    assert_eq!(rt.state.last_copied, None);
}

#[test]
fn copy_includes_unsaved_notes() {
    let mut rt = tall_runtime();
    open_scene(&mut rt, scene::none);
    tap(&mut rt, "reading/notes");
    press(&mut rt, Key::Text("x".into()));
    tap(&mut rt, "reading/copy");
    assert!(
        rt.state
            .last_copied
            .as_deref()
            .unwrap()
            .contains("## My notes\n\nx")
    );
}

#[test]
fn guidance_follows_the_emphasis_setting() {
    let mut rt = runtime();
    open_scene(&mut rt, scene::four);
    assert!(rt.find("callout/info").is_some());
    rt.update(|ui, _| ui.settings.emphasis = false);
    rt.frame(1.0 / 60.0);
    assert!(rt.find("callout/info").is_none());
}

#[test]
fn every_reading_scene_builds() {
    let mut rt = runtime();
    for f in [
        scene::none,
        scene::one,
        scene::two,
        scene::four,
        scene::six_qian,
        scene::copied,
        scene::all_open,
    ] {
        open_scene(&mut rt, f);
        advance(&mut rt, 0.3);
        assert!(rt.find("reading/header").is_some());
    }
}

fn disk(name: &str) -> (Store, std::path::PathBuf) {
    let root = temp_dir(name);
    let dirs = AppDirs::rooted(&root, crate::store::APP_ID);
    let file = history_io::path(dirs.data());
    (Store::Disk(dirs), file)
}

#[test]
fn a_cast_persists_across_restart() {
    let (store, file) = disk("restart");
    let mut rt = runtime_on(store.clone());
    assert!(rt.state.history.readings.is_empty());
    rt.update(|ui, _| ui.cast.question.replace_text("Will it last?"));
    tap(&mut rt, "cast/toss-all");
    advance(&mut rt, 10.0);
    let Route::Reading(id) = rt.state.route.clone() else {
        panic!("no reading")
    };
    wait_for(&mut rt, "history.json", |_| {
        std::fs::read_to_string(&file).is_ok_and(|t| t.contains(&id.0))
    });
    drop(rt);
    // A new app on the same folders.
    let mut rt2 = runtime_on(store);
    wait_for(&mut rt2, "the load", |rt| {
        !rt.state.history.readings.is_empty()
    });
    let r = &rt2.state.history.readings[0];
    assert_eq!(r.id, id);
    assert_eq!(r.question, "Will it last?");
    assert_eq!(rt2.state.route, Route::Cast, "the app opens on Cast");
}

// A read-only folder is the unix way to make writes fail; the failure path itself is portable.
#[cfg(unix)]
#[test]
fn save_failure_shows_the_danger_toast_once() {
    let root = temp_dir("fail");
    let dirs = AppDirs::rooted(&root, crate::store::APP_ID);
    // A read-only data folder, so every write fails (while the load finds no file).
    std::fs::create_dir_all(dirs.data()).unwrap();
    std::fs::set_permissions(
        dirs.data(),
        std::os::unix::fs::PermissionsExt::from_mode(0o555),
    )
    .unwrap();
    let mut rt = runtime_on(Store::Disk(dirs));
    wait_for(&mut rt, "the load", |rt| {
        rt.state.history.status == crate::state::HistoryStatus::Ready
    });
    open_scene(&mut rt, scene::none);
    rt.update(|ui, _| crate::store::schedule_save(ui));
    wait_for(&mut rt, "the failure toast", |rt| rt.state.toast.is_some());
    let t = rt.state.toast.clone().unwrap();
    assert_eq!(
        (t.kind, t.text.as_str()),
        (ToastKind::Danger, crate::copy::TOAST_SAVE_FAILED)
    );
    rt.update(|ui, _| {
        ui.toast = None;
        crate::store::schedule_save(ui);
    });
    advance(&mut rt, 0.5);
    std::thread::sleep(std::time::Duration::from_millis(100));
    advance(&mut rt, 0.2);
    assert!(rt.state.toast.is_none(), "only once per session");
}

#[test]
fn export_writes_markdown_off_thread() {
    let mut rt = runtime();
    open_scene(&mut rt, scene::two);
    let dir = temp_dir("export");
    let path = dir.join("Reading.md");
    let md = {
        let r = &rt.state.history.readings[0];
        export::markdown(r, rt.state.lib, rt.state.settings.translation, 0)
    };
    let (p, m) = (path.clone(), md.clone());
    rt.update(move |ui, _| crate::actions::write_export(ui, p, m));
    wait_for(&mut rt, "the export", |_| path.exists());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), md);
}

#[test]
fn export_button_opens_a_menu_and_the_pdf_is_written_off_thread() {
    let mut rt = runtime();
    open_scene(&mut rt, scene::two);
    tap(&mut rt, "reading/export");
    advance(&mut rt, 0.3);
    assert!(rt.presented("export-pdf").is_some(), "PDF item");
    assert!(rt.presented("export-markdown").is_some(), "Markdown item");
    let dir = temp_dir("export-pdf");
    let path = dir.join("Reading.pdf");
    let (p, r) = (path.clone(), rt.state.history.readings[0].clone());
    rt.update(move |ui, _| crate::actions::write_pdf(ui, p, r, 0));
    wait_for(&mut rt, "the PDF", |_| path.exists());
    assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF-"));
}
