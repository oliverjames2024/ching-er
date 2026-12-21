//! The PDF export of a reading: a typeset booklet page set in Inter, with the hexagrams drawn
//! as vector figures. Pure Rust, no system fonts, no network.
//!
//! The pipeline is `content` (what goes where, as chunks) then `paginate` (which page) then
//! `draw` (the PDF). The first two are plain data, so they are unit-tested without a PDF.

mod content;
mod draw;
mod figure;
mod flow;
mod fonts;
mod footer;
mod geom;
mod items;
mod paginate;
pub mod palette;
pub mod samples;
mod text;

use iching::labels::{self, Civil};
use iching::{Library, Reading, Translation};

pub use geom::Paper;
pub use items::{Item, Page};

/// What the PDF of a reading looks like, before it is written: the pages and their items.
pub struct Layout {
    pub geom: geom::Geom,
    pub pages: Vec<Page>,
}

/// Lays a reading out. `utc_offset_secs` is the local offset used for the cast time.
pub fn layout(
    reading: &Reading,
    lib: &Library,
    tr: Translation,
    utc_offset_secs: i32,
    paper: Paper,
) -> Layout {
    layout_with(
        &fonts::Fonts::load(),
        reading,
        lib,
        tr,
        utc_offset_secs,
        paper,
    )
}

fn layout_with(
    fonts: &fonts::Fonts,
    reading: &Reading,
    lib: &Library,
    tr: Translation,
    utc_offset_secs: i32,
    paper: Paper,
) -> Layout {
    let geom = geom::Geom::new(paper);
    let chunks = content::build(fonts, geom, reading, lib, tr, utc_offset_secs);
    let mut pages = paginate::paginate(&chunks, &geom);
    let date = Civil::from_ms(reading.created_at_ms, utc_offset_secs).medium_date();
    footer::add(&mut pages, &geom, fonts, &date);
    Layout { geom, pages }
}

/// The document title: the question, or "Untitled reading".
fn title(reading: &Reading) -> String {
    let q = reading.question.trim();
    match q.lines().next() {
        Some(first) if !first.trim().is_empty() => first.trim().to_string(),
        _ => labels::UNTITLED.to_string(),
    }
}

/// The finished PDF of a reading.
pub fn reading_pdf(
    reading: &Reading,
    lib: &Library,
    tr: Translation,
    utc_offset_secs: i32,
    paper: Paper,
) -> Result<Vec<u8>, String> {
    let fonts = fonts::Fonts::load();
    let l = layout_with(&fonts, reading, lib, tr, utc_offset_secs, paper);
    let title = fonts.printable(fonts::Face::Regular, &title(reading));
    draw::render(&l.pages, &l.geom, &fonts, &title)
}

#[cfg(test)]
mod tests;
