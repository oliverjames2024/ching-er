//! Ching-er: a native I Ching app.

mod actions;
mod app;
mod clock;
mod components;
mod copy;
mod keys;
mod menus;
mod scenes;
mod screens;
mod state;
mod store;
#[cfg(test)]
mod tests;
mod theme;

fn main() {
    rune::prewarm_gpu();
    theme::fonts::register();
    app::build_with(store::Store::production()).run();
}
