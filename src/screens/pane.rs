//! A screen's contribution to the window: what goes in the pane header and the page under it
//! (DESIGN §7).

use crate::state::Ui;
use crate::theme::{Theme, metrics};
use rune::{El, Transition, el, row, text};

pub struct Pane {
    /// Identifies the route for the M-route transition and keys the page.
    pub key: String,
    pub title: String,
    /// A back button, placed before the title.
    pub lead: Option<El>,
    /// A view switch beside the title.
    pub switch: Option<El>,
    /// Right-aligned actions, at most one Contrast button.
    pub actions: Vec<El>,
    pub page: El,
}

impl Pane {
    pub fn new(key: impl Into<String>, title: impl Into<String>, page: El) -> Pane {
        Pane {
            key: key.into(),
            title: title.into(),
            lead: None,
            switch: None,
            actions: Vec::new(),
            page,
        }
    }
}

/// The 56 pt header: title left, optional switch beside it, actions right. Its background drags
/// the window. `controls_trailing` is what the window's own controls take from the right edge
/// (the Windows caption buttons, a Linux frame's buttons; 0 on macOS): the actions stop short of
/// them. A divider fades in along the bottom once the page has scrolled.
pub fn header(ui: &Ui, th: &Theme, pane: &mut Pane, controls_trailing: f32) -> El {
    let title = text(std::mem::take(&mut pane.title))
        .key("pane/title")
        .role("heading")
        .level(1)
        .font(th.t.pane_title)
        .color(th.c.ink)
        .shrink()
        .truncate();
    let bar = row()
        .key("pane/header")
        .w_full()
        .h(metrics::PANE_HEADER_H - 1.0)
        .pl(metrics::PANE_PAD_X)
        .pr(pane_pad_right(controls_trailing))
        .gap(metrics::SPACE[3])
        .items_center()
        .window_drag()
        .children(pane.lead.take())
        .child(title)
        .children(pane.switch.take().map(|s| s.ml(metrics::SPACE[3])))
        .child(el().key("pane/spacer").grow(1.0))
        .children(std::mem::take(&mut pane.actions));
    let rule = el()
        .key("pane/rule")
        .w_full()
        .h(1.0)
        .fill(th.c.divider)
        .opacity(if ui.pane_scrolled { 1.0 } else { 0.0 })
        .opacity_motion(th.motion.quick)
        .a11y_hidden();
    rune::col().w_full().child(bar).child(rule)
}

/// M-stagger: a block fades in and rises 6 pt, `0.04 s` later for each index, capped at `0.24 s`.
pub fn stagger(el: El, index: usize) -> El {
    el.transition(Transition::opacity().combined(Transition::offset(0.0, 6.0)))
        .enter_delay((0.04 * index as f32).min(0.24))
}

/// Right padding of the pane header: the usual 24 pt, or enough to clear the window controls,
/// which sit over the panel's margin as well as the panel.
fn pane_pad_right(controls_trailing: f32) -> f32 {
    let clear = controls_trailing - metrics::PANEL_MARGIN + metrics::SPACE[3];
    if controls_trailing > 0.0 {
        clear.max(metrics::PANE_PAD_X)
    } else {
        metrics::PANE_PAD_X
    }
}
