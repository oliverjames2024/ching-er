use super::*;
use crate::state::{Dialog, Route};
use iching::{CastMethod, Coin, LineValue};

fn a11y(rt: &Runtime<Ui>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn toss_once_adds_a_line() {
    let mut rt = runtime();
    // What the seeded source will deal: one byte, low three bits.
    let mut probe = SeededRandom::new(7);
    let expect = iching::toss_three_coins(&mut probe).unwrap();
    tap(&mut rt, "cast/toss");
    advance(&mut rt, 2.0);
    let c = &rt.state.cast;
    assert_eq!(c.partial.len(), 1);
    assert_eq!(c.partial.tosses()[0], expect);
    let coins = expect.coins.unwrap();
    assert_eq!(c.faces, coins);
    let json = a11y(&rt);
    let chip = crate::copy::chip_text(&expect, CastMethod::ThreeCoins);
    assert!(json.contains(&chip), "chip {chip:?} missing");
    for (i, f) in coins.iter().enumerate() {
        let label = crate::copy::coin_label(i as u8 + 1, *f);
        assert!(json.contains(&label), "{label}");
    }
}

#[test]
fn toss_all_completes() {
    let mut rt = runtime();
    rt.update(|ui, _| ui.cast.question.replace_text("Will it rain?"));
    tap(&mut rt, "cast/toss-all");
    advance(&mut rt, 10.0);
    let Route::Reading(id) = rt.state.route.clone() else {
        panic!("route is {:?}", rt.state.route)
    };
    assert_eq!(rt.state.history.readings.len(), 1);
    let r = &rt.state.history.readings[0];
    assert_eq!(r.id, id);
    assert_eq!(r.question, "Will it rain?");
    assert_eq!(r.tosses.len(), 6);
    assert!(rt.state.cast.partial.is_empty(), "a fresh cast waits");
    assert!(rt.find("reading/title").is_some());
}

#[test]
fn toss_disabled_while_flipping() {
    let mut rt = runtime();
    tap(&mut rt, "cast/toss");
    advance(&mut rt, 0.3);
    assert!(rt.state.cast.in_flight());
    tap(&mut rt, "cast/toss");
    press(&mut rt, Key::Text(" ".into()));
    advance(&mut rt, 3.0);
    assert_eq!(rt.state.cast.partial.len(), 1);
}

#[test]
fn randomness_drawn_per_toss() {
    let mut rt = runtime();
    let bytes = Rc::new(Cell::new(0));
    let counter = Counting(bytes.clone(), SeededRandom::new(3));
    rt.update(move |ui, _| ui.random_override = Some(Box::new(counter)));
    advance(&mut rt, 1.0);
    assert_eq!(bytes.get(), 0, "nothing is drawn when the screen opens");
    for n in 1..=3 {
        tap(&mut rt, "cast/toss");
        assert_eq!(
            bytes.get(),
            n,
            "exactly one byte per toss, drawn at the press"
        );
        advance(&mut rt, 2.0);
        assert_eq!(bytes.get(), n);
    }
    tap(&mut rt, "cast/toss-all");
    advance(&mut rt, 10.0);
    assert_eq!(bytes.get(), 6 + 16, "six single bytes, then a 16 byte id");
    assert!(matches!(rt.state.route, Route::Reading(_)));
}

#[test]
fn random_failure_disables_toss() {
    let mut rt = runtime();
    rt.update(|ui, _| ui.random_override = Some(Box::new(Failing)));
    assert!(rt.find("cast/random-error").is_none());
    tap(&mut rt, "cast/toss");
    advance(&mut rt, 0.5);
    assert!(rt.state.cast.random_error.is_some());
    assert!(rt.find("cast/random-error").is_some(), "callout is shown");
    assert!(rt.state.cast.partial.is_empty());
    assert!(!rt.state.cast.can_toss());
    tap(&mut rt, "cast/toss");
    tap(&mut rt, "cast/toss-all");
    advance(&mut rt, 2.0);
    assert!(rt.state.cast.partial.is_empty());
    // Manual entry still works.
    rt.update(|ui, _| crate::actions::set_method(ui, CastMethod::Manual));
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Text("8".into()));
    advance(&mut rt, 1.0);
    assert_eq!(rt.state.cast.partial.len(), 1);
}

