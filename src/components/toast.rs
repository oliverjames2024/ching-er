//! The toast region (SPEC §6): the kit `Toast` in a `ToastRegion` at the bottom centre.

use crate::state::{ToastKind, Ui};
use crate::theme::Theme;
use rune::{El, icon};
use rune_kit::{Toast, ToastRegion, glyphs};

/// The one toast on screen, ready to push onto the overlay layer.
pub fn region(ui: &Ui, th: &Theme) -> Option<El> {
    let t = ui.toast.as_ref()?;
    let k = &th.kit;
    let (glyph, tint) = match t.kind {
        ToastKind::Info => (&glyphs::CIRCLE_CHECK, k.c.icon_base),
        ToastKind::Warning => (&glyphs::WARNING, k.c.warning.icon),
        ToastKind::Danger => (&glyphs::WARNING, k.c.danger.icon),
    };
    let mut toast = Toast::new(format!("toast/{}", t.id), t.text.clone())
        .lead(icon(glyph, 16.0).color(tint))
        .wrap_title(true)
        .width(400.0);
    if t.kind == ToastKind::Danger {
        toast = toast.role("alert");
    }
    let region = ToastRegion::new()
        .pin(Some(0.0), None, Some(0.0), Some(24.0))
        .toast(toast.build(k))
        .build(k)
        .items_center();
    Some(region)
}
