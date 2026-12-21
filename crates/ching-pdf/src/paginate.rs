//! Placing chunks on pages. A chunk is never split. A run of chunks linked by `keep_next`
//! (a heading and the first lines under it, the last two lines of a paragraph) moves to the next
//! page as a whole when it would not fit.

use crate::geom::Geom;
use crate::items::{Chunk, Page};

/// The height of `chunks` placed one after another, counting the space above the first only
/// when `lead` is set.
fn extent(chunks: &[Chunk], lead: bool) -> f32 {
    chunks
        .iter()
        .enumerate()
        .map(|(i, c)| c.height + if i == 0 && !lead { 0.0 } else { c.before })
        .sum()
}

pub fn paginate(chunks: &[Chunk], g: &Geom) -> Vec<Page> {
    let full = g.bottom - g.top;
    let mut pages = vec![Page::default()];
    let mut y = g.top;
    let mut at_top = true;
    let mut i = 0;
    while i < chunks.len() {
        let mut j = i;
        while chunks[j].keep_next && j + 1 < chunks.len() {
            j += 1;
        }
        let run = &chunks[i..=j];
        if !at_top && y + extent(run, true) > g.bottom && extent(run, false) <= full {
            pages.push(Page::default());
            y = g.top;
            at_top = true;
        }
        for c in run {
            if at_top && c.skip_at_top {
                continue;
            }
            let mut before = if at_top { 0.0 } else { c.before };
            if !at_top && y + before + c.height > g.bottom {
                pages.push(Page::default());
                y = g.top;
                before = 0.0;
            }
            y += before;
            let page = pages.last_mut().expect("a page exists");
            page.items
                .extend(c.items.iter().map(|it| it.shifted(0.0, y)));
            y += c.height;
            at_top = false;
        }
        i = j + 1;
    }
    pages
}
