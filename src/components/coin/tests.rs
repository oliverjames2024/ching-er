use super::*;
use crate::copy;
use iching::{CastMethod, LineValue, Toss};

#[test]
fn faces_map_three_to_solid_and_two_to_ring() {
    assert_eq!(Coin::Plain.value(), 3);
    assert_eq!(Coin::Inscribed.value(), 2);
    assert_eq!(Face::of(Coin::Plain), Face::Solid);
    assert_eq!(Face::of(Coin::Inscribed), Face::Ring);
}

fn toss(coins: [Coin; 3]) -> Toss {
    Toss::from_coins(coins)
}

#[test]
fn caption_names_every_line_value() {
    use Coin::{Inscribed as I, Plain as P};
    let cases = [
        (
            [I, I, I],
            "2 + 2 + 2 = 6 \u{b7} ",
            "old yin",
            LineValue::OldYin,
        ),
        (
            [P, I, I],
            "3 + 2 + 2 = 7 \u{b7} ",
            "young yang",
            LineValue::YoungYang,
        ),
        (
            [P, P, I],
            "3 + 3 + 2 = 8 \u{b7} ",
            "young yin",
            LineValue::YoungYin,
        ),
        (
            [P, P, P],
            "3 + 3 + 3 = 9 \u{b7} ",
            "old yang",
            LineValue::OldYang,
        ),
    ];
    for (coins, head, label, value) in cases {
        let t = toss(coins);
        assert_eq!(t.value, value);
        let (h, l) = copy::caption(&t, CastMethod::ThreeCoins);
        assert_eq!((h.as_str(), l.as_str()), (head, label));
    }
}

#[test]
fn next_angle_lands_on_the_face() {
    for pairs in 0..3 {
        let a = next_angle(PI, Coin::Plain, pairs);
        assert!((a / TAU).rem_euclid(1.0) < 1e-4 || (a / TAU).rem_euclid(1.0) > 0.9999);
        assert!(next_angle(0.0, Coin::Inscribed, pairs) >= PI + TAU * pairs as f32 - 1e-3);
    }
}
