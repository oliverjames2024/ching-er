//! The About sheet (SPEC §7): name, version, sources, the randomness explanation and credits.

use crate::actions;
use crate::components::section::section_label;
use crate::copy;
use crate::state::{Dialog, Ui};
use crate::theme::{Theme, metrics};
use rune::{Color, El, Key, KeyEvent, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog as KitDialog};

const WIDTH: f32 = 460.0;

fn paragraph(th: &Theme, s: &str) -> El {
    text(s).font(th.t.ui).color(th.c.ink).wrap().w_full()
}

fn block(th: &Theme, label: &str, body: Vec<El>) -> El {
    col()
        .w_full()
        .gap(metrics::SPACE[2])
        .child(section_label(th, label).pl(0.0))
        .children(body)
}

fn body(th: &Theme) -> El {
    let credits = copy::ABOUT_CREDITS
        .iter()
        .map(|c| {
            text(*c)
                .font(th.t.meta)
                .color(th.c.ink_muted)
                .wrap()
                .w_full()
        })
        .collect();
    col()
        .w_full()
        .gap(metrics::SPACE[7])
        .child(
            col()
                .gap(metrics::SPACE[1])
                .child(text(copy::APP_NAME).font(th.t.title).color(th.c.ink))
                .child(text(copy::version()).font(th.t.meta).color(th.c.ink_muted))
                .child(text(copy::MADE_BY).font(th.t.meta).color(th.c.ink_muted)),
        )
        .child(block(
            th,
            "Sources",
            vec![paragraph(th, copy::ABOUT_SOURCES)],
        ))
        .child(block(
            th,
            "Randomness",
            vec![paragraph(th, copy::ABOUT_RANDOMNESS)],
        ))
        .child(block(th, "Credits", credits))
}

pub fn mount(ui: &Ui, th: &Theme, layer: &mut Vec<El>) {
    let done = Button::new(copy::DONE)
        .variant(ButtonVariant::Contrast)
        .shortcut(crate::keys::enter())
        .on_press(actions::cancel_dialog)
        .build(&th.kit)
        .key("about/done");
    let footer = row()
        .w_full()
        .justify_end()
        .py(metrics::SPACE[1])
        .child(done);
    KitDialog::new("about", copy::ABOUT_LINK)
        .width(WIDTH)
        .fit()
        .body_padded(true)
        .footer_fill(Color::TRANSPARENT)
        .open(ui.dialog == Some(Dialog::About))
        .on_close(actions::cancel_dialog)
        .on_key(|ui: &mut Ui, e: &KeyEvent, _tx: &mut Tx| {
            let done = e.key == Key::Enter && !e.mods.cmd;
            if done {
                actions::cancel_dialog(ui);
            }
            done
        })
        .child(body(th))
        .footer(footer)
        .build(&th.kit, layer);
}
