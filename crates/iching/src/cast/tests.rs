use super::*;

fn t(v: LineValue) -> Toss {
    Toss::from_value(v)
}

#[test]
fn accepts_exactly_six() {
    let mut p = PartialCast::new(CastMethod::YarrowOdds);
    for i in 0..6 {
        assert!(!p.is_complete());
        assert_eq!(p.add(t(LineValue::YoungYang)), Ok(()), "toss {i}");
    }
    assert!(p.is_complete());
    assert_eq!(p.add(t(LineValue::YoungYin)), Err(CastError::Full));
    assert_eq!(p.len(), 6);
    let r = p.finish(ReadingId("x".into()), 5, "q").unwrap();
    assert_eq!(r.question, "q");
    assert_eq!(r.method, CastMethod::YarrowOdds);
}

#[test]
fn incomplete_cast_does_not_finish() {
    let mut p = PartialCast::new(CastMethod::ThreeCoins);
    p.add(t(LineValue::OldYin)).unwrap();
    assert!(p.finish(ReadingId("x".into()), 0, "").is_none());
}

#[test]
fn method_fixed_after_first_toss() {
    let mut p = PartialCast::new(CastMethod::ThreeCoins);
    assert_eq!(p.set_method(CastMethod::Manual), Ok(()));
    p.add(t(LineValue::OldYang)).unwrap();
    assert_eq!(
        p.set_method(CastMethod::YarrowOdds),
        Err(CastError::MethodLocked)
    );
    assert_eq!(p.set_method(CastMethod::Manual), Ok(()));
    assert_eq!(p.method(), CastMethod::Manual);
}

#[test]
fn toss_from_coins_sums() {
    use Coin::*;
    let cases = [
        ([Inscribed; 3], LineValue::OldYin),
        ([Plain, Inscribed, Inscribed], LineValue::YoungYang),
        ([Plain, Plain, Inscribed], LineValue::YoungYin),
        ([Plain; 3], LineValue::OldYang),
    ];
    for (coins, want) in cases {
        assert_eq!(Toss::from_coins(coins).value, want);
    }
}
