//! Text styles (DESIGN §3).

use crate::state::TextSize;
use rune::tok::TextStyle;

/// Every text style. `body` depends on the reading text size setting.
#[derive(Clone, Copy, Debug)]
pub struct Typography {
    pub display: TextStyle,
    pub question: TextStyle,
    pub title: TextStyle,
    pub headline: TextStyle,
    pub body: TextStyle,
    /// The 15 pt text used by the guidance callout (fixed, independent of the text size).
    pub callout: TextStyle,
    pub ui: TextStyle,
    pub ui_strong: TextStyle,
    pub meta: TextStyle,
    /// Pane header title (DESIGN §7).
    pub pane_title: TextStyle,
    pub section: TextStyle,
}

impl Typography {
    pub fn new(size: TextSize) -> Typography {
        let body = match size {
            TextSize::Small => TextStyle::new(15.0, 400.0).lh(24.0),
            TextSize::Medium => TextStyle::new(16.0, 400.0).lh(26.0),
            TextSize::Large => TextStyle::new(18.0, 400.0).lh(29.0),
        };
        Typography {
            display: TextStyle::new(30.0, 600.0).lh(38.0).tracking(-0.5),
            question: TextStyle::new(26.0, 600.0).lh(34.0).tracking(-0.4),
            title: TextStyle::new(20.0, 600.0).lh(28.0).tracking(-0.2),
            headline: TextStyle::new(15.0, 600.0).lh(20.0),
            body,
            callout: TextStyle::new(15.0, 400.0).lh(24.0),
            ui: TextStyle::new(13.0, 440.0).lh(18.0),
            ui_strong: TextStyle::new(13.0, 560.0).lh(18.0),
            meta: TextStyle::new(11.5, 450.0).lh(14.0),
            pane_title: TextStyle::new(17.0, 600.0).lh(22.0).tracking(-0.2),
            section: TextStyle::new(13.0, 560.0).lh(18.0),
        }
    }
}
