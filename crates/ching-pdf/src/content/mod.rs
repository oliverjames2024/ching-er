//! The document's content as a flow of chunks (the "layout model"): what comes in which order,
//! and which pieces must stay together. Pagination and drawing come after.

mod cover;
mod passages;
mod sections;

use crate::flow::Flow;
use crate::fonts::Fonts;
use crate::geom::Geom;
use crate::items::Chunk;
use iching::{Library, Reading, Translation};

/// Everything the builders share.
pub struct Ctx<'a> {
    pub fonts: &'a Fonts,
    pub geom: Geom,
    pub reading: &'a Reading,
    pub lib: &'a Library,
    pub tr: Translation,
    pub offset: i32,
    pub flow: Flow,
}

/// The whole document as chunks, in reading order.
pub fn build(
    fonts: &Fonts,
    geom: Geom,
    reading: &Reading,
    lib: &Library,
    tr: Translation,
    offset: i32,
) -> Vec<Chunk> {
    let mut cx = Ctx {
        fonts,
        geom,
        reading,
        lib,
        tr,
        offset,
        flow: Flow::default(),
    };
    cover::build(&mut cx);
    sections::build(&mut cx);
    cx.flow.chunks
}
