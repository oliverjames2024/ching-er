//! Small icons the kit does not ship, in the kit's own format (16 pt view box, 1 pt strokes).

use rune::Icon;

/// Four rounded tiles: the library.
pub static LIBRARY: Icon = Icon {
    name: "ching-library",
    view: 16.0,
    body: r#"<rect x="2.5" y="2.5" width="4.5" height="4.5" rx="1.2" stroke="currentColor"/><rect x="9" y="2.5" width="4.5" height="4.5" rx="1.2" stroke="currentColor"/><rect x="2.5" y="9" width="4.5" height="4.5" rx="1.2" stroke="currentColor"/><rect x="9" y="9" width="4.5" height="4.5" rx="1.2" stroke="currentColor"/>"#,
};

/// A cog: settings.
pub static GEAR: Icon = Icon {
    name: "ching-gear",
    view: 16.0,
    body: r#"<path d="M6.52 3.22 L6.75 1.52 L9.25 1.52 L9.48 3.22 L10.33 3.58 L11.70 2.54 L13.46 4.30 L12.42 5.67 L12.78 6.52 L14.48 6.75 L14.48 9.25 L12.78 9.48 L12.42 10.33 L13.46 11.70 L11.70 13.46 L10.33 12.42 L9.48 12.78 L9.25 14.48 L6.75 14.48 L6.52 12.78 L5.67 12.42 L4.30 13.46 L2.54 11.70 L3.58 10.33 L3.22 9.48 L1.52 9.25 L1.52 6.75 L3.22 6.52 L3.58 5.67 L2.54 4.30 L4.30 2.54 L5.67 3.58 Z" stroke="currentColor" stroke-linejoin="round"/><circle cx="8" cy="8" r="2" stroke="currentColor"/>"#,
};
