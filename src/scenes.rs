//! Headless fixture scenes (TESTING §3). The `components` scene is temporary (removed at M7).

use crate::components::callout::callout;
use crate::components::coin::{CoinProps, coin, coin_unset, next_angle};
use crate::components::figure::{FigureRole, figure, lines_from_bits};
use crate::components::line::{LineState, empty_slot, line};
use crate::components::section::{CardFlags, line_card, section_label, text_block};
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::{Coin, Guidance, Library, LineValue::*};
use rune::{Cx, El, col, row, text};

pub fn components(th: &Theme) -> El {
    let lib = Library::bundled();
    // Hexagram 3 with changing lines 2 and 4 (SPEC §4 example), bottom line first.
    let cast = [YoungYang, OldYin, YoungYin, OldYin, YoungYang, YoungYin];
    let primary = lib.by_bits(iching::Bits(
        cast.iter()
            .enumerate()
            .fold(0u8, |b, (i, v)| b | (v.is_yang() as u8) << i),
    ));
    let relating_bits = iching::Bits(
        cast.iter()
            .enumerate()
            .fold(0u8, |b, (i, v)| b | (v.changed().is_yang() as u8) << i),
    );
    let relating = lib.by_bits(relating_bits);
    let w = 168.0;
    let caption = |s: &str| text(s).font(th.t.meta).color(th.c.ink_muted);
    let block = |label: &str, body: El| {
        col()
            .gap(metrics::SPACE[4])
            .child(section_label(th, label))
            .child(body)
    };

    let lines_row = row()
        .gap(metrics::SPACE[8])
        .items_center()
        .child(line(th, YoungYang, 120.0, LineState::Plain))
        .child(line(th, YoungYin, 120.0, LineState::Plain))
        .child(
            row()
                .w(150.0)
                .child(line(th, OldYang, 120.0, LineState::Changing)),
        )
        .child(
            row()
                .w(150.0)
                .child(line(th, OldYin, 120.0, LineState::Changing)),
        )
        .child(line(th, YoungYang, 120.0, LineState::Changed))
        .child(empty_slot(th, 3, 120.0));

    let figures = row()
        .gap(metrics::SPACE[11])
        .items_start()
        .child(
            col()
                .gap(metrics::SPACE[4])
                .items_center()
                .child(figure(
                    th,
                    &cast,
                    FigureRole::Primary,
                    w,
                    "demo",
                    Some(primary),
                ))
                .child(caption("Primary")),
        )
        .child(
            col()
                .gap(metrics::SPACE[4])
                .items_center()
                .child(figure(
                    th,
                    &cast,
                    FigureRole::Relating,
                    w,
                    "demo",
                    Some(relating),
                ))
                .child(caption("Relating")),
        )
        .child(
            col()
                .gap(metrics::SPACE[4])
                .items_center()
                .child(figure(
                    th,
                    &lines_from_bits(primary.bits),
                    FigureRole::Plain,
                    w,
                    "demo",
                    Some(primary),
                ))
                .child(caption("Plain")),
        );

    let coins = row()
        .gap(metrics::SPACE[8])
        .items_start()
        .child(coin(
            th,
            &CoinProps::new("c1", 1, next_angle(0.0, Coin::Plain, 0), Coin::Plain),
        ))
        .child(coin(
            th,
            &CoinProps::new(
                "c2",
                2,
                next_angle(0.0, Coin::Inscribed, 0),
                Coin::Inscribed,
            ),
        ))
        .child(coin(th, &CoinProps::new("c3", 3, 0.6, Coin::Plain)))
        .child(coin(th, &CoinProps::new("c4", 4, 0.0, Coin::Plain)))
        .child(coin_unset(th, "c5", 5));

    let cards = col()
        .w_full()
        .gap(metrics::SPACE[4])
        .child(line_card(
            th,
            &iching::labels::line_label(false, 2),
            &primary.lines[1],
            CardFlags::default(),
        ))
        .child(line_card(
            th,
            &iching::labels::line_label(false, 4),
            &primary.lines[3],
            CardFlags {
                changing: true,
                leads: true,
            },
        ));
    let guidance =
        Guidance::for_lines(&[2, 4], primary.number).copy(lib, primary.bits, Some(relating_bits));

    col()
        .w_full()
        .h_full()
        .fill(th.c.page)
        .px(metrics::SPACE[10])
        .py(metrics::SPACE[8])
        .gap(metrics::SPACE[8])
        .child(block("Lines", lines_row))
        .child(block("Figures", figures))
        .child(block("Coins", coins))
        .child(
            col()
                .w(metrics::READING_MAX_W)
                .gap(metrics::SPACE[5])
                .child(callout(th, &guidance))
                .child(section_label(
                    th,
                    &copy::primary_heading(primary.number, &primary.pinyin),
                ))
                .child(text_block(th, copy::JUDGMENT, &primary.judgment))
                .child(cards),
        )
}

pub fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    let th = Theme::new(cx.system_dark(), &ui.settings).with_reduced_motion(cx.is_reduced_motion());
    components(&th)
}
