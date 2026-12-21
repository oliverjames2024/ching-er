//! The library (SPEC §5): the King Wen grid and the trigram matrix, behind the pane header's
//! view switch and search field.

mod grid;
mod matrix;

use super::pane::Pane;
use super::shell::page_pad;
use crate::actions;
use crate::copy;
use crate::state::{LibraryMode, Ui};
use crate::theme::{Theme, metrics, surface::surface};
use iching::Hexagram;
use iching::search::matches_hexagram;
use rune::{Cx, El, Key, KeyEvent, Tx, col, el, text};
use rune_kit::{SegmentedControl, TextInput, glyphs};

/// The search field's width in the pane header.
const SEARCH_W: f32 = 220.0;

pub fn pane(ui: &Ui, cx: &Cx<Ui>, th: &Theme) -> Pane {
    let w = cx.window_size().0;
    let avail = w - metrics::SIDEBAR_W - metrics::PANEL_MARGIN - 2.0 * page_pad(w);
    let query = ui.search.library.text.as_str();
    let hits: Vec<&Hexagram> = ui
        .lib
        .all()
        .iter()
        .filter(|h| matches_hexagram(h, query))
        .collect();
    let page = match ui.library_mode {
        LibraryMode::KingWen if hits.is_empty() => none_found(th),
        LibraryMode::KingWen => grid::grid(th, &hits, avail),
        LibraryMode::Matrix => matrix::matrix(ui, th, query, avail),
    };
    let mut pane = Pane::new("library", copy::PANE_LIBRARY, page);
    pane.switch = Some(switch(ui, th));
    pane.actions.push(search_field(ui, th));
    pane
}

fn none_found(th: &Theme) -> El {
    col().w_full().items_center().pt(metrics::SPACE[9]).child(
        text(copy::NO_HEXAGRAMS)
            .key("library/none")
            .font(th.t.ui)
            .color(th.c.ink_muted),
    )
}

fn switch(ui: &Ui, th: &Theme) -> El {
    let selected = match ui.library_mode {
        LibraryMode::KingWen => 0,
        LibraryMode::Matrix => 1,
    };
    SegmentedControl::new(&[copy::KING_WEN, copy::BY_TRIGRAMS], Some(selected))
        .key("library/mode")
        .label(copy::LIBRARY_VIEW_LABEL)
        .fit()
        .on_pick(|ui: &mut Ui, i: usize, _tx: &mut Tx| {
            actions::set_library_mode(
                ui,
                if i == 0 {
                    LibraryMode::KingWen
                } else {
                    LibraryMode::Matrix
                },
            );
        })
        .build(&th.kit)
}

fn search_field(ui: &Ui, th: &Theme) -> El {
    let mut input = TextInput::new(&ui.search.library)
        .placeholder(copy::SEARCH_HEXAGRAMS)
        .label(copy::SEARCH_HEXAGRAMS)
        .plain()
        .leading_icon(&glyphs::SEARCH)
        .width(None)
        .on_edit(|s: &mut Ui| &mut s.search.library)
        .on_key_preview(|ui: &mut Ui, e: &KeyEvent, tx: &mut Tx| match e.key {
            Key::Escape if !ui.search.library.text.is_empty() => {
                ui.search.library.replace_text("");
                true
            }
            Key::Escape => {
                tx.blur();
                true
            }
            _ => false,
        });
    if !ui.search.library.text.is_empty() {
        input = input.clear_button();
    }
    let input = input.build(&th.kit).key("library/search");
    surface(el().w(SEARCH_W).h(metrics::NAV_H), th)
        .radius(metrics::RADIUS_MD)
        .child(input)
}
