//! Root UI state (ARCHITECTURE §3). Later milestones add the library, search, notes and toasts.

use crate::screens::cast::machine::CastScreen;
use iching::{CastMethod, RandomError, RandomSource, Reading, ReadingId};
use rune::machine::Seq;
use rune_kit::SelectState;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimationSpeed {
    Relaxed,
    #[default]
    Normal,
    Brisk,
}

impl AnimationSpeed {
    /// Spring durations are divided by this.
    pub fn factor(self) -> f32 {
        match self {
            AnimationSpeed::Relaxed => 0.75,
            AnimationSpeed::Normal => 1.0,
            AnimationSpeed::Brisk => 1.5,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// User settings (SPEC §7).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub appearance: Appearance,
    pub method: CastMethod,
    pub animation: AnimationSpeed,
    pub emphasis: bool,
    pub text_size: TextSize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            appearance: Appearance::System,
            method: CastMethod::ThreeCoins,
            animation: AnimationSpeed::Normal,
            emphasis: true,
            text_size: TextSize::Medium,
        }
    }
}

/// The main content (SPEC §2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Cast,
    Reading(ReadingId),
    /// Temporary components gallery, removed at M7.
    Components,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dialog {
    ConfirmStartOver,
}

/// Where history lives. M3 keeps it in memory; M4 adds the disk variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Store {
    #[default]
    Memory,
}

#[derive(Default)]
pub struct History {
    /// Newest last; views reverse.
    pub readings: Vec<Reading>,
}

/// The one place the random source is chosen (RANDOMNESS §2): the OS, unless a scene or test
/// installed an override.
pub enum Source<'a> {
    Os(iching::OsRandom),
    Override(&'a mut dyn RandomSource),
}

impl RandomSource for Source<'_> {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError> {
        match self {
            Source::Os(os) => os.fill(buf),
            Source::Override(o) => o.fill(buf),
        }
    }
}

pub struct Ui {
    pub lib: &'static iching::Library,
    pub route: Route,
    pub cast: CastScreen,
    pub history: History,
    pub selected: Option<ReadingId>,
    pub settings: Settings,
    pub dialog: Option<Dialog>,
    pub method_picker: SelectState,
    pub store: Store,
    /// Scenes and tests only; `None` in the app.
    pub random_override: Option<Box<dyn RandomSource>>,
    pub seq: Seq,
    /// Written by the view each commit (`cx.is_reduced_motion()`), read by actions.
    pub reduced_motion: Rc<Cell<bool>>,
}

impl Default for Ui {
    fn default() -> Self {
        let settings = Settings::default();
        Ui {
            lib: iching::Library::bundled(),
            route: Route::Cast,
            cast: CastScreen::new(settings.method),
            history: History::default(),
            selected: None,
            settings,
            dialog: None,
            method_picker: SelectState::default(),
            store: Store::Memory,
            random_override: None,
            seq: Seq::new(),
            reduced_motion: Rc::new(Cell::new(false)),
        }
    }
}

impl Ui {
    pub fn random(&mut self) -> Source<'_> {
        match self.random_override.as_deref_mut() {
            Some(o) => Source::Override(o),
            None => Source::Os(iching::OsRandom),
        }
    }
}
