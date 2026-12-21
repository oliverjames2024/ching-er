//! The coin stage: coins (or the yarrow bundle), the result chip, the buttons and the line count.

use super::machine::CastScreen;
use crate::actions;
use crate::components::coin::{CoinProps, JUMP, coin, coin_unset};
use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use iching::CastMethod;
use rune::{El, Transition, col, el, row, text};
use rune_kit::{Button, ButtonVariant};

const SP: [f32; 12] = metrics::SPACE;

pub fn stage(ui: &Ui, th: &Theme) -> El {
    let c = &ui.cast;
    let body = match c.method() {
        CastMethod::YarrowOdds => bundle(th, c),
        _ => coins(ui, th),
    };
    col()
        .key("cast/stage")
        .items_center()
        .gap(SP[5])
        .child(body)
        .child(chip_slot(th, c))
        .child(buttons(th, c))
        .child(count(th, c))
}

fn coins(ui: &Ui, th: &Theme) -> El {
    let c = &ui.cast;
    let manual = c.method() == CastMethod::Manual;
    let tm = th.motion.timings(th.reduced_motion);
    let t = tm.pick(c.auto);
    let untouched = c.partial.is_empty() && c.last.is_none() && !c.in_flight();
    let mut r = row().gap(SP[7]).pt(JUMP);
    for i in 0..3 {
        let key = format!("cast/coin/{i}");
        let slot = if manual && c.manual[i].is_none() {
            coin_unset(th, &key, i as u8 + 1)
        } else {
            let mut p = CoinProps::new(key.clone(), i as u8 + 1, c.angles[i], c.faces[i]);
            p.lift = if c.air { -JUMP } else { 0.0 };
            p.scale = if c.pulse { 1.06 } else { 1.0 };
            p.opacity = if untouched && !manual { 0.4 } else { 1.0 };
            p.delay = t.stagger * i as f32;
            p.fast = c.auto;
            coin(th, &p)
        };
        let mut slot = el().key(format!("cast/slot/{i}")).child(slot);
        if manual {
            slot = slot
                .on_press(move |ui: &mut Ui| actions::toggle_manual_coin(ui, i))
                .help(copy::COIN_HELP);
        }
        r = r.child(slot);
    }
    r
}

/// Yarrow odds: one stalk bundle that rises a little and pulses on each draw.
fn bundle(th: &Theme, c: &CastScreen) -> El {
    let ink = th.c.ink_muted;
    let mut fan = el().size(112.0, 72.0);
    let n = 13;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32 - 0.5;
        let h = 68.0 - 10.0 * (t * 2.0).abs();
        fan = fan.child(
            el().size(3.0, h)
                .radius(1.5)
                .fill(ink)
                .absolute(54.5 + t * 64.0, 2.0 + (68.0 - h) * 0.5)
                .rotate(t * 0.3),
        );
    }
    let band = el()
        .size(26.0, 6.0)
        .radius(3.0)
        .fill(th.c.ink_faint)
        .absolute(43.0, 33.0)
        .opacity(0.9);
    let lift = if c.air && !th.reduced_motion {
        -16.0
    } else {
        0.0
    };
    let scale = if c.pulse || c.air { 1.04 } else { 1.0 };
    el().key("cast/bundle").pt(JUMP - 16.0).child(
        col()
            .key("cast/bundle/card")
            .w(metrics::COIN * 2.0)
            .h(metrics::COIN)
            .items_center()
            .justify_center()
            .gap(SP[3])
            .role("image")
            .label(copy::YARROW_LABEL)
            .offset(0.0, lift)
            .offset_motion(th.motion.coin_rise)
            .scale(scale)
            .scale_motion(th.motion.bouncy)
            .child(fan.child(band).a11y_hidden()),
    )
}

fn chip_slot(th: &Theme, c: &CastScreen) -> El {
    let toss = if c.method() == CastMethod::Manual && c.manual.iter().any(|m| m.is_some()) {
        match c.manual_toss() {
            Some(t) => Some((copy::chip_text(&t, c.method()), t.value.is_changing())),
            None => Some((copy::manual_sum(&c.manual), false)),
        }
    } else if c.in_flight() {
        None
    } else {
        c.last
            .map(|t| (copy::chip_text(&t, c.method()), t.value.is_changing()))
    };
    let slot = row().h(32.0).items_center().justify_center();
    match toss {
        Some((label, changing)) => slot.child(chip(th, &label, changing)),
        None => slot,
    }
}

/// The result: plain centred text. A changing line adds the word "changing" in the accent.
fn chip(th: &Theme, label: &str, changing: bool) -> El {
    let t = |s: String, color| text(s).font(th.t.ui).color(color);
    let mut r = row()
        .key("cast/chip")
        .items_center()
        .transition(Transition::opacity().combined(Transition::offset(0.0, 6.0)))
        .transition_motion(th.motion.smooth, th.motion.quick);
    match (changing, label.strip_suffix(copy::CHANGING_TAG)) {
        (true, Some(head)) => {
            r = r
                .child(t(head.to_string(), th.c.ink_muted))
                .child(t(copy::CHANGING_TAG.to_string(), th.c.accent));
        }
        _ => r = r.child(t(label.to_string(), th.c.ink_muted)),
    }
    r
}

fn buttons(th: &Theme, c: &CastScreen) -> El {
    let k = &th.kit;
    let mut r = row().items_center().gap(SP[5]);
    if c.method() == CastMethod::Manual {
        let ready = c.can_add() && c.manual_toss().is_some();
        r = r.child(
            Button::new(copy::ADD_LINE)
                .variant(ButtonVariant::Contrast)
                .disabled(!ready)
                .on_press(actions::add_line)
                .build(k)
                .help(copy::ADD_LINE_HELP)
                .key("cast/add-line"),
        );
    } else {
        let label = if c.method() == CastMethod::YarrowOdds {
            copy::TOSS_YARROW
        } else {
            copy::TOSS
        };
        r = r
            .child(
                Button::new(label)
                    .variant(ButtonVariant::Contrast)
                    .disabled(!c.can_toss())
                    .shortcut(crate::keys::toss())
                    .on_press(actions::toss)
                    .build(k)
                    .key("cast/toss"),
            )
            .child(
                Button::new(copy::TOSS_ALL)
                    .variant(ButtonVariant::Ghost)
                    .disabled(!c.can_toss())
                    .shortcut(crate::keys::toss_all())
                    .on_press(actions::toss_all)
                    .build(k)
                    .key("cast/toss-all"),
            );
    }
    r
}

fn count(th: &Theme, c: &CastScreen) -> El {
    let s = if c.partial.is_complete() {
        copy::ALL_SIX.to_string()
    } else if c.partial.is_empty() && c.method() != CastMethod::Manual {
        copy::SIX_TOSSES.to_string()
    } else {
        copy::line_n_of_6(c.partial.len() + 1)
    };
    text(s)
        .key("cast/count")
        .font(th.t.meta)
        .color(th.c.ink_muted)
}
