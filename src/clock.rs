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

    /// The offset at the current instant.
    pub fn offset_now(&self) -> i32 {
        self.utc_offset(self.now_ms())
    }
}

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
        let off = Clock::system().offset_now();
        assert!((-14 * 3600..=14 * 3600).contains(&off));
    }
}
