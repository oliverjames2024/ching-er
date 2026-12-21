//! The footer of every page: "Ching-er · March 4, 2027" on the left, "2 / 4" on the right.

use crate::flow::{Style, text_item};
use crate::fonts::{Face, Fonts};
use crate::geom::Geom;
use crate::items::Page;
use crate::palette::INK_FAINT;

const FOOTER: Style = Style::new(Face::Regular, 7.5, 10.0, INK_FAINT);

pub fn add(pages: &mut [Page], g: &Geom, fonts: &Fonts, date: &str) {
    let n = pages.len();
    for (i, page) in pages.iter_mut().enumerate() {
        let left = format!("Ching-er \u{b7} {date}");
        let right = format!("{} / {n}", i + 1);
        let w = fonts.width(FOOTER.face, FOOTER.size, &right);
        let top = g.footer_y - FOOTER.baseline();
        page.items.push(text_item(&FOOTER, g.left, top, &left));
        page.items
            .push(text_item(&FOOTER, g.left + g.content_w - w, top, &right));
    }
}
