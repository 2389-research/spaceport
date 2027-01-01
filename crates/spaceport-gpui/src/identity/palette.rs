// ABOUTME: The 20 session dyes, Callsign's wash and the two colour modes that re-derive it.
// ABOUTME: Pure colour arithmetic (PRD §15 VS-04..VS-06): the theme's own colours arrive as arguments.

//! One session's material, built once and painted flat (PRD §15 VS-04–VS-06,
//! §26): the dye `R` on the mark, 84% white or 74% black mixed into that dye for
//! Callsign's ground, and the two inks VS-05 mixes from the same dye — 52% white
//! for soft ink and 65% of dye `(R+7) % 20` for the second ink.
//!
//! The field decides which ink goes where, so the plate keeps the polarity of
//! the interface it sits in. A pale field takes the second ink on its edge, a
//! dark outline as VS-05 asks for it, and the same ink around the mark; a deep
//! field takes the pale ink on its edge, the lit control, and leaves the mark
//! bare. The mask's opaque stock steps the ground halfway toward that field's
//! extreme — white on a pale field, black on a deep one — which is VS-06's
//! "adjust the backing" once blur is unavailable: the step never eats into the
//! dye's contrast, which the tests measure.
//!
//! Mono and Tinted read each dyed stop's tonal value
//! `v = (.28R + .55G + .17B) / 255` (VS-05) and lay the colourway back on top
//! of it: Mono draws that value as a neutral, and Tinted runs black through one
//! hue at the chrome pivot to white. The tonal value is the design's own, so
//! two sessions never differ by hue alone (VS-06) and a silhouette or a hole
//! stays where the colorway put it.
//!
//! Nothing here reads a theme, a window or a clock: the caller passes the colour
//! mode, the tint and the accent `Tint::Theme` means, and gets sRGB colours
//! back.

use spaceport_settings::contrast::{Contrast, ink_on_chrome, luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The 20 session dyes in sRGB, at the index `R` (PRD §15 VS-04). The order is
/// `R`: not sorted, and never.
pub(crate) const DYES: [u32; 20] = [
    0xED4816, 0x4544EE, 0x008353, 0x009AC1, 0xC61676, //
    0x8D49DB, 0xBD8300, 0x0960A5, 0x77A719, 0xC03929, //
    0x148B83, 0xCF5AF3, 0xFB8B11, 0x48566E, 0xFA5383, //
    0x674937, 0x5B93FB, 0xAC1641, 0x00BA80, 0x55358C,
];

/// Black, which VS-05 mixes into a dye for a deep field.
const BLACK: u32 = 0x000000;

/// White, which VS-05 mixes into a dye for a pale field and for soft ink.
const WHITE: u32 = 0xffffff;

/// How far Callsign's ground starts from white on a pale field (PRD VS-05).
const PALE_GROUND: f32 = 0.84;

/// How far Callsign's ground starts from black on a deep field (PRD VS-05).
const DEEP_GROUND: f32 = 0.74;

/// How much white soft ink mixes into the dye (PRD VS-05).
const SOFT_INK: f32 = 0.52;

/// How much of the second dye the second ink mixes into the dye (PRD VS-05).
const SECOND_INK: f32 = 0.65;

/// How far the mask's stock steps from the ground toward the field's extreme.
const STOCK: f32 = 0.5;

/// The tonal value a tinted treatment pivots on for chrome (PRD VS-06).
const PIVOT: f32 = 0.48;

/// How many dyes the second ink reaches past its own (PRD VS-05).
const SECOND_AHEAD: usize = 7;

/// Which field the plate stands on: VS-05 starts Callsign's ground at 84% white
/// on a pale field and 74% black on a deep one, and puts the dark outlines on
/// the pale one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    /// A dark field: the ground starts at 74% black.
    Deep,
    /// A light field: the ground starts at 84% white.
    Pale,
}

impl Field {
    /// The field a dark theme draws.
    pub(crate) const fn of(dark: bool) -> Self {
        if dark { Self::Deep } else { Self::Pale }
    }
}

/// The colours Callsign paints one session with (PRD §15, §26).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wash {
    /// The dark outline around the mark, which only a pale field draws.
    pub(crate) contour: u32,
    /// The plate's edge: the second ink on a pale field, the pale ink on a deep
    /// one, so the control stays lit or unlit with its field.
    pub(crate) edge: u32,
    /// The plate's fill: the dye mixed into white or black, opaque.
    pub(crate) ground: u32,
    /// The dye itself, on the 49 px mark and the 19 px silhouette.
    pub(crate) mark: u32,
    /// The opaque stock inside the mask, standing in for the frosted backing.
    pub(crate) stock: u32,
}