#[test]
fn manual_entry() {
    let mut rt = runtime();
    rt.update(|ui, _| crate::actions::set_method(ui, CastMethod::Manual));
    rt.frame(1.0 / 60.0);
    assert!(rt.state.cast.manual_toss().is_none());
    // Coin 1 once (inscribed), coin 2 twice (plain), coin 3 twice (plain): 2 + 3 + 3 = 8.
    tap(&mut rt, "cast/slot/0");
    for k in [1, 1, 2, 2] {
        tap(&mut rt, &format!("cast/slot/{k}"));
        advance(&mut rt, 0.1);
    }
    assert_eq!(
        rt.state.cast.manual,
        [Some(Coin::Inscribed), Some(Coin::Plain), Some(Coin::Plain)]
    );
    tap(&mut rt, "cast/add-line");
    advance(&mut rt, 0.1);
    advance(&mut rt, 1.0);
    let t = rt.state.cast.partial.tosses()[0];
    assert_eq!(t.value, LineValue::YoungYin);
    assert_eq!(t.coins, Some([Coin::Inscribed, Coin::Plain, Coin::Plain]));
    // The key 9 adds old yang directly.
    press(&mut rt, Key::Text("9".into()));
    advance(&mut rt, 1.0);
    assert_eq!(rt.state.cast.partial.len(), 2);
    assert_eq!(rt.state.cast.partial.tosses()[1].value, LineValue::OldYang);
    assert!(rt.state.cast.partial.tosses()[1].coins.is_none());
    // Other keys do nothing.
    press(&mut rt, Key::Text("5".into()));
    assert_eq!(rt.state.cast.partial.len(), 2);
}

#[test]
fn start_over_confirms() {
    let mut rt = runtime();
    tap(&mut rt, "cast/toss");
    advance(&mut rt, 2.0);
    assert_eq!(rt.state.cast.partial.len(), 1);
    tap(&mut rt, "cast/start-over");
    advance(&mut rt, 0.5);
    assert_eq!(rt.state.dialog, Some(Dialog::ConfirmStartOver));
    tap(&mut rt, "cast/start-over-cancel");
    advance(&mut rt, 0.5);
    assert_eq!(rt.state.dialog, None);
    assert_eq!(rt.state.cast.partial.len(), 1, "cancel keeps the lines");
    tap(&mut rt, "cast/start-over");
    advance(&mut rt, 0.5);
    tap(&mut rt, "cast/start-over-confirm");
    advance(&mut rt, 0.5);
    assert_eq!(rt.state.dialog, None);
    assert!(rt.state.cast.partial.is_empty());
    assert!(rt.state.cast.last.is_none());
}

#[test]
fn shortcuts_toss() {
    let mut rt = runtime();
    assert!(menu(&mut rt, "toss"));
    advance(&mut rt, 2.0);
    assert_eq!(rt.state.cast.partial.len(), 1);
    assert!(menu(&mut rt, "toss-all"));
    advance(&mut rt, 10.0);
    assert!(matches!(rt.state.route, Route::Reading(_)));
}

