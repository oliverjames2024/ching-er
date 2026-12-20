use super::*;

/// Scripted source: returns the queued bytes, then errors.
struct Script(Vec<u8>);

impl RandomSource for Script {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
        for b in buf {
            *b = self.0.pop().ok_or_else(|| RandomError("empty".into()))?;
        }
        Ok(())
    }
}

struct FailingRandom;

impl RandomSource for FailingRandom {
    fn fill(&mut self, _: &mut [u8]) -> Result<(), RandomError> {
        Err(RandomError("boom".into()))
    }
}

fn counts(f: impl Fn(&mut Script) -> Toss) -> [u32; 4] {
    let mut c = [0u32; 4];
    for byte in 0..=255u8 {
        let t = f(&mut Script(vec![byte]));
        c[(t.value.value() - 6) as usize] += 1;
    }
    c
}

fn chi_square(c: [u32; 4], p: [f64; 4]) -> f64 {
    let n: u32 = c.iter().sum();
    (0..4)
        .map(|i| {
            let e = n as f64 * p[i];
            (c[i] as f64 - e).powi(2) / e
        })
        .sum()
}

const P_COINS: [f64; 4] = [0.125, 0.375, 0.375, 0.125];
const P_YARROW: [f64; 4] = [1.0 / 16.0, 5.0 / 16.0, 7.0 / 16.0, 3.0 / 16.0];

#[test]
fn exhaustive_three_coin_mapping() {
    assert_eq!(counts(|s| toss_three_coins(s).unwrap()), [32, 96, 96, 32]);
}

#[test]
fn exhaustive_yarrow_mapping() {
    assert_eq!(counts(|s| toss_yarrow(s).unwrap()), [16, 80, 112, 48]);
}

#[test]
fn coin_faces_follow_bits() {
    let t = toss_three_coins(&mut Script(vec![0b101])).unwrap();
    assert_eq!(t.coins, Some([Coin::Plain, Coin::Inscribed, Coin::Plain]));
    assert_eq!(t.value, LineValue::YoungYin);
    assert!(toss_yarrow(&mut Script(vec![3])).unwrap().coins.is_none());
}

fn tally(src: &mut impl RandomSource, n: u32, f: fn(&mut dyn FnMut() -> u8) -> Toss) -> [u32; 4] {
    let mut c = [0u32; 4];
    for _ in 0..n {
        let mut draw = || {
            let mut b = [0u8; 1];
            src.fill(&mut b).unwrap();
            b[0]
        };
        c[(f(&mut draw).value.value() - 6) as usize] += 1;
    }
    c
}

#[test]
fn seeded_distribution_is_fair() {
    let mut r = SeededRandom::new(0xC0FFEE);
    let c = tally(&mut r, 1_000_000, |d| three_coins_from_byte(d()));
    assert!(chi_square(c, P_COINS) < 16.27, "{c:?}");
    let mut r = SeededRandom::new(0xC0FFEE);
    let y = tally(&mut r, 1_000_000, |d| yarrow_from_byte(d()));
    assert!(chi_square(y, P_YARROW) < 16.27, "{y:?}");
}

#[test]
fn os_random_smoke() {
    let mut r = OsRandom;
    let c = tally(&mut r, 200_000, |d| three_coins_from_byte(d()));
    assert!(chi_square(c, P_COINS) < 16.27, "{c:?}");
}

#[test]
fn coins_are_independent() {
    let mut r = SeededRandom::new(42);
    let n = 100_000;
    let mut plain = [0u32; 3];
    let mut agree = [0u32; 3]; // pairs (0,1), (0,2), (1,2)
    for _ in 0..n {
        let c = toss_three_coins(&mut r).unwrap().coins.unwrap();
        let p = c.map(|x| x == Coin::Plain);
        for i in 0..3 {
            plain[i] += p[i] as u32;
        }
        agree[0] += (p[0] == p[1]) as u32;
        agree[1] += (p[0] == p[2]) as u32;
        agree[2] += (p[1] == p[2]) as u32;
    }
    for i in 0..3 {
        let f = plain[i] as f64 / n as f64;
        assert!((0.49..=0.51).contains(&f), "coin {i}: {f}");
        let a = agree[i] as f64 / n as f64;
        assert!((0.49..=0.51).contains(&a), "pair {i}: {a}");
    }
}

#[test]
fn failure_path() {
    assert!(toss_three_coins(&mut FailingRandom).is_err());
    assert!(toss_yarrow(&mut FailingRandom).is_err());
    assert!(new_id(&mut FailingRandom).is_err());
}

#[test]
fn draws_exactly_what_is_needed() {
    struct Counting(usize);
    impl RandomSource for Counting {
        fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
            self.0 += buf.len();
            buf.fill(0xA5);
            Ok(())
        }
    }
    let mut c = Counting(0);
    toss_three_coins(&mut c).unwrap();
    assert_eq!(c.0, 1);
    toss_yarrow(&mut c).unwrap();
    assert_eq!(c.0, 2);
    let id = new_id(&mut c).unwrap();
    assert_eq!(c.0, 18);
    assert_eq!(id.0, "a5".repeat(16));
}

#[test]
fn ids_are_32_lowercase_hex_and_seeded_is_deterministic() {
    let id = new_id(&mut OsRandom).unwrap();
    assert_eq!(id.0.len(), 32);
    assert!(id.0.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    let a = new_id(&mut SeededRandom::new(7)).unwrap();
    let b = new_id(&mut SeededRandom::new(7)).unwrap();
    assert_eq!(a, b);
}