impl Wash {
    /// Callsign's material for dye `dye` in `mode` on `field`, with `tint` and
    /// the accent a theme tint means; `None` past the last dye.
    pub(crate) fn of(
        dye: u8,
        mode: ColorMode,
        field: Field,
        tint: Tint,
        accent: u32,
    ) -> Option<Self> {
        let a = *DYES.get(usize::from(dye))?;
        let (extreme, ground) = match field {
            Field::Deep => (BLACK, blend(a, BLACK, DEEP_GROUND)),
            Field::Pale => (WHITE, blend(a, WHITE, PALE_GROUND)),
        };
        let soft = blend(a, WHITE, SOFT_INK);
        let second = blend(
            a,
            DYES[(usize::from(dye) + SECOND_AHEAD) % DYES.len()],
            SECOND_INK,
        );
        let dyed = Self {
            contour: second,
            edge: match field {
                Field::Deep => soft,
                Field::Pale => second,
            },
            ground,
            mark: a,
            stock: blend(ground, extreme, STOCK),
        };
        Some(match mode {
            ColorMode::Full => dyed,
            ColorMode::Monochrome => dyed.mapped(neutral),
            ColorMode::Tinted => {
                let hue = match tint {
                    Tint::Custom(colour) => colour,
                    Tint::Theme => accent,
                };
                dyed.mapped(|colour| tinted(colour, hue))
            }
        })
    }

    /// This material with every colour re-derived by `derive`.
    fn mapped(self, derive: impl Fn(u32) -> u32) -> Self {
        Self {
            contour: derive(self.contour),
            edge: derive(self.edge),
            ground: derive(self.ground),
            mark: derive(self.mark),
            stock: derive(self.stock),
        }
    }
}

/// The contrast AX-02 asks of the badge's text over its plate.
pub(crate) const TEXT_CONTRAST: f32 = 4.5;

/// The contrast AX-02 asks of the badge's essential graphics, edge and focus
/// indicator over the surface they stand on.
pub(crate) const GRAPHIC_CONTRAST: f32 = 3.;

/// What one badge finally paints with: Callsign's material adjusted until it
/// reads on its own plate (AX-02). The backing moves first, toward the field's
/// own extreme, and only an ink the backing cannot satisfy moves after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Reading {
    /// The mark's outline, drawn only on a pale field and never in high contrast.
    pub(crate) contour: u32,
    /// The plate's edge.
    pub(crate) edge: u32,
    /// The plate's fill: opaque, never a frosted backing.
    pub(crate) ground: u32,
    /// The session's dye on the mark and the silhouette.
    pub(crate) mark: u32,
    /// The opaque stock inside the mark box.
    pub(crate) stock: u32,
    /// The text the project line and the prominent parts take.
    pub(crate) text: u32,
    /// The quieter text the host and code take, still at [`TEXT_CONTRAST`].
    pub(crate) muted: u32,
    /// Whether high contrast drops low-value decoration, keeping the silhouette.
    pub(crate) plain: bool,
}

impl Reading {
    /// `wash`'s material, or the theme's own plate where the workspace has no
    /// accepted slot, with the contrast floors AX-02 states applied over the
    /// colour the badge actually composites onto.
    pub(crate) fn of(wash: Option<Wash>, field: Field, theme: &Theme) -> Self {
        let extreme = match field {
            Field::Pale => WHITE,
            Field::Deep => BLACK,
        };
        let (mut contour, mut edge, mut ground, mut mark, mut stock) = match wash {
            Some(wash) => (wash.contour, wash.edge, wash.ground, wash.mark, wash.stock),
            None => (
                theme.active,
                theme.active,
                theme.surface,
                theme.active,
                theme.active,
            ),
        };
        let text_pole = match field {
            Field::Pale => BLACK,
            Field::Deep => WHITE,
        };
        for _ in 0..2 {
            ground = nudge(text_pole, ground, extreme, TEXT_CONTRAST);
            ground = nudge(mark, ground, extreme, GRAPHIC_CONTRAST);
            stock = nudge(mark, stock, extreme, GRAPHIC_CONTRAST);
            let adjusted = ink_on_chrome(mark, [ground, stock, ground], GRAPHIC_CONTRAST);
            if adjusted == mark {
                break;
            }
            mark = adjusted;
        }
        // The edge is the boundary between the plate and the surface the
        // badge floats over, so it answers 3:1 on both sides. A pale card over
        // a dark page cannot take one pole that clears both: if the edge does
        // not clear both sides, take the grey nearest it that does, so the
        // outline stays visible on the stock and on the page.
        edge = ink_on_chrome(edge, [ground, theme.background, ground], GRAPHIC_CONTRAST);
        if field == Field::Pale {
            edge = edge_on_pale(edge, ground, theme.background);
        }
        contour = ink_on_chrome(contour, [stock; 3], GRAPHIC_CONTRAST);
        Self {
            contour,
            edge,
            ground,
            mark,
            muted: ink_on_chrome(theme.muted, [ground; 3], TEXT_CONTRAST),
            plain: theme.contrast == Contrast::High,
            stock,
            text: ink_on_chrome(theme.foreground, [ground; 3], TEXT_CONTRAST),
        }
    }
}

