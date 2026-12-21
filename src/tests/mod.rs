//! Headless app tests (TESTING §2): the real app, driven through Rune's `Runtime`.

mod cast;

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

pub fn tap(rt: &mut Runtime<Ui>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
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
