//! The ring the chrome draws inside a control while the keyboard is on it.
//!
//! One accent band alone disappears wherever the control's fill is that same
//! hue, as a selected tab washed in the accent is: the ring and the fill meet
//! with no edge between them. The ring here is two bands, the accent and,
//! outside it, whichever of the theme's text colors stands furthest from the
//! accent. Whatever the fill, the edge between the two bands is left, so a
//! listener looking at the window can still see where the keyboard is.

use gpui::*;
use spaceport_settings::{Theme, contrast::ratio};

/// How wide the accent band draws, counted in from the control's edge.
pub const ACCENT: f32 = 2.;

/// How wide the band outside the accent draws, so the accent has an edge.
const EDGE: f32 = 1.;

/// The theme's text color that stands furthest from `accent` by contrast, not
/// by lightness: a pale accent on a pale theme is nearest its background in
/// lightness and still furthest from it in contrast.
fn edge_color(theme: &Theme) -> u32 {
    let accent = theme.primary();
    let against = |color: u32| ratio(color, accent);
    if against(theme.foreground) >= against(theme.background) {
        theme.foreground
    } else {
        theme.background
    }
}

/// The ring's bands, outermost first: the color each draws and how wide it is.
fn bands(theme: &Theme) -> [(u32, f32); 2] {
    [
        (edge_color(theme), ACCENT + EDGE),
        (theme.primary(), ACCENT),
    ]
}

/// The shadows that draw the ring inside a control's fill.
///
/// The wider band comes first: shadows paint in the order they are listed, so
/// the accent band drawn over it leaves the wider band's outer edge showing.
pub fn ring(theme: &Theme) -> Vec<BoxShadow> {
    bands(theme)
        .into_iter()
        .map(|(color, width)| BoxShadow {
            color: rgb(color).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(width),
            inset: true,
        })
        .collect()
}

#[cfg(test)]
mod tests;
