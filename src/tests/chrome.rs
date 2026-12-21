//! Window controls (DESIGN §7): the pane header's actions stop short of whatever the window draws
//! at its trailing edge (Windows caption buttons, a Linux frame's buttons), and keep their
//! macOS place when nothing is there.

use super::*;
use crate::scenes::reading as scene;
use rune::ChromeInsets;

fn right_edge_of_actions(trailing: f32) -> f32 {
    let mut rt = runtime();
    rt.set_chrome_insets(ChromeInsets::new(0.0, trailing, 40.0));
    rt.update(|ui, _| scene::two(ui));
    advance(&mut rt, 1.0);
    let ([x, _, w, _], _) = rt.presented("reading/more").expect("overflow button");
    x + w
}

#[test]
fn header_actions_clear_the_caption_buttons() {
    let with_buttons = right_edge_of_actions(138.0);
    assert!(
        with_buttons <= SIZE.0 - 138.0,
        "actions end at {with_buttons}, caption buttons start at {}",
        SIZE.0 - 138.0
    );
}

#[test]
fn header_is_unchanged_without_window_controls() {
    // 8 pt panel margin plus the 24 pt header padding.
    let edge = right_edge_of_actions(0.0);
    assert!((edge - (SIZE.0 - 32.0)).abs() < 1.0, "{edge}");
}
