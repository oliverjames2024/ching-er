//! The English translations the app ships (DOMAIN §7.3).

/// Which English text the app shows and exports. Wilhelm is the default; his commentary exists
/// only for him.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Translation {
    /// Richard Wilhelm's 1924 edition in the CC0 English translation from Simple I Ching.
    #[default]
    Wilhelm,
    /// James Legge, The Yî King (1882).
    Legge,
}

impl Translation {
    pub const ALL: [Translation; 2] = [Translation::Wilhelm, Translation::Legge];

    /// Whether Wilhelm's commentary belongs to this translation.
    pub fn has_commentary(self) -> bool {
        self == Translation::Wilhelm
    }

    /// The credit at the end of "Copy for chat".
    pub fn chat_credit(self) -> &'static str {
        match self {
            Translation::Wilhelm => {
                "(Text: Richard Wilhelm's 1924 German edition, in the CC0 English translation from Simple I Ching.)"
            }
            Translation::Legge => "(Text: James Legge's translation of the I Ching, 1882.)",
        }
    }

    /// The credit as plain prose (the end of the PDF).
    pub fn plain_credit(self) -> &'static str {
        match self {
            Translation::Wilhelm => {
                "Text: Richard Wilhelm\u{2019}s 1924 German edition, in the CC0 English translation from Simple I Ching."
            }
            Translation::Legge => "Text: James Legge, The Yî King (1882).",
        }
    }

    /// The credit at the end of the Markdown file.
    pub fn file_credit(self) -> &'static str {
        match self {
            Translation::Wilhelm => {
                "*Text: Richard Wilhelm's 1924 German edition, in the CC0 English translation from Simple I Ching.*"
            }
            Translation::Legge => "*Text: James Legge, The Yî King (1882).*",
        }
    }
}
