//! The bundled serif (DESIGN §3). macOS and Windows have a good system serif and use it; the
//! family list in `typography.rs` ends with Source Serif 4 (SIL OFL 1.1, Adobe), which is
//! embedded so Linux, where none of those fonts is guaranteed, still reads as a book.
//! The sans UI face is Rune's built-in Inter on every OS, so nothing is bundled for it.

use rune::text::add_static_font;

/// Regular, italic (the question and the guidance) and semibold.
const FACES: [&[u8]; 3] = [
    include_bytes!("../../assets/fonts/SourceSerif4-Regular.otf"),
    include_bytes!("../../assets/fonts/SourceSerif4-It.otf"),
    include_bytes!("../../assets/fonts/SourceSerif4-Semibold.otf"),
];

/// Registers the embedded faces in the process-wide font collection. Call once before the app
/// runs, so the windowed app and `--snap` alike see them.
pub fn register() {
    for face in FACES {
        add_static_font(face);
    }
}
