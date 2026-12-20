//! Ching-er: a native I Ching app. M0 scaffold: an empty window with the `page` colour.

use rune::{AppSpec, Color, Cx, El, col};

struct Ui;

fn view(_ui: &Ui, cx: &mut Cx<Ui>) -> El {
    // Minimal inline token for M0; M2 replaces this with the real theme module.
    let page = if cx.system_dark() {
        Color::srgb(0x121110)
    } else {
        Color::srgb(0xF4EFE6)
    };
    col().w_full().h_full().fill(page)
}

fn main() {
    rune::prewarm_gpu();
    rune::run(AppSpec::<Ui>::new("Ching-er", (1120.0, 780.0), || Ui, view));
}
