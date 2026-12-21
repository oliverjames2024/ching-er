//! Headless fixture scenes (TESTING §3). The `components` scene is temporary (removed at M7).

pub mod history;
pub mod reading;

use crate::components::callout::callout;
use crate::components::coin::{CoinProps, coin, coin_unset, next_angle};
use crate::components::figure::{FigureRole, figure, lines_from_bits};
use crate::components::line::{LineState, empty_slot, line};
use crate::components::section::{RowFlags, line_row, section, section_label, text_row};
use crate::copy;
use crate::state::{Route, Ui};
use crate::theme::{Theme, metrics};
use iching::{CastMethod, SeededRandom, Toss};
use iching::{Coin, Guidance, Library, LineValue::*};
use rune::{El, col, row, text};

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

    let changing = section(
        th,
        copy::changing_lines_heading(),
        vec![
            line_row(
                th,
                cast[1],
                &iching::labels::line_label(false, 2),
                &primary.lines[1],
                RowFlags {
                    changing: true,
                    leads: false,
                    ..Default::default()
                },
            ),
            line_row(
                th,
                cast[3],
                &iching::labels::line_label(false, 4),
                &primary.lines[3],
                RowFlags {
                    changing: true,
                    leads: true,
                    ..Default::default()
                },
            ),
        ],
    );
    let primary_card = section(
        th,
        &copy::primary_heading(primary.number, &primary.pinyin),
        vec![
            text_row(th, copy::JUDGMENT, &primary.judgment, false),
            text_row(th, copy::IMAGE, &primary.image, false),
        ],
    );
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
                .gap(metrics::SPACE[8])
                .child(col().w_full().items_center().child(callout(th, &guidance)))
                .child(primary_card)
                .child(changing),
        )
}

/// Every named scene: deterministic, `Store::Memory`, seeded randomness.
pub type Scene = (&'static str, fn(&mut Ui));

pub const SCENES: &[Scene] = &[
    ("components", |ui| ui.route = Route::Components),
    ("cast-empty", |ui| seed(ui)),
    ("cast-three", |ui| {
        history::backdrop(ui);
        ui.cast.question.replace_text("Should I take the new job?");
        place(
            ui,
            &[
                (true, false, false),
                (false, false, false),
                (true, true, false),
            ],
        );
    }),
    ("cast-manual", |ui| {
        history::backdrop(ui);
        method(ui, CastMethod::Manual);
        place(ui, &[(false, true, true)]);
        ui.cast.cycle_manual(0);
        ui.cast.cycle_manual(0);
        ui.cast.cycle_manual(1);
    }),
    ("cast-yarrow", |ui| {
        history::backdrop(ui);
        method(ui, CastMethod::YarrowOdds);
        for v in [iching::LineValue::OldYang, iching::LineValue::YoungYin] {
            ui.cast.place(Toss::from_value(v));
        }
    }),
    ("cast-random-error", |ui| {
        history::backdrop(ui);
        ui.cast.random_error = Some(iching::RandomError("getentropy failed".into()).to_string());
    }),
    ("reading-none", |ui| {
        history::backdrop(ui);
        reading::none(ui);
    }),
    ("reading-one", |ui| {
        history::backdrop(ui);
        reading::one(ui);
    }),
    ("reading-two", |ui| {
        history::backdrop(ui);
        reading::two(ui);
    }),
    ("reading-four", |ui| {
        history::backdrop(ui);
        reading::four(ui);
    }),
    ("reading-six-qian", |ui| {
        history::backdrop(ui);
        reading::six_qian(ui);
    }),
    ("reading-copied", |ui| {
        history::backdrop(ui);
        reading::copied(ui);
    }),
    ("reading-open", |ui| {
        history::backdrop(ui);
        reading::all_open(ui);
    }),
    ("history-many", history::many),
    ("library", history::library),
    ("library-matrix", history::library_matrix),
    ("library-search", history::library_search),
    ("hexagram-3", history::hexagram_3),
];

fn seed(ui: &mut Ui) {
    ui.random_override = Some(Box::new(SeededRandom::new(0xC0FFEE)));
}

fn method(ui: &mut Ui, m: CastMethod) {
    ui.settings.method = m;
    ui.cast = crate::screens::cast::machine::CastScreen::new(m);
}

/// Lands tosses straight into the cast, each as three coins: `true` is plain (3).
fn place(ui: &mut Ui, tosses: &[(bool, bool, bool)]) {
    use iching::Coin::{Inscribed, Plain};
    let face = |p: bool| if p { Plain } else { Inscribed };
    for (i, (a, b, c)) in tosses.iter().enumerate() {
        let coins = [face(*a), face(*b), face(*c)];
        let toss = Toss::from_coins(coins);
        ui.cast.place(toss);
        for (j, f) in coins.iter().enumerate() {
            ui.cast.angles[j] =
                crate::components::coin::next_angle(ui.cast.angles[j], *f, i as u32);
            ui.cast.faces[j] = *f;
        }
    }
}
