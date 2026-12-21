//! The wall clock and the local time zone, behind a value so scenes and tests can freeze them
//! (TESTING §3). The app uses `Clock::system()`.

/// `fixed` is (unix milliseconds, UTC offset in seconds).
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    fixed: Option<(i64, i32)>,
}

impl Clock {
    pub fn system() -> Clock {
        Clock { fixed: None }
    }

    pub fn fixed(now_ms: i64, utc_offset_secs: i32) -> Clock {
        Clock {
            fixed: Some((now_ms, utc_offset_secs)),
        }
    }

    pub fn now_ms(&self) -> i64 {
        match self.fixed {
            Some((ms, _)) => ms,
            None => std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as i64),
        }
    }

    /// Seconds east of UTC at the instant `ms`.
    pub fn utc_offset(&self, ms: i64) -> i32 {
        match self.fixed {
            Some((_, off)) => off,
            None => local_offset(ms),
        }
    }
}

#[cfg(unix)]
fn local_offset(ms: i64) -> i32 {
    let t = (ms.div_euclid(1000)) as libc::time_t;
    // SAFETY: `localtime_r` writes only into the zeroed `tm` we pass and reads `t`.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            0
        } else {
            tm.tm_gmtoff as i32
        }
    }
}

/// Windows has no `tm_gmtoff`: the offset is the local calendar fields read as if they were UTC,
/// minus the instant itself.
#[cfg(windows)]
fn local_offset(ms: i64) -> i32 {
    #[repr(C)]
    #[derive(Default)]
    struct Tm {
        sec: i32,
        min: i32,
        hour: i32,
        mday: i32,
        mon: i32,
        year: i32,
        wday: i32,
        yday: i32,
        isdst: i32,
    }
    unsafe extern "C" {
        fn _localtime64_s(tm: *mut Tm, t: *const i64) -> i32;
    }
    let t = ms.div_euclid(1000);
    let mut tm = Tm::default();
    // SAFETY: `_localtime64_s` writes only into the `tm` we pass and reads `t`.
    if unsafe { _localtime64_s(&mut tm, &t) } != 0 {
        return 0;
    }
    let local = days_from_civil(tm.year as i64 + 1900, tm.mon as i64 + 1, tm.mday as i64) * 86_400
        + tm.hour as i64 * 3600
        + tm.min as i64 * 60
        + tm.sec as i64;
    (local - t) as i32
}

/// Days since 1970-01-01 of a proleptic Gregorian date (Howard Hinnant's algorithm).
#[cfg(windows)]
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_clock_is_frozen() {
        let c = Clock::fixed(1_804_153_260_000, 3600);
        assert_eq!(c.now_ms(), 1_804_153_260_000);
        assert_eq!(c.utc_offset(0), 3600);
    }

    #[test]
    fn system_offset_is_plausible() {
        let clock = Clock::system();
        let off = clock.utc_offset(clock.now_ms());
        assert!((-14 * 3600..=14 * 3600).contains(&off));
    }
}
