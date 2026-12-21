//! Which paper the PDF export uses: US Letter in the regions that use it, A4 elsewhere.
//! Runs on a task thread (macOS asks the `defaults` tool, which is a process).

use ching_pdf::Paper;

/// The user's locale as a tag such as `en-US`, if the platform will say.
fn locale() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
        }
        let mut buf = [0u16; 85];
        // SAFETY: the buffer is 85 u16s, the documented LOCALE_NAME_MAX_LENGTH.
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 1 {
            return Some(String::from_utf16_lossy(&buf[..n as usize - 1]));
        }
    }
    ["LC_PAPER", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
}

pub fn detect() -> Paper {
    locale().map_or(Paper::A4, |l| Paper::for_locale(&l))
}
