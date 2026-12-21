//! The grouped history list: 52 pt rows, newest first, filtered by the search field.

use crate::actions;
use crate::components::glyph::hexagram_glyph;
use crate::copy;
use crate::state::{Route, Ui};
use crate::theme::{Theme, metrics};
use iching::labels::{Civil, DateGroup, date_group};
use iching::{Reading, ReadingId, search};
use rune::{
    El, Key, KeyEvent, PointerPress, PopupItem, PopupMenu, ScrollSpec, Transition, Tx, col, el,
    row, text,
};

/// Widths of the drawn primary and relating hexagram marks.
const MARK_W: f32 = 18.0;
const REL_W: f32 = 12.0;
/// The lead is fixed so titles line up: the primary mark, or the primary and the relating mark.
const LEAD_W: f32 = 36.0;

pub fn row_key(id: &str) -> String {
    format!("history/row/{id}")
}

/// The readings that match the search field, newest first.
pub(super) fn visible_history(ui: &Ui) -> Vec<&Reading> {
    let query = ui.search.sidebar.text.as_str();
    let mut out: Vec<(usize, &Reading)> = ui
        .history
        .readings
        .iter()
        .enumerate()
        .filter(|(_, r)| search::matches_reading(r, ui.lib, query))
        .collect();
    // Newest first; readings made in the same millisecond keep their order of arrival.
    out.sort_by_key(|(i, r)| std::cmp::Reverse((r.created_at_ms, *i)));
    out.into_iter().map(|(_, r)| r).collect()
}

/// The reading the sidebar highlights: the one on screen, or the one a hexagram page came from.
fn highlighted(ui: &Ui) -> Option<&ReadingId> {
    match (&ui.route, &ui.back) {
        (Route::Reading(id), _) => Some(id),
        (Route::Hexagram(_), Some(Route::Reading(id))) => Some(id),
        _ => None,
    }
}

pub fn list(ui: &Ui, th: &Theme) -> El {
    let shell = col()
        .key("history")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let readings = visible_history(ui);
    if readings.is_empty() {
        return shell.child(empty(ui, th));
    }
    let now = ui.clock.now_ms();
    let off = ui.clock.utc_offset(now);
    let selected = highlighted(ui);
    let mut list = col()
        .key("history/list")
        .role("list")
        .w_full()
        .focus_group()
        .focus_follows();
    let mut last: Option<DateGroup> = None;
    for r in readings {
        let group = date_group(now, r.created_at_ms, off);
        if last != Some(group) {
            list = list.child(group_label(th, group, last.is_none()));
            last = Some(group);
        }
        let on = selected == Some(&r.id);
        list = list.child(history_row(ui, th, r, group == DateGroup::Today, on));
    }
    shell.child(list)
}

fn empty(ui: &Ui, th: &Theme) -> El {
    let query = ui.search.sidebar.text.trim();
    let message = if query.is_empty() {
        copy::HISTORY_EMPTY.to_string()
    } else {
        copy::no_matches(query)
    };
    col()
        .key("history/empty")
        .w_full()
        .px(metrics::SPACE[5])
        .pt(metrics::SPACE[7])
        .child(
            text(message)
                .font(th.t.ui)
                .color(th.c.ink_muted)
                .wrap()
                .w_full()
                .align(rune::Align::Center),
        )
}

fn group_label(th: &Theme, g: DateGroup, first: bool) -> El {
    text(copy::group_title(g))
        .key(format!("history/group/{g:?}"))
        .font(th.t.section)
        .color(th.c.ink_muted)
        .px(metrics::SPACE[4])
        .pt(if first {
            metrics::SPACE[1]
        } else {
            metrics::SPACE[5]
        })
        .pb(metrics::SPACE[2])
}

fn history_row(ui: &Ui, th: &Theme, r: &Reading, today: bool, on: bool) -> El {
    let c = &th.c;
    let hex = r.primary_hexagram(ui.lib);
    let civil = Civil::from_ms(r.created_at_ms, ui.clock.utc_offset(r.created_at_ms));
    // A long, multi-line question shows its first line; the row truncates it.
    let question = r.question.trim().lines().next().unwrap_or("").trim();
    let title = if question.is_empty() {
        text(copy::UNTITLED)
            .font(th.t.ui.italic())
            .color(c.ink_muted)
    } else {
        text(question)
            .font(if on { th.t.ui_strong } else { th.t.ui })
            .color(c.ink)
    };
    let mut lead = row()
        .w(LEAD_W)
        .items_center()
        .gap(metrics::SPACE[3])
        .child(hexagram_glyph(hex.bits, MARK_W, c.ink));
    if let Some(rel) = r.relating_hexagram(ui.lib) {
        lead = lead.child(hexagram_glyph(rel.bits, REL_W, c.ink_muted));
    }
    let body = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(metrics::SPACE[1])
        .child(title.truncate())
        .child(
            text(copy::history_meta(hex, &civil, today))
                .font(th.t.meta)
                .color(c.ink_muted)
                .truncate(),
        );
    let id = r.id.clone();
    let key_id = r.id.clone();
    let menu_id = r.id.clone();
    let has_question = !question.is_empty();
    let label = copy::history_row_label(question, hex, r.relating_hexagram(ui.lib), &civil, today);
    let row = el()
        .key(row_key(&r.id.0))
        .role("listitem")
        .label(label)
        .w_full()
        .h(metrics::ROW_H)
        .px(metrics::SPACE[4])
        .gap(metrics::SPACE[2])
        .items_center()
        .radius(metrics::RADIUS_MD)
        .focusable(true)
        .focus_selected(on)
        .motion(th.motion.smooth)
        .transition(Transition::opacity().combined(Transition::offset(0.0, -12.0)))
        .transition_motion(th.motion.smooth, th.motion.route_exit)
        .on_press(move |ui: &mut Ui| actions::open_reading(ui, &id))
        .on_key(move |ui: &mut Ui, e: &KeyEvent, _tx: &mut Tx| {
            if matches!(e.key, Key::Backspace | Key::Delete) && !e.mods.cmd {
                actions::request_delete_id(ui, &key_id);
                return true;
            }
            false
        })
        .on_secondary_press(move |_ui: &mut Ui, p: PointerPress, tx: &mut Tx| {
            let menu = PopupMenu::new()
                .item(PopupItem::new("copy-chat", copy::COPY_READING))
                .item(PopupItem::new("copy-question", copy::COPY_QUESTION).enabled(has_question))
                .separator()
                .item(PopupItem::new("delete", copy::DELETE_MENU).destructive(true));
            let id = menu_id.clone();
            tx.popup_menu(
                menu,
                p,
                move |ui: &mut Ui, picked: Option<&str>, tx: &mut Tx| match picked {
                    Some("copy-chat") => actions::copy_chat_of(ui, tx, &id),
                    Some("copy-question") => actions::copy_question_of(ui, tx, &id),
                    Some("delete") => actions::request_delete_id(ui, &id),
                    _ => {}
                },
            );
        })
        .child(lead)
        .child(body);
    if on {
        row.fill(c.selection)
    } else {
        row.hover(c.hover)
    }
}
