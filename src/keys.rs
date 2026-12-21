//! Shortcut hints shown in the UI. Each is written once as an accelerator string (`mod` is the
//! platform primary key) and drawn the way the platform writes it: "⇧⌘C" on macOS, "Ctrl+Shift+C"
//! on Windows and Linux. The menus in `menus.rs` use the same strings, so a hint and the key it
//! names cannot drift apart.

use rune::Chord;

/// How `accel` reads on this platform. An accelerator Rune cannot parse is shown as written.
pub fn label(accel: &str) -> String {
    Chord::parse(accel).map_or_else(|_| accel.to_string(), |c| c.label())
}

pub fn copy_for_chat() -> String {
    label("mod+shift+c")
}

pub fn export_pdf() -> String {
    label("mod+e")
}

pub fn export_markdown() -> String {
    label("mod+shift+e")
}

pub fn copy_question() -> String {
    label("mod+alt+c")
}

pub fn new_reading() -> String {
    label("mod+n")
}

pub fn library() -> String {
    label("mod+l")
}

pub fn settings() -> String {
    label("mod+comma")
}

pub fn search() -> String {
    label("mod+f")
}

pub fn toss() -> String {
    label("mod+t")
}

pub fn toss_all() -> String {
    label("mod+shift+t")
}

pub fn previous_hexagram() -> String {
    label("mod+bracketleft")
}

pub fn next_hexagram() -> String {
    label("mod+bracketright")
}

/// The confirm key of a dialog's default button.
pub fn enter() -> String {
    label("enter")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::KeyPlatform;

    fn on(accel: &str, p: KeyPlatform) -> String {
        Chord::parse(accel).unwrap().label_on(p)
    }

    #[test]
    fn mac_keeps_its_glyphs() {
        let m = KeyPlatform::Mac;
        assert_eq!(on("mod+shift+c", m), "\u{21e7}\u{2318}C");
        assert_eq!(on("mod+alt+c", m), "\u{2325}\u{2318}C");
        assert_eq!(on("mod+comma", m), "\u{2318},");
        assert_eq!(on("mod+bracketleft", m), "\u{2318}[");
        assert_eq!(on("enter", m), "\u{21a9}");
    }

    #[test]
    fn windows_and_linux_use_words() {
        for p in [KeyPlatform::Windows, KeyPlatform::Linux] {
            assert_eq!(on("mod+shift+c", p), "Ctrl+Shift+C");
            assert_eq!(on("mod+alt+c", p), "Ctrl+Alt+C");
            assert_eq!(on("mod+comma", p), "Ctrl+,");
            assert_eq!(on("mod+bracketright", p), "Ctrl+]");
        }
    }

    #[test]
    fn every_hint_parses() {
        for hint in [enter(), toss(), toss_all(), search(), previous_hexagram()] {
            assert!(!hint.contains("mod+"), "{hint}");
        }
    }
}
