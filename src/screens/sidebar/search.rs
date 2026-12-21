//! The history search field (SPEC §2.1). ⌘F focuses it; Esc clears it, then leaves it.

use super::history;
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use rune::{El, Key, KeyEvent, Tx, el};
use rune_kit::{TextInput, glyphs};

pub fn field(ui: &Ui, th: &Theme) -> El {
    let mut input = TextInput::new(&ui.search.sidebar)
        .placeholder(copy::SEARCH_READINGS)
        .label(copy::SEARCH_READINGS)
        .plain()
        .leading_icon(&glyphs::SEARCH)
        .width(None)
        .on_edit(|s: &mut Ui| &mut s.search.sidebar)
        .on_key_preview(key);
    if !ui.search.sidebar.text.is_empty() {
        input = input.clear_button();
    }
    let input = input.build(&th.kit).key("sidebar/search");
    el().w_full()
        .h(metrics::NAV_H)
        .radius(metrics::RADIUS_MD)
        .fill(th.c.hover)
        .help(crate::keys::search())
        .child(input)
}

/// Esc clears the query; on an empty field it hands focus back to the page. ↓ moves into the
/// first matching row.
fn key(ui: &mut Ui, e: &KeyEvent, tx: &mut Tx) -> bool {
    match e.key {
        Key::Escape if !ui.search.sidebar.text.is_empty() => {
            ui.search.sidebar.replace_text("");
            true
        }
        Key::Escape => {
            tx.blur();
            true
        }
        Key::Down => match history::visible_history(ui).first() {
            Some(r) => {
                tx.focus(history::row_key(&r.id.0), true);
                true
            }
            None => false,
        },
        _ => false,
    }
}
