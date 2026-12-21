//! The guidance block (DESIGN §5.4): unboxed, centred, under the figures.

use crate::copy;
use crate::theme::{Theme, metrics};
use rune::{El, col, row, text};
use rune_kit::{IconButton, IconButtonVariant, glyphs};

/// A small muted label with an info button, above the guidance sentence in serif italic.
pub fn callout(th: &Theme, body: &str) -> El {
    let info = IconButton::new(&glyphs::INFO)
        .variant(IconButtonVariant::GhostMuted)
        .label(copy::GUIDANCE_INFO_LABEL)
        .help(copy::GUIDANCE_INFO_TIP)
        .build(&th.kit)
        .key("callout/info");
    col()
        .w_full()
        .max_w(560.0)
        .items_center()
        .gap(metrics::SPACE[2])
        .child(
            row()
                .items_center()
                .gap(metrics::SPACE[2])
                .child(
                    text(copy::GUIDANCE_LABEL)
                        .font(th.t.meta)
                        .color(th.c.ink_muted),
                )
                .child(info),
        )
        .child(
            text(body)
                .font(th.t.callout.italic())
                .color(th.c.ink)
                .wrap()
                .w_full()
                .align(rune::Align::Center),
        )
}
