use super::*;
use crate::state::AnimationSpeed;
use crate::theme::Motion;
use iching::LineValue;

fn timings() -> Timings {
    Motion::new(AnimationSpeed::Normal).timings(false)
}

fn coins(a: Coin, b: Coin, c: Coin) -> Toss {
    Toss::from_coins([a, b, c])
}

fn young_yang() -> Toss {
    coins(Coin::Plain, Coin::Inscribed, Coin::Inscribed)
}

fn effects(fx: Effects<Effect>) -> Vec<Effect> {
    fx.into_iter().collect()
}

/// Drives the machine through every wake until it is `Ready` again or asks for something.
fn run_until_quiet(
    seq: &mut Seq,
    s: &mut CastScreen,
    tm: &Timings,
    mut now: f64,
) -> (f64, Vec<Effect>) {
    let mut all = Vec::new();
    while let Some((attempt, at)) = s.phase.next_wake() {
        now = at;
        let fx = effects(step(seq, s, Event::Due { attempt, now }, tm));
        let stop = fx
            .iter()
            .any(|e| matches!(e, Effect::NextToss | Effect::Complete));
        all.extend(fx);
        if stop {
            break;
        }
    }
    (now, all)
}

#[test]
fn one_toss_runs_flip_land_settle_ready() {
    let (mut seq, mut s, tm) = (
        Seq::new(),
        CastScreen::new(CastMethod::ThreeCoins),
        timings(),
    );
    let t = young_yang();
    let fx = effects(step(
        &mut seq,
        &mut s,
        Event::Toss { now: 1.0, toss: t },
        &tm,
    ));
    assert!(matches!(s.phase, Phase::Flipping { .. }));
    assert!(s.air && s.partial.is_empty());
    assert_eq!(fx.len(), 1);
    assert!(matches!(fx[0], Effect::WakeAt(w) if (w - 1.22).abs() < 1e-9));
    assert_eq!(s.faces, [Coin::Plain, Coin::Inscribed, Coin::Inscribed]);

    // The coins come down first.
    let (a, w) = s.phase.next_wake().unwrap();
    step(&mut seq, &mut s, Event::Due { attempt: a, now: w }, &tm);
    assert!(!s.air && s.partial.is_empty());
    assert!(matches!(s.phase, Phase::Flipping { fall_at: None, .. }));

    // Landing: the line goes down, the chip result is announced.
    let (a, w) = s.phase.next_wake().unwrap();
    let fx = effects(step(
        &mut seq,
        &mut s,
        Event::Due { attempt: a, now: w },
        &tm,
    ));
    assert_eq!(s.partial.len(), 1);
    assert_eq!(s.last, Some(t));
    assert!(s.pulse);
    assert!(matches!(s.phase, Phase::Settling { .. }));
    assert!(fx.contains(&Effect::Announce("3 + 2 + 2 = 7 \u{b7} Young yang".into())));

    let (_, fx) = run_until_quiet(&mut seq, &mut s, &tm, w);
    assert!(fx.iter().all(|e| matches!(e, Effect::WakeAt(_))));
    assert_eq!(s.phase, Phase::Ready);
    assert!(!s.pulse);
}

#[test]
fn spin_pairs_stay_in_range_and_land_on_the_drawn_face() {
    let (mut seq, tm) = (Seq::new(), timings());
    for v in [young_yang(), coins(Coin::Plain, Coin::Plain, Coin::Plain)] {
        let mut s = CastScreen::new(CastMethod::ThreeCoins);
        let before = s.angles;
        step(&mut seq, &mut s, Event::Toss { now: 0.0, toss: v }, &tm);
        #[allow(clippy::needless_range_loop)]
        for i in 0..3 {
            let turns = (s.angles[i] - before[i]) / std::f32::consts::TAU;
            assert!((0.99..2.51).contains(&turns), "{turns}");
            let face = v.coins.unwrap()[i];
            let f = (s.angles[i] / std::f32::consts::TAU).rem_euclid(1.0);
            let on_plain = f < 1e-3 || f > 1.0 - 1e-3;
            assert_eq!(on_plain, face == Coin::Plain);
        }
    }
}

#[test]
fn toss_while_busy_is_ignored() {
    let (mut seq, mut s, tm) = (
        Seq::new(),
        CastScreen::new(CastMethod::ThreeCoins),
        timings(),
    );
    step(
        &mut seq,
        &mut s,
        Event::Toss {
            now: 0.0,
            toss: young_yang(),
        },
        &tm,
    );
    let before = s.phase;
    let fx = step(
        &mut seq,
        &mut s,
        Event::Toss {
            now: 0.1,
            toss: young_yang(),
        },
        &tm,
    );
    assert!(fx.is_empty());
    assert_eq!(s.phase, before);
}

#[test]
fn stale_due_changes_nothing() {
    let (mut seq, mut s, tm) = (
        Seq::new(),
        CastScreen::new(CastMethod::ThreeCoins),
        timings(),
    );
    step(
        &mut seq,
        &mut s,
        Event::Toss {
            now: 0.0,
            toss: young_yang(),
        },
        &tm,
    );
    let before = s.phase;
    let stale = Attempt(999);
    let fx = step(
        &mut seq,
        &mut s,
        Event::Due {
            attempt: stale,
            now: 50.0,
        },
        &tm,
    );
    assert!(fx.is_empty());
    assert_eq!(s.phase, before);
    assert!(s.partial.is_empty());
}

