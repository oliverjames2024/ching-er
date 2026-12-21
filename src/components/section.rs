//! Section label, text block and line card (DESIGN §5.4).

use crate::copy;
use crate::theme::{Theme, metrics};
use rune::{El, col, el, row, text};

/// `label_caps` in `ink_muted`, upper-cased.
pub fn section_label(th: &Theme, label: &str) -> El {
    text(label.to_uppercase())
        .font(th.t.label_caps)
        .color(th.c.ink_muted)
}

/// A labelled serif block (Judgment / Image): label column 96 pt, serif body beside it.
pub fn text_block(th: &Theme, label: &str, body: &str) -> El {
    row()
        .w_full()
        .gap(metrics::SPACE[5])
        .child(
            text(label)
                .font(th.t.ui_strong)
                .color(th.c.ink_muted)
                .w(96.0)
                .pt(3.0),
        )
        .child(
            text(body)
                .font(th.t.body_serif)
                .color(th.c.ink)
                .wrap()
                .grow(1.0)
                .min_w(0.0),
        )
}

/// Which extras a line card carries.
#[derive(Clone, Copy, Debug, Default)]
pub struct CardFlags {
    /// Changing line: tinted fill, accent left edge and the "changing" tag.
    pub changing: bool,
    /// The line the guidance points at: "★ leads" badge.
    pub leads: bool,
}

/// A line card: title (the line label), the line text, optional tag and badge.
pub fn line_card(th: &Theme, title: &str, body: &str, flags: CardFlags) -> El {
    let c = &th.c;
    let mut head = row()
        .w_full()
        .items_center()
        .gap(metrics::SPACE[3])
        .child(text(title).font(th.t.headline).color(c.ink));
    if flags.leads {
        head = head.child(
            text(copy::LEADS_BADGE)
                .font(th.t.meta)
                .color(c.accent_ink)
                .px(metrics::SPACE[3])
                .py(2.0)
                .radius(metrics::RADIUS_SM)
                .fill(c.accent)
                .transition_motion(th.motion.bouncy, th.motion.quick),
        );
    }
    if flags.changing {
        head = head.child(el().grow(1.0)).child(
            text(copy::CHANGING_TAG)
                .font(th.t.meta)
                .color(c.accent)
                .px(metrics::SPACE[2])
                .py(2.0)
                .radius(metrics::RADIUS_SM)
                .border(1.0, c.accent),
        );
    }
    let body = col().w_full().gap(metrics::SPACE[3]).child(head).child(
        text(body)
            .font(th.t.body_serif)
            .color(c.ink)
            .wrap()
            .w_full(),
    );
    let mut card = row()
        .w_full()
        .radius(metrics::RADIUS_MD)
        .border(1.0, c.hairline)
        .fill(if flags.changing {
            c.accent_soft
        } else {
            c.surface
        })
        .clip_rounded(metrics::RADIUS_MD);
    if flags.changing {
        card = card.child(el().w(3.0).fill(c.accent).self_stretch());
    }
    card.child(
        el().grow(1.0)
            .min_w(0.0)
            .px(metrics::SPACE[6])
            .py(metrics::SPACE[5])
            .child(body),
    )
}