thread_local! {
    static EDGE_CACHE: std::cell::RefCell<std::collections::HashMap<(u32, u32, u32), u32>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The edge for a pale plate when one pole clears only one side: the grey
/// nearest `edge` that clears both `ground` and `background` at the graphic
/// contrast floor, or `edge` when it already clears both or no grey can. The
/// scan is remembered per `(edge, ground, background)` because `Reading::of`
/// asks on every spinning frame.
fn edge_on_pale(edge: u32, ground: u32, background: u32) -> u32 {
    let key = (edge, ground, background);
    if let Some(found) = EDGE_CACHE.with(|cache| cache.borrow().get(&key).copied()) {
        return found;
    }
    let computed = scan_edge_on_pale(edge, ground, background);
    EDGE_CACHE.with(|cache| {
        cache.borrow_mut().insert(key, computed);
    });
    computed
}

fn scan_edge_on_pale(edge: u32, ground: u32, background: u32) -> u32 {
    let clears = |colour: u32| {
        ratio(colour, ground) >= GRAPHIC_CONTRAST && ratio(colour, background) >= GRAPHIC_CONTRAST
    };
    if clears(edge) {
        return edge;
    }
    let target = luminance(edge);
    let mut best = edge;
    let mut distance = f32::INFINITY;
    for step in 0..=1000 {
        let candidate = blend(0x000000, 0xffffff, step as f32 / 1000.);
        let gap = (luminance(candidate) - target).abs();
        if clears(candidate) && gap < distance {
            best = candidate;
            distance = gap;
        }
    }
    best
}

/// `ink` over `backing`, moving `backing` toward `extreme` only as far as
/// `target` needs (AX-02: adjust the backing before the ink). Shared with
/// International's dye block, which holds its reversed type the same way.
pub(crate) fn nudge(ink: u32, backing: u32, extreme: u32, target: f32) -> u32 {
    if ratio(ink, backing) >= target {
        return backing;
    }
    if ratio(ink, extreme) < target {
        return extreme;
    }
    let (mut low, mut high) = (0_f32, 1_f32);
    for _ in 0..12 {
        let middle = (low + high) / 2.;
        if ratio(ink, blend(backing, extreme, middle)) >= target {
            high = middle;
        } else {
            low = middle;
        }
    }
    blend(backing, extreme, high)
}

/// `base` mixed `share` of the way to `over`, sRGB channels independently and
/// rounding half up (PRD VS-05).
pub(crate) fn blend(base: u32, over: u32, share: f32) -> u32 {
    let share = share.clamp(0., 1.);
    let channel = |shift: u32| {
        let base = ((base >> shift) & 255) as f32;
        let over = ((over >> shift) & 255) as f32;
        (base + (over - base) * share).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// `colour`'s tonal value, `(.28R + .55G + .17B) / 255`: the design's own value,
/// which every colour mode re-derives from instead of re-dyeing (PRD VS-05,
/// VS-06).
pub(crate) fn tone(colour: u32) -> f32 {
    let channel = |shift: u32| ((colour >> shift) & 255) as f32;
    (0.28 * channel(16) + 0.55 * channel(8) + 0.17 * channel(0)) / 255.
}

/// `colour`'s tonal value as a neutral (PRD VS-06: "Mono uses neutral values
/// only"), so hue leaves no residue in a monochrome plate.
pub(crate) fn neutral(colour: u32) -> u32 {
    let value = (tone(colour) * 255.).round() as u32;
    (value << 16) | (value << 8) | value
}

/// `colour`'s tonal value read on `hue`'s ramp: black through the hue at the
/// chrome pivot to white (PRD VS-06). Two values keep their order, so the tint
/// never decides which part of the plate is lighter. A hue that is itself black
/// or white collapses one half of the ramp, which is what the rule says.
pub(crate) fn tinted(colour: u32, hue: u32) -> u32 {
    let value = tone(colour);
    if value <= PIVOT {
        blend(BLACK, hue, value / PIVOT)
    } else {
        blend(hue, WHITE, (value - PIVOT) / (1. - PIVOT))
    }
}