#[test]
fn toss_all_runs_to_six_then_completes_once() {
    let (mut seq, mut s, tm) = (
        Seq::new(),
        CastScreen::new(CastMethod::ThreeCoins),
        timings(),
    );
    let mut now = 0.0;
    let fx = effects(step(&mut seq, &mut s, Event::TossAll, &tm));
    assert_eq!(fx, vec![Effect::NextToss]);
    assert!(s.auto);
    let mut completes = 0;
    for _ in 0..6 {
        step(
            &mut seq,
            &mut s,
            Event::Toss {
                now,
                toss: young_yang(),
            },
            &tm,
        );
        let (n, fx) = run_until_quiet(&mut seq, &mut s, &tm, now);
        now = n;
        completes += fx.iter().filter(|e| **e == Effect::Complete).count();
        if s.partial.len() < 6 {
            assert!(s.auto);
            assert_eq!(s.phase, Phase::Ready);
        }
    }
    assert_eq!(s.partial.len(), 6);
    assert_eq!(completes, 1);
    assert!(!s.auto);
    // Nothing is left to wake, and a late timer cannot complete twice.
    assert!(s.phase.next_wake().is_none());
    let last = seq.current();
    let fx = step(
        &mut seq,
        &mut s,
        Event::Due {
            attempt: last,
            now: now + 9.0,
        },
        &tm,
    );
    assert!(fx.is_empty());
}

#[test]
fn the_sixth_line_holds_for_half_a_second() {
    let (mut seq, mut s, tm) = (
        Seq::new(),
        CastScreen::new(CastMethod::ThreeCoins),
        timings(),
    );
    for _ in 0..5 {
        s.place(young_yang());
    }
    step(
        &mut seq,
        &mut s,
        Event::Toss {
            now: 0.0,
            toss: young_yang(),
        },
        &tm,
    );
    let (a, _) = s.phase.next_wake().unwrap();
    step(
        &mut seq,
        &mut s,
        Event::Due {
            attempt: a,
            now: 1.09,
        },
        &tm,
    );
    let Phase::Holding { due, .. } = s.phase else {
        panic!("expected Holding, got {:?}", s.phase)
    };
    assert!((due - 1.59).abs() < 1e-9);
    assert!(
        effects(step(
            &mut seq,
            &mut s,
            Event::Due {
                attempt: a,
                now: 1.3
            },
            &tm
        ))
        .len()
            <= 1
    );
    let a = match s.phase {
        Phase::Holding { attempt, .. } => attempt,
        _ => panic!(),
    };
    let fx = effects(step(
        &mut seq,
        &mut s,
        Event::Due {
            attempt: a,
            now: 1.6,
        },
        &tm,
    ));
    assert_eq!(fx, vec![Effect::Complete]);
}

#[test]
fn start_over_resets_from_every_phase() {
    let tm = timings();
    for stop in 0..4 {
        let (mut seq, mut s) = (Seq::new(), CastScreen::new(CastMethod::YarrowOdds));
        s.place(Toss::from_value(LineValue::OldYang));
        s.auto = true;
        step(
            &mut seq,
            &mut s,
            Event::Toss {
                now: 0.0,
                toss: young_yang(),
            },
            &tm,
        );
        for _ in 0..stop {
            if let Some((attempt, now)) = s.phase.next_wake() {
                step(&mut seq, &mut s, Event::Due { attempt, now }, &tm);
            }
        }
        step(&mut seq, &mut s, Event::StartOver, &tm);
        assert_eq!(s.phase, Phase::Ready);
        assert!(s.partial.is_empty() && s.last.is_none() && !s.auto && !s.air && !s.pulse);
        assert_eq!(s.method(), CastMethod::YarrowOdds);
        assert_eq!(s.faces, [Coin::Plain; 3]);
        // The old timer is stale.
        let fx = step(
            &mut seq,
            &mut s,
            Event::Due {
                attempt: Attempt(1),
                now: 99.0,
            },
            &tm,
        );
        assert!(fx.is_empty());
    }
}

#[test]
fn manual_add_skips_the_flight() {
    let (mut seq, mut s, tm) = (Seq::new(), CastScreen::new(CastMethod::Manual), timings());
    assert!(s.can_add() && !s.can_toss());
    s.cycle_manual(0);
    s.cycle_manual(1);
    assert!(s.manual_toss().is_none());
    s.cycle_manual(2);
    s.cycle_manual(2);
    assert_eq!(
        s.manual,
        [
            Some(Coin::Inscribed),
            Some(Coin::Inscribed),
            Some(Coin::Plain)
        ]
    );
    let t = s.manual_toss().unwrap();
    assert_eq!(t.value, LineValue::YoungYang);
    step(&mut seq, &mut s, Event::Add { now: 0.0, toss: t }, &tm);
    assert!(matches!(s.phase, Phase::Settling { .. }));
    assert_eq!(s.partial.len(), 1);
    run_until_quiet(&mut seq, &mut s, &tm, 0.0);
    assert_eq!(s.phase, Phase::Ready);
    assert_eq!(s.manual, [None; 3], "coins are cleared for the next line");
}

#[test]
fn reduced_motion_flights_are_short_and_do_not_jump() {
    let (mut seq, mut s) = (Seq::new(), CastScreen::new(CastMethod::ThreeCoins));
    let tm = Motion::new(AnimationSpeed::Normal).timings(true);
    let fx = effects(step(
        &mut seq,
        &mut s,
        Event::Toss {
            now: 0.0,
            toss: young_yang(),
        },
        &tm,
    ));
    assert!(!s.air);
    assert_eq!(fx, vec![Effect::WakeAt(0.25)]);
}
