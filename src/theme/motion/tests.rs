use super::*;

#[test]
fn landing_is_one_flight_plus_the_longest_delay_at_every_speed() {
    for speed in [
        AnimationSpeed::Relaxed,
        AnimationSpeed::Normal,
        AnimationSpeed::Brisk,
    ] {
        let tm = Motion::new(speed).timings(false);
        for t in [tm.normal, tm.fast] {
            let last = t.delays.iter().cloned().fold(0.0, f32::max);
            assert!((t.landing - (t.flight + last) as f64).abs() < 1e-5);
            assert!(t.flight > 0.2 && t.jump);
        }
    }
    let n = Motion::new(AnimationSpeed::Normal).timings(false);
    assert!((n.normal.landing - 0.60).abs() < 1e-5, "about 0.6 s");
    assert!((n.fast.landing - 0.40).abs() < 1e-5);
}

#[test]
fn reduced_motion_has_no_flight() {
    let t = Motion::new(AnimationSpeed::Normal).timings(true);
    assert!(!t.normal.jump && t.normal.flight == 0.0);
}

#[test]
fn consecutive_hops_differ_so_each_toss_restarts_the_track() {
    let m = Motion::new(AnimationSpeed::Normal);
    let a = m.hop(28.0, 1.0, 0.5, 0.04, 1);
    let b = m.hop(28.0, 1.0, 0.5, 0.04, 2);
    assert_ne!(a, b);
    assert_eq!(a, m.hop(28.0, 1.0, 0.5, 0.04, 3));
}
