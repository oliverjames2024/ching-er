//! Design tokens and the per-frame `Theme` (DESIGN §2 to §6).

pub mod metrics;
pub mod motion;
pub mod palette;
pub mod surface;
pub mod typography;

use crate::state::Settings;
use rune::Color;
use rune_kit::{Kit, PaletteSeed};
use std::rc::Rc;

pub use motion::Motion;
pub use palette::Tokens;
pub use surface::{card, panel};
pub use typography::Typography;

/// Everything a view needs to style itself. Cheap to build: tokens are `Copy` and the kit is
/// cached per light/dark.
#[derive(Clone)]
pub struct Theme {
    pub dark: bool,
    pub c: Tokens,
    pub t: Typography,
    pub motion: Motion,
    pub kit: Rc<Kit>,
    /// `cx.is_reduced_motion()`, copied in by the caller (default false).
    pub reduced_motion: bool,
}

thread_local! {
    static KITS: [std::cell::OnceCell<Rc<Kit>>; 2] = const { [std::cell::OnceCell::new(), std::cell::OnceCell::new()] };
}

fn cached_kit(dark: bool) -> Rc<Kit> {
    KITS.with(|k| {
        k[dark as usize]
            .get_or_init(|| {
                let t = Tokens::get(dark);
                Rc::new(Kit::from_palette(PaletteSeed {
                    bg: t.page,
                    fg: t.ink,
                    accent: t.ink,
                }))
            })
            .clone()
    })
}

impl Theme {
    pub fn new(dark: bool, settings: &Settings) -> Theme {
        Theme {
            dark,
            c: *Tokens::get(dark),
            t: Typography::new(settings.text_size),
            motion: Motion::new(settings.animation),
            kit: cached_kit(dark),
            reduced_motion: false,
        }
    }

    pub fn with_reduced_motion(mut self, on: bool) -> Theme {
        self.reduced_motion = on;
        self
    }

    /// The accent at a given opacity (for "changed" lines in the relating figure).
    pub fn accent_at(&self, alpha: f32) -> Color {
        self.c.accent.alpha(alpha)
    }
}
