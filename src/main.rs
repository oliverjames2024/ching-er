//! Ching-er: a native I Ching app.
#![allow(dead_code)] // tokens and components are consumed by later milestones

mod actions;
mod app;
mod clock;
mod components;
mod copy;
mod scenes;
mod screens;
mod state;
mod store;
#[cfg(test)]
mod tests;
mod theme;

fn main() {
    rune::prewarm_gpu();
    app::build_with(store::Store::production()).run();
}
