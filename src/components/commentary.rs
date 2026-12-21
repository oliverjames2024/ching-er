//! Wilhelm's commentary as a quiet disclosure under a passage (DESIGN §5.4a): a small muted
//! "Commentary" toggle with a chevron, collapsed by default, opening to the prose in the
//! secondary text colour. Built on the kit `Collapsible`, so it is a keyboard- and
//! VoiceOver-reachable control that animates on the kit's disclosure spring (Reduce Motion is
//! honoured by the framework). Nothing is built for Legge.

use crate::copy;
use crate::state::Ui;
use crate::theme::{Theme, metrics};
use rune::{El, col, text};
use rune_kit::{Collapsible, ControlSize, glyphs};

/// The key of one passage's disclosure: `scope` is the screen (`reading` or `hexagram`), `part`
/// names the passage (`judgment`, `line/3`, `use-of`, and a `rel/` prefix for the relating
/// hexagram).
pub fn slot(scope: &str, number: u8, part: &str) -> String {
    format!("{scope}/{number}/commentary/{part}")
}

/// Verse set in lines: one text element per `\n`-separated line, wrapping if a line is long.
pub fn verse(style: rune::TextStyle, color: rune::Color, s: &str) -> El {
    let mut c = col().w_full();
    for line in s.split('\n') {
        c = c.child(text(line).font(style).color(color).wrap().w_full());
    }
    c
}

/// Paragraphs (`\n\n`) with a paragraph gap.
pub fn prose(th: &Theme, s: &str) -> El {
    let mut c = col().w_full().gap(metrics::SPACE[4]);
    for p in s.split("\n\n") {
        c = c.child(
            text(p)
                .font(th.t.body_serif)
                .color(th.c.ink_muted)
                .wrap()
                .w_full(),
        );
    }
    c
}

/// The disclosure for `body`, or `None` when the selected translation has no commentary.
/// `about` names the passage for screen readers ("Commentary on the Judgment").
pub fn disclosure(ui: &Ui, th: &Theme, key: String, about: &str, body: &str) -> Option<El> {
    if !ui.settings.translation.has_commentary() || body.trim().is_empty() {
        return None;
    }
    let open = ui.commentary_open.contains(&key);
    let (ink, style) = (th.c.ink_muted, th.t.meta);
    let toggle_key = key.clone();
    let (head, content) = Collapsible::new(copy::COMMENTARY, open)
        .key(key)
        .control_size(ControlSize::Mini)
        .arrow_always()
        .arrow_start()
        .arrow_glyph(&glyphs::CHEVRON_RIGHT)
        .arrow_color(th.c.ink_faint)
        .title_with(move |_, _| text(copy::COMMENTARY).font(style).color(ink))
        .a11y_label(copy::commentary_on(about))
        .child(col().w_full().pt(metrics::SPACE[2]).child(prose(th, body)))
        .on_toggle(move |s: &mut Ui| {
            if !s.commentary_open.remove(&toggle_key) {
                s.commentary_open.insert(toggle_key.clone());
            }
        })
        .build_parts(&th.kit);
    Some(col().w_full().child(head).children(content))
}