#[test]
fn completed_cast_flies_the_figure_into_the_reading() {
    // `App::headless_runtime` lands matched flights at once, so use the plain runtime here.
    let mut rt = Runtime::new(Ui::default(), app::view, SIZE, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.update(|ui, _| {
        for _ in 0..6 {
            ui.cast
                .place(iching::Toss::from_value(LineValue::YoungYang));
        }
    });
    advance(&mut rt, 0.5);
    let before = rt.presented("cast/figure").expect("forming figure").0;
    rt.update(crate::actions::complete_cast);
    rt.frame(1.0 / 60.0);
    assert!(matches!(rt.state.route, Route::Reading(_)));
    let Route::Reading(id) = rt.state.route.clone() else {
        unreachable!()
    };
    let key = format!("fig/primary/{}", id.0);
    let start = rt.presented(&key).expect("figure mounted").0;
    advance(&mut rt, 2.0);
    let end = rt.presented(&key).unwrap().0;
    // Both figures are 168 pt wide on one centre axis now: the flight is a short rise.
    assert!(
        (start[1] - before[1]).abs() < 30.0 && (start[1] - end[1]).abs() > 20.0,
        "the figure should fly from {before:?} through {start:?} to {end:?}"
    );
}

/// A source that deals bytes for the tosses, then fails for the reading id.
struct FailsAfter(usize, SeededRandom);

impl RandomSource for FailsAfter {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
        if self.0 == 0 {
            return Err(RandomError("id draw failed".into()));
        }
        self.0 -= 1;
        self.1.fill(buf)
    }
}

#[test]
fn completion_failure_offers_retry() {
    let mut rt = runtime();
    rt.update(|ui, _| ui.random_override = Some(Box::new(FailsAfter(6, SeededRandom::new(5)))));
    tap(&mut rt, "cast/toss-all");
    advance(&mut rt, 10.0);
    assert!(rt.state.cast.partial.is_complete(), "six lines stay");
    assert!(rt.state.cast.random_error.is_some());
    assert!(rt.state.history.readings.is_empty());
    assert!(
        rt.find("cast/random-error").is_some(),
        "danger callout shown"
    );
    // Randomness comes back; "Try again" finishes the reading.
    rt.update(|ui, _| ui.random_override = Some(Box::new(SeededRandom::new(9))));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "cast/random-retry");
    advance(&mut rt, 1.0);
    assert!(rt.state.cast.random_error.is_none());
    assert_eq!(rt.state.history.readings.len(), 1);
    assert!(matches!(rt.state.route, Route::Reading(_)));
}

#[test]
fn question_field_is_multi_line() {
    let mut rt = runtime();
    tap(&mut rt, "cast/question");
    press(&mut rt, Key::Text("a".into()));
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text("b".into()));
    assert_eq!(rt.state.cast.question.text, "a\nb", "Return adds a line");
    assert!(
        rt.state.cast.partial.is_empty(),
        "plain Return does not toss"
    );
    // Space types while the field has focus; it does not toss either.
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.cast.partial.is_empty());
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods {
            cmd: true,
            ..Mods::NONE
        },
    });
    advance(&mut rt, 2.0);
    assert_eq!(
        rt.state.cast.partial.len(),
        1,
        "the primary key with Return tosses"
    );
    assert_eq!(rt.state.cast.question.text, "a\nb ", "and adds no newline");
}

/// The y of a coin's body, per frame, from the press until `frames` have passed.
fn coin_trace(rt: &mut Runtime<Ui>, frames: usize) -> [Vec<f32>; 3] {
    let mut out: [Vec<f32>; 3] = Default::default();
    for _ in 0..frames {
        for (i, trace) in out.iter_mut().enumerate() {
            let r = rt.presented(&format!("cast/coin/{i}/body")).expect("coin");
            trace.push(r.0[1]);
        }
        rt.frame(1.0 / 60.0);
    }
    out
}

