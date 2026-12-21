use super::history_io::{self, Loaded};
use super::{APP_ID, Store, settings_io};
use crate::scenes::reading as scene;
use crate::state::{AnimationSpeed, Appearance, HistoryStatus, Settings, TextSize, ToastKind, Ui};
use crate::tests::{runtime_on, temp_dir, wait_for};
use iching::CastMethod;
use rune::dirs::AppDirs;

fn readings() -> Vec<iching::Reading> {
    let mut ui = Ui::default();
    scene::two(&mut ui);
    scene::four(&mut ui);
    ui.history.readings
}

#[test]
fn load_missing_file_is_an_empty_history() {
    let dir = temp_dir("missing");
    assert!(matches!(history_io::load(&dir), Loaded::Missing));
}

#[test]
fn history_round_trips_through_disk() {
    let dir = temp_dir("roundtrip");
    let all = readings();
    history_io::write_atomic(&history_io::path(&dir), &history_io::serialize(&all)).unwrap();
    let Loaded::Ok(back) = history_io::load(&dir) else {
        panic!("should load")
    };
    assert_eq!(back, all);
    let leftovers: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().collect();
    assert_eq!(leftovers.len(), 1, "no temp file stays behind");
}

#[test]
fn corrupt_file_is_set_aside() {
    let dir = temp_dir("corrupt");
    let file = history_io::path(&dir);
    std::fs::write(&file, "{ not json").unwrap();
    let Loaded::Corrupt { backup, .. } = history_io::load(&dir) else {
        panic!("should be corrupt")
    };
    let backup = backup.expect("backup made");
    assert!(
        backup
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("history.json.bad-")
    );
    assert_eq!(std::fs::read_to_string(backup).unwrap(), "{ not json");
    assert!(
        !file.exists(),
        "the corrupt file no longer blocks a fresh one"
    );
}

#[test]
fn corrupt_history_starts_empty_with_a_warning() {
    let root = temp_dir("corrupt-app");
    let dirs = AppDirs::rooted(&root, APP_ID);
    std::fs::create_dir_all(dirs.data()).unwrap();
    std::fs::write(history_io::path(dirs.data()), "garbage").unwrap();
    let mut rt = runtime_on(Store::Disk(dirs.clone()));
    wait_for(&mut rt, "the load", |rt| {
        rt.state.history.status == HistoryStatus::Ready
    });
    let t = rt.state.toast.clone().expect("warning toast");
    assert_eq!(
        (t.kind, t.text.as_str()),
        (ToastKind::Warning, crate::copy::TOAST_HISTORY_CORRUPT)
    );
    assert!(rt.state.history.readings.is_empty());
    let names: Vec<String> = std::fs::read_dir(dirs.data())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().any(|n| n.starts_with("history.json.bad-")));
}

#[test]
fn memory_store_never_touches_a_disk() {
    assert!(Store::Memory.history_file().is_none());
    let mut ui = Ui::default();
    scene::two(&mut ui);
    super::schedule_save(&mut ui);
    assert_eq!(ui.persist.requested, 1);
    assert!(ui.persist.last_json.is_some());
}

#[test]
fn settings_round_trip_through_prefs() {
    let dir = temp_dir("prefs");
    let file = dir.join(settings_io::FILE);
    let s = Settings {
        appearance: Appearance::Dark,
        method: CastMethod::Manual,
        animation: AnimationSpeed::Brisk,
        emphasis: false,
        text_size: TextSize::Large,
        translation: iching::Translation::Legge,
    };
    settings_io::write(file.clone(), &s).unwrap();
    let dirs = AppDirs::rooted(&dir, APP_ID);
    let rooted = dirs.config().join(settings_io::FILE);
    std::fs::create_dir_all(rooted.parent().unwrap()).unwrap();
    std::fs::copy(&file, &rooted).unwrap();
    assert_eq!(settings_io::load(&Store::Disk(dirs)), s);
    assert_eq!(settings_io::load(&Store::Memory), Settings::default());
}
