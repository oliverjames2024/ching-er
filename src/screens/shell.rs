//! The window (DESIGN §7): the deep sidebar tone as the window background, the sidebar straight
//! on it, and the raised content panel with its fixed pane header and the scrolling page.

use super::pane::{self, Pane};
use super::sidebar;
use crate::state::Ui;
use crate::theme::{Theme, metrics, panel};
use rune::{Anim, Cx, El, ScrollPos, ScrollSpec, Transition, Tx, col, row};

/// Page padding for this window width (24 pt under 980 pt).
pub fn page_pad(window_w: f32) -> f32 {
    if window_w < 980.0 {
        metrics::PAGE_PAD_X_NARROW
    } else {
        metrics::PAGE_PAD_X
    }
}

pub fn window(ui: &Ui, cx: &Cx<Ui>, th: &Theme, mut pane: Pane) -> El {
    let w = cx.window_size().0;
    let header = pane::header(ui, th, &mut pane, cx.chrome_insets().trailing);
    // M-route: the page is keyed by route; it fades in with an 8 pt rise, and the old one fades
    // out quickly.
    let page = col()
        .key(format!("pane/page/{}", pane.key))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .items_center()
        .px(page_pad(w))
        .pt(metrics::PAGE_PAD_TOP)
        .pb(metrics::PAGE_PAD_BOTTOM)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .on_scroll_offset_state(|ui: &mut Ui, pos: ScrollPos, _tx: &mut Tx| {
            let scrolled = pos.offset[1] > 1.0;
            if ui.pane_scrolled != scrolled {
                ui.pane_scrolled = scrolled;
            }
        })
        .transition(Transition::opacity().combined(Transition::offset(0.0, 8.0)))
        .transition_motion(th.motion.smooth, th.motion.route_exit)
        .child(pane.page);
    let margin = metrics::PANEL_MARGIN;
    let panel_el = panel(
        col()
            .key("panel")
            .role("main")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .mt(margin)
            .mr(margin)
            .mb(margin)
            .fill(th.c.page)
            .clip_soft(0.0),
        th,
    )
    .child(header)
    .child(page);
    row()
        .key("window")
        .role("none")
        .w_full()
        .h_full()
        .fill(th.c.sidebar)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .child(sidebar::sidebar(ui, th))
        .child(panel_el)
}
