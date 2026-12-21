//! Headless app tests (TESTING §2): the real app, driven through Rune's `Runtime`.

mod a11y;
mod cast;
mod chrome;
mod library;
mod menus;
mod reading;
mod settings;
mod sidebar;
mod translation;

use crate::app;
use crate::state::Ui;
use iching::{RandomError, RandomSource, SeededRandom};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use std::cell::Cell;
use std::rc::Rc;

pub const SIZE: (f32, f32) = (1120.0, 780.0);

pub fn runtime() -> Runtime<Ui> {
    let mut rt = app::build().headless_runtime(SIZE, Env::new(false, 1.0));
    rt.update(|ui, _| ui.random_override = Some(Box::new(SeededRandom::new(7))));
    rt.frame(0.0);
    rt
}

/// A runtime tall enough that a whole reading is on screen (so every control can be tapped).
pub fn tall_runtime() -> Runtime<Ui> {
    let mut rt = app::build().headless_runtime((1120.0, 2600.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt
}

pub fn tap(rt: &mut Runtime<Ui>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

/// Picks the native menu item `id` as the current menu would: only if it is enabled now.
/// Returns whether it ran. (Headless runs have no native menu bar, so tests pick items here.)
pub fn menu(rt: &mut Runtime<Ui>, id: &str) -> bool {
    let ran = Rc::new(Cell::new(false));
    let out = ran.clone();
    let id = id.to_string();
    rt.update(move |ui, tx| {
        let items = crate::menus::items(crate::menus::ctx(ui));
        let item = items.iter().find(|i| i.item_id() == id).expect("menu item");
        out.set(item.invoke(ui, tx));
    });
    rt.frame(1.0 / 60.0);
    ran.get()
}

pub fn advance(rt: &mut Runtime<Ui>, secs: f32) {
    for _ in 0..(secs * 60.0) as usize {
        rt.frame(1.0 / 60.0);
    }
}

pub fn press(rt: &mut Runtime<Ui>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::NONE,
    });
    rt.frame(1.0 / 60.0);
}

/// Wraps a source and counts the bytes drawn from it.
pub struct Counting(pub Rc<Cell<usize>>, pub SeededRandom);

impl RandomSource for Counting {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
        self.0.set(self.0.get() + buf.len());
        self.1.fill(buf)
    }
}

pub struct Failing;

impl RandomSource for Failing {
    fn fill(&mut self, _: &mut [u8]) -> Result<(), RandomError> {
        Err(RandomError("test failure".into()))
    }
}

/// A fresh temp folder for a disk store.
pub fn temp_dir(name: &str) -> std::path::PathBuf {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("ching-er-{name}-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A runtime on `store`, with the load run as `on_ready` does in the app.
pub fn runtime_on(store: crate::store::Store) -> Runtime<Ui> {
    let mut rt = app::build_with(store).headless_runtime_with_on_ready(SIZE, Env::new(false, 1.0));
    rt.update(|ui, _| ui.random_override = Some(Box::new(SeededRandom::new(7))));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    rt
}

/// Waits (briefly) for a condition that a background task makes true.
pub fn wait_for(rt: &mut Runtime<Ui>, what: &str, mut ok: impl FnMut(&Runtime<Ui>) -> bool) {
    for _ in 0..400 {
        rt.frame(1.0 / 60.0);
        if ok(rt) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("timed out waiting for {what}");
}
