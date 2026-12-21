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
    // The Wayland app id and X11 class, so desktops match the window to its .desktop entry and icon.
    rune::set_app_id(store::APP_ID);
    rune::prewarm_gpu();
    theme::fonts::register();
    app::build_with(store::Store::production()).run();
}
