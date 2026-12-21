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
use rune::{Cx, El, col, row, text};
use rune_kit::{Button, ButtonVariant, Callout, CalloutVariant, TextArea};

const SP: [f32; 12] = metrics::SPACE;

pub fn pane(ui: &Ui, cx: &Cx<Ui>, th: &Theme, layer: &mut Vec<El>) -> Pane {
    let narrow = cx.window_size().0 < 980.0;
    let figure = col()
        .w(240.0)
        .items_center()
        .child(forming::forming(th, ui.lib, &ui.cast));
    let stage = stage::stage(ui, th);
    let work = if narrow {
        col()
            .w_full()
            .items_center()
            .gap(SP[8])
            .child(stage)
            .child(figure)
    } else {
        row()
            .w_full()
            .items_center()
            .child(row().grow(1.0).justify_center().child(stage))
            .child(figure)
    };
    let mut content = col()
        .w_full()
        .max_w(metrics::CAST_MAX_W)
        .gap(SP[8])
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
