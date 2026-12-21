//! The sidebar (SPEC §2.1): nav rows, search, the grouped history list and the settings gear,
//! straight on the window's deep background (DESIGN §7).

mod history;
mod search;

use crate::actions;
use crate::components::icons;
use crate::copy;
use crate::state::{Route, Ui};
use crate::theme::{Theme, metrics};
use rune::{El, Icon, col, el, icon, row, text};
use rune_kit::glyphs;

pub fn sidebar(ui: &Ui, th: &Theme) -> El {
    let pad = metrics::SIDEBAR_PAD;
    let on_cast = ui.route == Route::Cast;
    let on_library = ui.route == Route::Library
        || matches!(ui.route, Route::Hexagram(_)) && !matches!(ui.back, Some(Route::Reading(_)));
    let nav = col()
        .w_full()
        .gap(2.0)
        .child(nav_row(
            th,
            "nav/new",
            &glyphs::PLUS,
            copy::NEW_READING,
            &crate::keys::new_reading(),
            on_cast,
            actions::new_reading,
        ))
        .child(nav_row(
            th,
            "nav/library",
            &icons::LIBRARY,
            copy::LIBRARY,
            &crate::keys::library(),
            on_library,
            actions::open_library,
        ));
    col()
        .key("sidebar")
        .w(metrics::SIDEBAR_W)
        .h_full()
        .pt(metrics::SIDEBAR_TOP)
        .pb(pad)
        .px(pad)
        .gap(metrics::SPACE[4])
        .window_drag()
        .child(nav)
        .child(search::field(ui, th))
        .child(history::list(ui, th))
        .child(nav_row(
            th,
            "sidebar/settings",
            &icons::GEAR,
            copy::SETTINGS,
            &crate::keys::settings(),
            false,
            actions::open_settings,
        ))
}

/// A 32 pt row: icon and label, the `selection` fill when active, a hover overlay otherwise.
fn nav_row(
    th: &Theme,
    key: &str,
    glyph: &'static Icon,
    label: &str,
    keys: &str,
    active: bool,
    on_press: fn(&mut Ui),
) -> El {
    let c = &th.c;
    let row = row()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .h(metrics::NAV_H)
        .px(metrics::SPACE[4])
        .gap(metrics::SPACE[4])
        .items_center()
        .radius(metrics::RADIUS_MD)
        .focusable(true)
        .hover(c.hover)
        .help(keys)
        .on_press(on_press)
        .child(icon(glyph, 16.0).color(if active { c.ink } else { c.ink_muted }))
        .child(
            text(label)
                .font(if active { th.t.ui_strong } else { th.t.ui })
                .color(c.ink),
        )
        .child(el().grow(1.0));
    if active { row.fill(c.selection) } else { row }
}
