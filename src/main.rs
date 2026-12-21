//! Ching-er: a native I Ching app.
#![allow(dead_code)] // tokens and components are consumed by later milestones

mod components;
mod copy;
mod scenes;
mod state;
mod theme;

use state::Ui;

fn main() {
    rune::prewarm_gpu();
    rune::run(rune::AppSpec::<Ui> {
        scenes: &[("components", |_| {})],
        ..rune::AppSpec::new("Ching-er", (1120.0, 780.0), Ui::default, scenes::view)
    });
}
