//! Root UI state (ARCHITECTURE §3).

use crate::clock::Clock;
use crate::screens::cast::machine::CastScreen;
use crate::store::{Persist, Store, settings_io};
use iching::{CastMethod, RandomError, RandomSource, Reading, ReadingId, Translation};
use rune::machine::Seq;
use rune::{AppHandle, TextEdit};
use rune_kit::{MenuState, SelectState};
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
    pub translation: Translation,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            appearance: Appearance::System,
            method: CastMethod::ThreeCoins,
            animation: AnimationSpeed::Normal,
            emphasis: true,
            text_size: TextSize::Medium,
            translation: Translation::Wilhelm,
        }
    }
}

/// The main content (SPEC §2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Cast,
    Reading(ReadingId),
    Library,
    /// A hexagram's page, 1..=64 (`Ui::back` says where its back button goes).
    Hexagram(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dialog {
    ConfirmStartOver,
    ConfirmDelete(ReadingId),
    Settings,
    About,
}

/// The library's two views (SPEC §5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LibraryMode {
    #[default]
    KingWen,
    Matrix,
}

/// The two search fields: the sidebar's (history) and the library's (hexagrams).
#[derive(Default)]
pub struct SearchState {
    pub sidebar: TextEdit,
    pub library: TextEdit,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum HistoryStatus {
    /// The startup load is running (disk stores only; it takes a few milliseconds).
    Loading,
    #[default]
    Ready,
}

#[derive(Default)]
pub struct History {
    /// Newest last; views reverse.
    pub readings: Vec<Reading>,
    pub status: HistoryStatus,
}

impl History {
    pub fn find(&self, id: &ReadingId) -> Option<&Reading> {
        self.readings.iter().find(|r| &r.id == id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Warning,
    Danger,
}

/// The one toast on screen (SPEC §6). It leaves at `due` (seconds on the Rune clock).
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u32,
    pub kind: ToastKind,
    pub text: String,
    pub due: f64,
}

/// The notes field of the open reading, with its autosave timers (SPEC §4).
#[derive(Default)]
pub struct NotesEditor {
    pub edit: TextEdit,
    /// The reading whose notes `edit` holds.
    pub for_id: Option<ReadingId>,
    /// When the pending edit is written (600 ms after the last keystroke); `None` if clean.
    pub due: Option<f64>,
    /// The faint "Saved" in the meta line stays until then.
    pub flash_until: Option<f64>,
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
    /// Where the hexagram page's back button goes.
    pub back: Option<Route>,
    pub search: SearchState,
    pub library_mode: LibraryMode,
    /// The page under the pane header has scrolled (the header's divider shows).
    pub pane_scrolled: bool,
    pub settings: Settings,
    pub dialog: Option<Dialog>,
    pub method_picker: SelectState,
    /// The casting-method select inside the settings dialog.
    pub settings_picker: SelectState,
    /// The translation select inside the settings dialog.
    pub translation_picker: SelectState,
    /// The menu state last sent to the native menu bar (`menus::sync`).
    pub menu_sent: std::cell::Cell<Option<crate::menus::MenuCtx>>,
    pub store: Store,
    pub persist: Persist,
    /// For background tasks to report back (`None` in tests that don't build the app).
    pub handle: Option<AppHandle<Ui>>,
    pub clock: Clock,
    pub toast: Option<Toast>,
    pub toast_seq: u32,
    /// The last text given to the clipboard (tests observe it; the clipboard itself is a request).
    pub last_copied: Option<String>,
    /// The last screen-reader announcement (tests observe it).
    pub last_announced: Option<String>,
    pub notes: NotesEditor,
    pub reading_menu: MenuState,
    pub export_menu: MenuState,
    /// The "All six lines" accordions of the open reading: primary, relating.
    pub expanded: [bool; 2],
    /// The open "Commentary" disclosures, by `components::commentary::slot` key.
    pub commentary_open: std::collections::HashSet<String>,
    /// Scenes and tests only; `None` in the app.
    pub random_override: Option<Box<dyn RandomSource>>,
    pub seq: Seq,
    /// Written by the view each commit (`cx.is_reduced_motion()`), read by actions.
    pub reduced_motion: Rc<Cell<bool>>,
}

impl Default for Ui {
    fn default() -> Self {
        Ui::with_store(Store::Memory, None)
    }
}

impl Ui {
    /// The state for a store: its saved settings, and a history still loading for a disk store.
    pub fn with_store(store: Store, handle: Option<AppHandle<Ui>>) -> Ui {
        let settings = settings_io::load(&store);
        let status = match store {
            Store::Disk(_) => HistoryStatus::Loading,
            Store::Memory => HistoryStatus::Ready,
        };
        Ui {
            lib: iching::Library::bundled(),
            route: Route::Cast,
            cast: CastScreen::new(settings.method),
            history: History {
                readings: Vec::new(),
                status,
            },
            selected: None,
            back: None,
            search: SearchState::default(),
            library_mode: LibraryMode::default(),
            pane_scrolled: false,
            settings,
            dialog: None,
            method_picker: SelectState::default(),
            settings_picker: SelectState::default(),
            translation_picker: SelectState::default(),
            menu_sent: std::cell::Cell::new(None),
            store,
            persist: Persist::default(),
            handle,
            clock: Clock::system(),
            toast: None,
            toast_seq: 0,
            last_copied: None,
            last_announced: None,
            notes: NotesEditor::default(),
            reading_menu: MenuState::default(),
            export_menu: MenuState::default(),
            expanded: [false; 2],
            commentary_open: Default::default(),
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