/// The toss is one continuous arc per coin: no frame-to-frame jump, up once and down once, never
/// below the table, and exactly at rest when it ends.
#[test]
fn toss_arc_is_continuous_and_lands_at_rest() {
    for fast in [false, true] {
        let mut rt = runtime();
        let rest = rt.presented("cast/coin/0/body").unwrap().0[1];
        tap(&mut rt, if fast { "cast/toss-all" } else { "cast/toss" });
        // "Toss all" starts the next toss 0.56 s in; look at the first only.
        let traces = coin_trace(&mut rt, if fast { 32 } else { 40 });
        for (i, y) in traces.iter().enumerate() {
            let lift: Vec<f32> = y.iter().map(|v| rest - v).collect();
            let peak = lift.iter().cloned().fold(0.0, f32::max);
            assert!(
                (10.0..=crate::components::coin::JUMP + 0.5).contains(&peak),
                "coin {i} peak {peak}"
            );
            let top = lift.iter().position(|v| *v == peak).unwrap();
            for w in lift.windows(2) {
                assert!(
                    (w[1] - w[0]).abs() < 5.4,
                    "coin {i} jumps {w:?} (fast {fast})"
                );
            }
            let first_air = lift.iter().position(|v| *v > 0.01).unwrap();
            let landed = lift.iter().rposition(|v| *v > 0.01).unwrap() + 1;
            assert!(
                lift[first_air..=top]
                    .windows(2)
                    .all(|w| w[1] >= w[0] - 1e-3)
            );
            assert!(lift[top..landed].windows(2).all(|w| w[1] <= w[0] + 1e-3));
            assert!(
                lift.iter().all(|v| *v >= -1e-3),
                "coin {i} dips below the table"
            );
            assert!(lift[landed..].iter().all(|v| v.abs() < 1e-3), "rests at 0");
        }
        // The three start at different moments.
        let starts: Vec<usize> = traces
            .iter()
            .map(|y| y.iter().position(|v| (v - y[0]).abs() > 0.01).unwrap())
            .collect();
        assert!(
            starts[0] != starts[1] || starts[1] != starts[2],
            "{starts:?}"
        );
        advance(&mut rt, 4.0);
    }
}

/// The last coin touches down at the moment the machine lands the line (cause, then effect).
#[test]
fn the_line_lands_with_the_last_coin() {
    let mut rt = runtime();
    tap(&mut rt, "cast/toss");
    let traces = coin_trace(&mut rt, 40);
    let rest = traces[0][0];
    let landed = traces
        .iter()
        .map(|y| y.iter().rposition(|v| (rest - v).abs() > 0.01).unwrap() + 1)
        .max()
        .unwrap();
    // 0.60 s at 60 fps, give or take two frames.
    assert!(
        (34..=38).contains(&landed),
        "last coin lands on frame {landed}"
    );
    assert_eq!(rt.state.cast.partial.len(), 1);
}

/// The new column: the figure leads, the coins sit below it, everything on one centre axis.
#[test]
fn coins_sit_below_the_figure_on_one_axis() {
    let rt = runtime();
    let fig = rt.presented("cast/figure").unwrap().0;
    let centre = |r: [f32; 4]| r[0] + r[2] / 2.0;
    let mid = rt.presented("cast/coin/1").unwrap().0;
    assert!(
        mid[1] > fig[1] + fig[3],
        "coins below the figure: {fig:?} {mid:?}"
    );
    assert!((centre(fig) - centre(mid)).abs() < 1.0);
    let (l, r) = (
        rt.presented("cast/coin/0").unwrap().0,
        rt.presented("cast/coin/2").unwrap().0,
    );
    assert!(((l[0] + r[0] + r[2]) / 2.0 - centre(mid)).abs() < 1.0);
    assert!(l[2] <= 64.0 && l[2] >= 56.0, "coin size {}", l[2]);
    let toss = rt.presented("cast/toss").unwrap().0;
    assert!(toss[1] > mid[1] + mid[3]);
    // Default size: the whole column is on screen.
    let count = rt.presented("cast/count").unwrap().0;
    assert!(count[1] + count[3] < SIZE.1 - 8.0, "{count:?}");
}

/// At the minimum window nothing is wider than the pane and the figure shrinks, not the coins.
#[test]
fn the_column_fits_the_minimum_window() {
    let mut rt = app::build().headless_runtime((880.0, 600.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let fig = rt.presented("cast/figure").unwrap().0;
    assert_eq!(fig[2], crate::theme::metrics::FIG_SM);
    for key in ["cast/coin/0", "cast/coin/2", "cast/toss", "cast/toss-all"] {
        let r = rt.presented(key).unwrap().0;
        assert!(r[0] > 248.0 && r[0] + r[2] < 880.0, "{key} {r:?}");
    }
}
