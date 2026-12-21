//! The coin stage: coins (or the yarrow bundle), the result chip, the buttons and the line count.

use super::machine::{CastScreen, Phase};
use crate::actions;
use crate::components::coin::{CoinProps, HEIGHTS, JUMP, coin, coin_unset};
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
        .gap(SP[4])
        .child(body)
        .child(chip_slot(th, c))
        .child(buttons(th, c))
        .child(count(th, c))
}

/// A thrown toss is on screen: from the press until the line is down and the next toss may start.
fn playing(th: &Theme, c: &CastScreen) -> bool {
    c.method() != CastMethod::Manual
        && c.phase != Phase::Ready
        && th.motion.timings(th.reduced_motion).pick(c.fast).jump
}

fn coins(ui: &Ui, th: &Theme) -> El {
    let c = &ui.cast;
    let manual = c.method() == CastMethod::Manual;
    let t = *th.motion.timings(th.reduced_motion).pick(c.fast);
    let untouched = c.partial.is_empty() && c.last.is_none() && !c.in_flight();
    let playing = playing(th, c);
    // The headroom the hop needs, plus a little clearance below the caption above.
    let mut r = row().gap(SP[7]).pt(JUMP + SP[2]);
    for (i, height) in HEIGHTS.iter().enumerate() {
        let key = format!("cast/coin/{i}");
        let slot = if manual && c.manual[i].is_none() {
            coin_unset(th, &key, i as u8 + 1)
        } else {
            let spin = if manual {
                th.motion.flip()
            } else {
                th.motion.spin(t.flight, t.delays[i])
            };
            let mut p = CoinProps::new(key.clone(), i as u8 + 1, c.angles[i], c.faces[i], spin);
            p.opacity = if untouched && !manual { 0.3 } else { 1.0 };
            if playing {
                p.hop = Some(
                    th.motion
                        .hop(JUMP * height, 1.0, t.flight, t.delays[i], c.serial),
                );
            }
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

/// Yarrow odds: one stalk bundle that rises a little and swells on each draw.
fn bundle(th: &Theme, c: &CastScreen) -> El {
    const F: f32 = 0.8;
    let ink = th.c.ink_muted;
    let mut fan = el().size(112.0 * F, 72.0 * F);
    let n = 13;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32 - 0.5;
        let h = (68.0 - 10.0 * (t * 2.0).abs()) * F;
        fan = fan.child(
            el().size(3.0 * F, h)
                .radius(1.5)
                .fill(ink)
                .absolute((54.5 + t * 64.0) * F, (2.0 + (68.0 - h / F) * 0.5) * F)
                .rotate(t * 0.3),
        );
    }
    let band = el()
        .size(26.0 * F, 6.0)
        .radius(3.0)
        .fill(th.c.ink_faint)
        .absolute(43.0 * F, 33.0 * F)
        .opacity(0.9);
    let t = *th.motion.timings(th.reduced_motion).pick(c.fast);
    let mut card = col()
        .key("cast/bundle/card")
        .w(metrics::COIN * 2.0)
        .h(metrics::COIN)
        .items_center()
        .justify_center()
        .gap(SP[3])
        .role("image")
        .label(copy::YARROW_LABEL)
        .child(fan.child(band).a11y_hidden());
    if playing(th, c) {
        card = card.sequence(th.motion.hop(JUMP * 0.5, 1.04, t.flight, 0.0, c.serial));
    }
    el().key("cast/bundle").pt(JUMP + SP[2]).child(card)
}

fn chip_slot(th: &Theme, c: &CastScreen) -> El {
    let toss = if c.method() == CastMethod::Manual && c.manual.iter().any(|m| m.is_some()) {
        match c.manual_toss() {
            Some(t) => {
                Some(copy::caption(&t, c.method())).map(|(h, l)| (h, l, t.value.is_changing()))
            }
            None => Some((copy::manual_sum(&c.manual), String::new(), false)),
        }
    } else if c.in_flight() {
        None
    } else {
        c.last.map(|t| {
            let (h, l) = copy::caption(&t, c.method());
            (h, l, t.value.is_changing())
        })
    };
    let slot = row().h(32.0).items_center().justify_center();
    match toss {
        Some((head, label, changing)) => slot.child(chip(th, &head, &label, changing)),
        None => slot,
    }
}

/// The caption: quiet, small text that fades in. Only a changing line's label takes the accent.
fn chip(th: &Theme, head: &str, label: &str, changing: bool) -> El {
    let t = |s: &str, color| text(s.to_string()).font(th.t.meta).color(color);
    let label_ink = if changing {
        th.c.accent
    } else {
        th.c.ink_muted
    };
    row()
        .key("cast/chip")
        .items_center()
        .transition(Transition::opacity())
        .transition_motion(th.motion.smooth, th.motion.quick)
        .child(t(head, th.c.ink_muted))
        .child(t(label, label_ink))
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
