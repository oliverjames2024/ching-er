//! Pages to PDF, with krilla. Text is drawn as real, shaped, subsetted text.

use crate::fonts::Fonts;
use crate::geom::Geom;
use crate::items::{Item, Page};
use crate::palette::Rgb;
use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect, Size};
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, LineCap, LineJoin, Stroke};
use krilla::surface::Surface;
use krilla::text::TextDirection;

fn paint(c: Rgb) -> krilla::paint::Paint {
    rgb::Color::new(c.0, c.1, c.2).into()
}

fn fill(c: Rgb) -> Fill {
    Fill {
        paint: paint(c),
        opacity: NormalizedF32::ONE,
        rule: Default::default(),
    }
}

fn stroke(c: Rgb, width: f32) -> Stroke {
    Stroke {
        paint: paint(c),
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }
}

/// A rounded rectangle as a path (cubic corners).
fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<krilla::geom::Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = 0.5522847 * r;
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

fn circle(cx: f32, cy: f32, r: f32) -> Option<krilla::geom::Path> {
    let k = 0.5522847 * r;
    let mut p = PathBuilder::new();
    p.move_to(cx + r, cy);
    p.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
    p.cubic_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy);
    p.cubic_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r);
    p.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
    p.close();
    p.finish()
}

fn draw_item(s: &mut Surface, fonts: &Fonts, item: &Item) {
    match item {
        Item::Text {
            x,
            y,
            face,
            size,
            color,
            text,
        } => {
            s.set_fill(Some(fill(*color)));
            s.set_stroke(None);
            s.draw_text(
                Point::from_xy(*x, *y),
                fonts.krilla(*face),
                *size,
                text,
                false,
                TextDirection::LeftToRight,
            );
        }
        Item::Round {
            x,
            y,
            w,
            h,
            r,
            color,
        } => {
            if let Some(path) = rounded(*x, *y, *w, *h, *r) {
                s.set_fill(Some(fill(*color)));
                s.set_stroke(None);
                s.draw_path(&path);
            }
        }
        Item::Ring {
            cx,
            cy,
            r,
            width,
            color,
        } => {
            if let Some(path) = circle(*cx, *cy, *r) {
                s.set_fill(None);
                s.set_stroke(Some(stroke(*color, *width)));
                s.draw_path(&path);
            }
        }
        Item::Stroke { pts, width, color } => {
            let mut p = PathBuilder::new();
            for (i, (x, y)) in pts.iter().enumerate() {
                if i == 0 {
                    p.move_to(*x, *y);
                } else {
                    p.line_to(*x, *y);
                }
            }
            if let Some(path) = p.finish() {
                s.set_fill(None);
                s.set_stroke(Some(stroke(*color, *width)));
                s.draw_path(&path);
            }
        }
    }
}

/// The finished PDF file.
pub fn render(pages: &[Page], g: &Geom, fonts: &Fonts, title: &str) -> Result<Vec<u8>, String> {
    let mut doc = Document::new();
    doc.set_metadata(
        Metadata::new()
            .title(title.to_string())
            .creator("Ching-er".to_string())
            .language("en".to_string()),
    );
    let size = Size::from_wh(g.width, g.height).ok_or("bad page size")?;
    for page in pages {
        let mut p = doc.start_page_with(PageSettings::new(size));
        let mut s = p.surface();
        // Paper first, so every viewer shows the same white.
        if let Some(r) = Rect::from_xywh(0.0, 0.0, g.width, g.height) {
            let mut pb = PathBuilder::new();
            pb.push_rect(r);
            if let Some(path) = pb.finish() {
                s.set_fill(Some(fill(crate::palette::PAPER)));
                s.set_stroke(None);
                s.draw_path(&path);
            }
        }
        for item in &page.items {
            draw_item(&mut s, fonts, item);
        }
        s.finish();
        p.finish();
    }
    doc.finish().map_err(|e| format!("{e:?}"))
}
