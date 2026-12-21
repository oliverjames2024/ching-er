//! The cast screen (SPEC §3).

mod forming;
mod header;
pub mod machine;
mod stage;

use super::pane::Pane;
use crate::actions;
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics, surface::surface};
use rune::{Cx, El, col, text};
use rune_kit::{Button, ButtonVariant, Callout, CalloutVariant, TextArea};

const SP: [f32; 12] = metrics::SPACE;

pub fn pane(ui: &Ui, cx: &Cx<Ui>, th: &Theme, layer: &mut Vec<El>) -> Pane {
    // One centred column: the forming hexagram leads, the coins sit right under it.
    let work = col()
        .w_full()
        .items_center()
        .gap(SP[4])
        .child(forming::forming(
            th,
            ui.lib,
            &ui.cast,
            figure_width(cx.window_size().1),
        ))
        .child(stage::stage(ui, th));
    let mut content = col()
        .w_full()
        .max_w(metrics::CAST_MAX_W)
        .gap(SP[7])
        .child(question(ui, th));
    if let Some(msg) = &ui.cast.random_error {
        content = content.child(error_callout(th, msg));
    }
    content = content.child(work);
    let page = col()
        .key("cast/page")
        .focusable(true)
        .focus_ring(0.0, 0.0, th.c.page.alpha(0.0))
        .w_full()
        .items_center()
        .child(content);
    let mut pane = Pane::new("cast", copy::PANE_CAST, page);
    pane.actions = header::actions(ui, th, layer);
    pane
}

/// The forming figure's width: the reading figure's `fig_md` when the window is tall, shrinking
/// toward `fig_sm` in a short one (the page scrolls if even that does not fit).
fn figure_width(window_h: f32) -> f32 {
    let room = window_h - FIXED_H;
    ((room / FIGURE_ASPECT / 4.0).floor() * 4.0).clamp(metrics::FIG_SM, metrics::FIG_MD)
}

/// Everything in the column but the figure, with the window chrome, in points (measured).
const FIXED_H: f32 = 530.0;
/// A figure's height over its width: six lines and five gaps.
const FIGURE_ASPECT: f32 = 0.915;

fn question(ui: &Ui, th: &Theme) -> El {
    col()
        .w_full()
        .gap(SP[3])
        .child(text(copy::QUESTION_LABEL).font(th.t.title).color(th.c.ink))
        .child(
            surface(col().w_full().radius(metrics::RADIUS_MD), th).child(
                TextArea::new(&ui.cast.question)
                    .placeholder(copy::QUESTION_PLACEHOLDER)
                    .plain()
                    .return_inserts_newline(true)
                    // Plain Return writes a new line; the primary key with Return tosses.
                    .on_key_preview(|ui: &mut Ui, e: &rune::KeyEvent, tx: &mut rune::Tx| {
                        let toss = e.key == rune::Key::Enter && e.mods.cmd;
                        if toss {
                            actions::toss(ui, tx);
                        }
                        toss
                    })
                    .auto_grow(3, 10)
                    .width(None)
                    .on_edit(|s: &mut Ui| &mut s.cast.question)
                    .build(&th.kit)
                    .key("cast/question"),
            ),
        )
}

/// The randomness failure notice (SPEC §6): the kit's danger callout.
fn error_callout(th: &Theme, detail: &str) -> El {
    Callout::new()
        .variant(CalloutVariant::Danger)
        .description(copy::RANDOM_ERROR)
        .action(
            Button::new(copy::TRY_AGAIN)
                .variant(ButtonVariant::Neutral)
                .on_press(actions::retry_random)
                .build(&th.kit)
                .key("cast/random-retry"),
        )
        .build(&th.kit)
        .key("cast/random-error")
        .help(detail.to_string())
}
