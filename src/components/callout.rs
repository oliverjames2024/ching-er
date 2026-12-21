//! The guidance callout (DESIGN §5.4).

use crate::copy;
use crate::theme::{Theme, metrics};
use rune::{El, el, row, text};

/// `surface` fill, 3 pt accent bar on the left, 15 pt serif text and an info button.
pub fn callout(th: &Theme, body: &str) -> El {
    let c = &th.c;
    let info = el()
        .key("callout/info")
        .role("button")
        .label(copy::GUIDANCE_INFO_LABEL)
        .help(copy::GUIDANCE_INFO_TIP)
        .size(20.0, 20.0)
        .radius(10.0)
        .border(1.0, c.ink_faint)
        .center()
        .hover_fill(c.hover)
        .child(text("i").font(th.t.meta).color(c.ink_muted).a11y_hidden());
    row()
        .w_full()
        .radius(metrics::RADIUS_MD)
        .fill(c.surface)
        .clip_rounded(metrics::RADIUS_MD)
        .child(el().w(3.0).fill(c.accent).self_stretch())
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .gap(metrics::SPACE[5])
                .px(metrics::SPACE[6])
                .py(metrics::SPACE[4])
                .child(
                    text(body)
                        .font(th.t.callout)
                        .color(c.ink)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(info),
        )
}
