// ABOUTME: Workbench's plain geometry: the shape list, the Atlas desktop-object families, the frame, gadgets, scroller and busy wheel.
// ABOUTME: Backdrop inks only: the ink resolution and GPUI paint live beside this file.

use super::super::palette;
use super::*;

/// One painted primitive of the Workbench branch, in sheet pixels: a filled
/// rectangle, a stroked segment or polyline, a disc, or a filled polygon (the
/// busy wheel's rotated segments). The geometry returns these tokens; the
/// painter resolves each through [`inks::paint_ink`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    /// A filled axis-aligned rectangle.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        ink: Ink,
    },
    /// A stroked segment `from → to`.
    Line {
        from: (f32, f32),
        to: (f32, f32),
        ink: Ink,
        width: f32,
    },
    /// An open stroked polyline.
    Polyline {
        points: Vec<(f32, f32)>,
        ink: Ink,
        width: f32,
    },
    /// A disc, filled and/or stroked.
    Disc {
        centre: (f32, f32),
        radius: f32,
        fill: Option<Ink>,
        stroke: Option<(Ink, f32)>,
    },
    /// A filled polygon, used for the busy wheel's rotated segments.
    Polygon { points: Vec<(f32, f32)>, ink: Ink },
}

impl Shape {
    /// The ink tokens this shape paints, in painting order.
    #[cfg(test)]
    pub(crate) fn inks(&self) -> Vec<Ink> {
        match self {
            Self::Rect { ink, .. }
            | Self::Line { ink, .. }
            | Self::Polyline { ink, .. }
            | Self::Polygon { ink, .. } => vec![*ink],
            Self::Disc { fill, stroke, .. } => fill
                .iter()
                .copied()
                .chain(stroke.map(|(ink, _)| ink))
                .collect(),
        }
    }
}

/// `F`'s clamped index: past the study's five objects the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four classes the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The desktop object class the Atlas `desktopIcon(1, …)` bank selects:
/// `kind = (1 + C) % 4` — `0` the computer (machines), `1` the diskette
/// (storage media), `2` the program (applications) and `3` the white square
/// with the palm (organizer tools).
pub(crate) fn icon_class(cut: u8) -> u8 {
    (1 + clamped_cut(cut)) % 4
}

/// The object within the class: the Atlas `styleOf` value `F`.
pub(crate) fn icon_object(form: u8) -> u8 {
    clamped_form(form)
}

/// A filled rectangle pushed onto `out`.
fn rect(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Ink) {
    out.push(Shape::Rect {
        x,
        y,
        width,
        height,
        ink,
    });
}

/// A `l`-unit rectangle outline in `ink`: `edge(x, y, w, h, v, l)`.
fn edge(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Ink, l: f32) {
    rect(out, x, y, width, l, ink);
    rect(out, x, y + height - l, width, l, ink);
    rect(out, x, y, l, height, ink);
    rect(out, x + width - l, y, l, height, ink);
}

/// The Atlas `rule(x, y, u, v, col, l)` pushed onto `out`.
fn rule(out: &mut Vec<Shape>, from: (f32, f32), to: (f32, f32), ink: Ink, width: f32) {
    out.push(Shape::Line {
        from,
        to,
        ink,
        width,
    });
}

/// The Atlas `shape(pts, null, stroke, l)` open polyline pushed onto `out`.
fn polyline(out: &mut Vec<Shape>, points: Vec<(f32, f32)>, ink: Ink, width: f32) {
    out.push(Shape::Polyline { points, ink, width });
}

/// The Atlas `disk(x, y, r, fill, stroke, l)` pushed onto `out`.
fn disc(
    out: &mut Vec<Shape>,
    centre: (f32, f32),
    radius: f32,
    fill: Option<Ink>,
    stroke: Option<(Ink, f32)>,
) {
    out.push(Shape::Disc {
        centre,
        radius,
        fill,
        stroke,
    });
}

/// The Atlas `folder(x, y, s, v)`: the 17 × 12 body, its tab, the paper face,
/// the eight ruled lines and their shadows.
fn folder(out: &mut Vec<Shape>, x: f32, y: f32, s: f32, fill: Ink) {
    let r = |out: &mut Vec<Shape>, u: f32, w: f32, width: f32, height: f32, ink: Ink| {
        rect(out, x + u * s, y + w * s, width * s, height * s, ink);
    };
    r(out, 0., 2., 17., 12., Ink::Outline(INK));
    r(out, 1., 0., 7., 3., Ink::Outline(INK));
    r(out, 2., 1., 5., 2., fill);
    r(out, 1., 3., 15., 10., fill);
    r(out, 3., 4., 12., 8., Ink::Raw(WHITE));
    r(out, 4., 5., 8., 1., Ink::Raw(SILVER));
    for i in 0..9 {
        let u = 3. - (i / 3) as f32;
        let row = 6. + i as f32;
        r(out, u, row, 17., 1., Ink::Raw(INK));
        if i > 0 && i < 8 {
            r(
                out,
                u + 1.,
                row,
                15.,
                1.,
                if i == 1 { Ink::Raw(WHITE) } else { fill },
            );
        }
    }
}

/// The Atlas `rawcomputer` palette for one object `who`, in the computer's own
/// scale `s` at its origin `(x, y)`: the frame fill `a`, highlight `b`, shadow
/// `d` and screen, or the Atlas `mono` two-value case (`a` and `d` in `INK`,
/// `b` and the screen in `WHITE`).
#[derive(Clone, Copy)]
struct Computer {
    /// The frame fill `a`.
    a: u32,
    /// The frame highlight `b`.
    b: u32,
    /// The frame shadow `d`.
    d: u32,
    /// The screen and window fill.
    screen: u32,
    /// Whether the two-value case is drawn.
    mono: bool,
    /// The object's origin across.
    x: f32,
    /// The object's origin down.
    y: f32,
    /// The object's own scale.
    s: f32,
}

impl Computer {
    /// The palette for `who` with or without the `mono` two-value case, at
    /// `(x, y)` and scale `s`.
    fn new(who: usize, mono: bool, x: f32, y: f32, s: f32) -> Self {
        let a = if mono { INK } else { COMPUTER_BODY[who] };
        Self {
            a,
            b: if mono {
                WHITE
            } else {
                palette::blend(a, WHITE, COMPUTER_HIGHLIGHT_SHARE)
            },
            d: if mono {
                INK
            } else {
                palette::blend(a, BLACK, COMPUTER_SHADOW_SHARE)
            },
            screen: if mono { WHITE } else { COMPUTER_SCREEN[who] },
            mono,
            x,
            y,
            s,
        }
    }

    /// The frame fill the four rack bodies, tower and laptop draw: `a`, or the
    /// pale `WHITE` in the two-value case.
    fn lead(&self) -> u32 {
        if self.mono { WHITE } else { self.a }
    }

    /// One rectangle `(u, v, width, height)` of the computer's own grid.
    fn r(&self, out: &mut Vec<Shape>, u: f32, v: f32, width: f32, height: f32, ink: Ink) {
        rect(
            out,
            self.x + u * self.s,
            self.y + v * self.s,
            width * self.s,
            height * self.s,
            ink,
        );
    }

    /// The Atlas `frame(u, v, w, h, f)`: the two black outlines, the fill, the
    /// pale highlight, the `b` and `d` rails.
    fn frame(&self, out: &mut Vec<Shape>, u: f32, v: f32, width: f32, height: f32, fill: Ink) {
        self.r(out, u, v + 1., width, height - 2., Ink::Outline(BLACK));
        self.r(out, u + 1., v, width - 2., height, Ink::Outline(BLACK));
        self.r(out, u + 1., v + 1., width - 2., height - 2., fill);
        self.r(out, u + 1., v + 1., width - 2., 1., Ink::Raw(WHITE));
        self.r(out, u + 1., v + 2., 1., height - 4., Ink::Raw(self.b));
        self.r(
            out,
            u + width - 2.,
            v + 2.,
            1.,
            height - 3.,
            Ink::Raw(self.d),
        );
        self.r(
            out,
            u + 2.,
            v + height - 2.,
            width - 3.,
            1.,
            Ink::Raw(self.d),
        );
    }
}

/// `who == 4`: the three rack units with their dark slots and indicators.
fn computer_racks(c: &Computer, out: &mut Vec<Shape>) {
    for j in 0..3u32 {
        c.frame(out, 2., 1. + 8. * j as f32, 20., 6., Ink::Raw(c.a));
    }
    for j in 0..3u32 {
        let row = 3. + 8. * j as f32;
        c.r(out, 4., row, 9., 2., Ink::Raw(INK));
        let indicator = if c.mono { INK } else { LEAF };
        c.r(out, 17., row, 3., 2., Ink::Raw(indicator));
    }
}

/// `who == 0`: the compact monitor with its stand, face and pale LED.
fn computer_desktop(c: &Computer, out: &mut Vec<Shape>) {
    c.frame(out, 3., 1., 18., 21., Ink::Raw(c.lead()));
    c.r(out, 5., 22., 14., 1., Ink::Outline(BLACK));
    c.r(out, 6., 23., 12., 1., Ink::Outline(BLACK));
    c.frame(out, 5., 3., 14., 12., Ink::Raw(c.d));
    c.r(out, 7., 5., 10., 8., Ink::Raw(c.screen));
    c.r(out, 9., 7., 1., 2., Ink::Raw(INK));
    c.r(out, 14., 7., 1., 2., Ink::Raw(INK));
    c.r(out, 10., 11., 4., 1., Ink::Raw(INK));
    c.r(out, 9., 10., 1., 1., Ink::Raw(INK));
    c.r(out, 14., 10., 1., 1., Ink::Raw(INK));
    c.r(out, 12., 17., 6., 1., Ink::Raw(INK));
    let led = if c.mono { INK } else { COMPUTER_LED };
    c.r(out, 5., 17., 2., 2., Ink::Raw(led));
}

/// `who == 1`: the desktop tower beside its monitor.
fn computer_tower(c: &Computer, out: &mut Vec<Shape>) {
    c.frame(out, 0., 3., 17., 14., Ink::Raw(c.lead()));
    c.r(out, 2., 5., 13., 10., Ink::Outline(INK));
    c.r(out, 3., 6., 11., 8., Ink::Raw(c.screen));
    c.r(out, 4., 7., 9., 2., Ink::Raw(c.d));
    c.r(out, 5., 10., 4., 1., Ink::Raw(INK));
    c.r(out, 5., 12., 6., 1., Ink::Raw(INK));
    c.r(out, 6., 17., 5., 3., Ink::Outline(INK));
    c.frame(out, 2., 19., 14., 4., Ink::Raw(c.lead()));
    c.frame(out, 17., 1., 7., 22., Ink::Raw(c.lead()));
    for j in [4., 6., 15., 17., 19.] {
        c.r(out, 19., j, 3., 1., Ink::Raw(INK));
    }
    let lamp = if c.mono { INK } else { LEAF };
    c.r(out, 19., 10., 2., 2., Ink::Raw(lamp));
}

/// `who == 2`: the wide screen on its pale base.
fn computer_laptop(c: &Computer, out: &mut Vec<Shape>) {
    c.frame(out, 2., 3., 20., 15., Ink::Raw(c.lead()));
    c.r(out, 4., 5., 16., 11., Ink::Outline(INK));
    c.r(out, 5., 6., 14., 9., Ink::Raw(c.screen));
    c.r(out, 7., 8., 5., 1., Ink::Raw(INK));
    c.frame(out, 0., 17., 24., 5., Ink::Raw(c.lead()));
    c.r(out, 5., 19., 14., 1., Ink::Raw(INK));
}

/// `who == 3`: the three stacked terminals with their pale screens and silver
/// bases.
fn computer_terminals(c: &Computer, out: &mut Vec<Shape>) {
    for j in 0..3u32 {
        let shift = 2. * j as f32;
        c.frame(
            out,
            6. - shift,
            1. + 3. * j as f32,
            17.,
            17.,
            Ink::Raw(c.lead()),
        );
        c.r(
            out,
            9. - shift,
            2. + 3. * j as f32,
            10.,
            6.,
            Ink::Raw(WHITE),
        );
        c.r(
            out,
            8. - shift,
            10. + 3. * j as f32,
            12.,
            6.,
            Ink::Raw(SILVER),
        );
        c.r(out, 10. - shift, 12. + 3. * j as f32, 7., 1., Ink::Raw(INK));
    }
}

/// The Atlas `rawcomputer(x, y, s, mono = false, who)`: the five workstation
/// silhouettes, their frames in `Z`, their fill `a`, highlight `b`, shadow `d`,
/// screen and details, all in the computer's own scale `s`. With `mono` the
/// Atlas draws the two-value case: `a` and `d` in the dark `INK`, `b` and the
/// screen in `WHITE`, and the lead's and the tower's indicator in `INK`.
fn rawcomputer(out: &mut Vec<Shape>, x: f32, y: f32, s: f32, who: u8, mono: bool) {
    let who = usize::from(clamped_form(who));
    let c = Computer::new(who, mono, x, y, s);
    match who {
        4 => computer_racks(&c, out),
        0 => computer_desktop(&c, out),
        1 => computer_tower(&c, out),
        2 => computer_laptop(&c, out),
        _ => computer_terminals(&c, out),
    }
}

/// The Atlas `rawdiskette(x, y, z)`: the five 3½-inch diskette objects.
fn rawdiskette(out: &mut Vec<Shape>, x: f32, y: f32, z: f32, who: u8) {
    match clamped_form(who) {
        0 => diskette_box(out, x, y, z),
        1 => diskette_disc(out, x, y, z),
        2 => diskette_stack(out, x, y, z),
        3 => diskette_face(out, x, y, z),
        _ => diskette_twin(out, x, y, z),
    }
}

/// Diskette `F = 0`: the dark disk with the pale label and silver shutter.
fn diskette_box(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    rect(
        out,
        x - 10. * z,
        y - 10. * z,
        20. * z,
        20. * z,
        Ink::Outline(INK),
    );
    rect(
        out,
        x - 8. * z,
        y - 9. * z,
        16. * z,
        8. * z,
        Ink::Raw(WHITE),
    );
    rect(out, x - 6. * z, y - 6. * z, 12. * z, 2. * z, Ink::Raw(INK));
    rect(
        out,
        x - 5. * z,
        y + 4. * z,
        10. * z,
        6. * z,
        Ink::Raw(SILVER),
    );
    rect(out, x + z, y + 5. * z, 2. * z, 4. * z, Ink::Raw(INK));
}

/// Diskette `F = 1`: the pale disc with its silver hub and two rules.
fn diskette_disc(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    disc(
        out,
        (x, y),
        10. * z,
        Some(Ink::Raw(WHITE)),
        Some((Ink::Outline(INK), 1.6 * z)),
    );
    disc(
        out,
        (x, y),
        4. * z,
        Some(Ink::Raw(SILVER)),
        Some((Ink::Raw(INK), 1.4 * z)),
    );
    rule(
        out,
        (x - 6. * z, y - 5. * z),
        (x - 4. * z, y - 7. * z),
        Ink::Raw(INK),
        1.6 * z,
    );
    rule(
        out,
        (x + 5. * z, y + 5. * z),
        (x + 7. * z, y + 3. * z),
        Ink::Raw(INK),
        1.6 * z,
    );
}

/// Diskette `F = 2`: the three dark cartridges with their silver and pale tabs.
fn diskette_stack(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    for j in 0..3 {
        let row = -8. + 6. * j as f32;
        rect(
            out,
            x - 10. * z,
            y + row * z,
            20. * z,
            5. * z,
            Ink::Outline(INK),
        );
        rect(
            out,
            x - 8. * z,
            y + (row + 1.) * z,
            11. * z,
            2. * z,
            Ink::Raw(SILVER),
        );
        rect(
            out,
            x + 6. * z,
            y + (row + 1.) * z,
            2. * z,
            2. * z,
            Ink::Raw(WHITE),
        );
    }
}

/// Diskette `F = 3`: the pale card with its dark edge and three bars.
fn diskette_face(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    rect(
        out,
        x - 8. * z,
        y - 10. * z,
        16. * z,
        20. * z,
        Ink::Raw(WHITE),
    );
    edge(
        out,
        x - 8. * z,
        y - 10. * z,
        16. * z,
        20. * z,
        Ink::Outline(INK),
        2. * z,
    );
    for h in [-4., 0., 4.] {
        rect(out, x - 4. * z, y + h * z, 8. * z, 2. * z, Ink::Raw(INK));
    }
}

/// Diskette `F = 4`: the twin-reel cartridge with its grey base.
fn diskette_twin(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    rect(
        out,
        x - 11. * z,
        y - 7. * z,
        22. * z,
        14. * z,
        Ink::Outline(INK),
    );
    for dx in [-5., 5.] {
        disc(out, (x + dx * z, y), 3.3 * z, Some(Ink::Raw(WHITE)), None);
    }
    rect(out, x - 8. * z, y + 5. * z, 16. * z, 2. * z, Ink::Raw(GREY));
}

/// The Atlas `rawprogram(x, y, z)`: the five application objects — a folder, a
/// magnifier, an envelope, a disk with a grid and a clock.
fn rawprogram(out: &mut Vec<Shape>, x: f32, y: f32, z: f32, who: u8) {
    match clamped_form(who) {
        0 => folder(out, x - 10. * z, y - 8. * z, z, Ink::Raw(YELLOW)),
        1 => program_magnifier(out, x, y, z),
        2 => program_envelope(out, x, y, z),
        3 => program_disk(out, x, y, z),
        _ => program_clock(out, x, y, z),
    }
}

/// Program `F = 1`: the pale lens on its navy rim with the dark handle.
fn program_magnifier(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    disc(
        out,
        (x - 2. * z, y - 2. * z),
        7. * z,
        Some(Ink::Raw(WHITE)),
        Some((Ink::Outline(NAVY), 2. * z)),
    );
    rule(
        out,
        (x + 3. * z, y + 3. * z),
        (x + 10. * z, y + 10. * z),
        Ink::Outline(INK),
        4. * z,
    );
    disc(
        out,
        (x - 4. * z, y - 4. * z),
        2. * z,
        Some(Ink::Raw(ICE)),
        None,
    );
}

/// Program `F = 2`: the pale envelope with its navy flap.
fn program_envelope(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    rect(
        out,
        x - 10. * z,
        y - 7. * z,
        20. * z,
        14. * z,
        Ink::Raw(WHITE),
    );
    edge(
        out,
        x - 10. * z,
        y - 7. * z,
        20. * z,
        14. * z,
        Ink::Outline(INK),
        1.6 * z,
    );
    polyline(
        out,
        vec![
            (x - 10. * z, y - 7. * z),
            (x, y + z),
            (x + 10. * z, y - 7. * z),
        ],
        Ink::Raw(NAVY),
        1.6 * z,
    );
}

/// Program `F = 3`: the silver card with its green header and 3 × 3 grid.
fn program_disk(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    rect(
        out,
        x - 8. * z,
        y - 10. * z,
        16. * z,
        20. * z,
        Ink::Raw(SILVER),
    );
    edge(
        out,
        x - 8. * z,
        y - 10. * z,
        16. * z,
        20. * z,
        Ink::Outline(INK),
        1.4 * z,
    );
    rect(
        out,
        x - 5. * z,
        y - 7. * z,
        10. * z,
        4. * z,
        Ink::Raw(PROGRAM_GREEN),
    );
    for j in 0..3 {
        for q in 0..3 {
            rect(
                out,
                x + (-5. + 4. * j as f32) * z,
                y + (-1. + 3. * q as f32) * z,
                2. * z,
                2. * z,
                Ink::Raw(INK),
            );
        }
    }
}

/// Program `F = 4`: the pale clock face with its two hands and navy crown.
fn program_clock(out: &mut Vec<Shape>, x: f32, y: f32, z: f32) {
    disc(
        out,
        (x, y),
        9. * z,
        Some(Ink::Raw(WHITE)),
        Some((Ink::Outline(INK), 2. * z)),
    );
    rule(out, (x, y), (x + 4. * z, y - 5. * z), Ink::Raw(INK), 2. * z);
    rule(
        out,
        (x, y),
        (x - 6. * z, y - 3. * z),
        Ink::Raw(NAVY),
        2. * z,
    );
    rect(out, x - 3. * z, y - 12. * z, 6. * z, 3. * z, Ink::Raw(NAV));
}

/// The Atlas `rawpalm(x, y, r, col = K)`: the five pocket-organizer objects,
/// drawn in the dark `K` on their pale white object box, so every stroke takes
/// the pale-rail context.
fn rawpalm(out: &mut Vec<Shape>, x: f32, y: f32, r: f32, who: u8) {
    let k = r / 10.;
    let pen = Ink::OnRail(INK);
    match clamped_form(who) {
        0 => {
            edge(out, x - 9. * k, y - 9. * k, 18. * k, 18. * k, pen, 2. * k);
            polyline(
                out,
                vec![
                    (x - 7. * k, y - 2. * k),
                    (x - 2. * k, y + 4. * k),
                    (x + 10. * k, y - 9. * k),
                ],
                pen,
                3. * k,
            );
        }
        1 => {
            rect(out, x - 9. * k, y - 10. * k, 18. * k, 20. * k, pen);
            for j in [-5., 0., 5.] {
                rect(
                    out,
                    x - 6. * k,
                    y + j * k,
                    12. * k,
                    2. * k,
                    Ink::OnRail(PALM_GREEN),
                );
            }
        }
        2 => {
            disc(out, (x, y), 9. * k, None, Some((pen, 2. * k)));
            rule(out, (x, y), (x, y - 6. * k), pen, 2. * k);
            rule(out, (x, y), (x + 6. * k, y + 3. * k), pen, 2. * k);
        }
        3 => {
            rect(out, x - 2. * k, y - 10. * k, 4. * k, 13. * k, pen);
            disc(out, (x, y + 8. * k), 2.4 * k, Some(pen), None);
        }
        _ => {
            for j in 0..3 {
                let row = j as f32 * 7. - 7.;
                disc(out, (x - 8. * k, y + row * k), 2. * k, Some(pen), None);
                rect(out, x - 3. * k, y + (row - 1.) * k, 13. * k, 3. * k, pen);
            }
        }
    }
}

/// The Atlas `desktopIcon(f = 1, x, y, z, mono = false)` bank: `kind = (1 + C)
/// % 4` selects the class and `who = F` the object. Green Desk draws the same
/// bank through this emitter over its own dyed paper, and One Bit the bank-0
/// class with its `mono` two-value case.
pub(crate) fn desktop_icon(
    out: &mut Vec<Shape>,
    form: u8,
    cut: u8,
    x: f32,
    y: f32,
    z: f32,
    mono: bool,
) {
    let who = icon_object(form);
    match icon_class(cut) {
        0 => rawcomputer(out, x - 10.8 * z, y - 10.8 * z, z * 0.9, who, mono),
        1 => rawdiskette(out, x, y, z, who),
        2 => rawprogram(out, x, y, z, who),
        _ => {
            rect(
                out,
                x - 11. * z,
                y - 11. * z,
                22. * z,
                22. * z,
                Ink::Raw(WHITE),
            );
            rawpalm(out, x, y, z * 10., who);
        }
    }
}

/// The expanded plate's primary object `diskette(38, 62, 2.4)`: the class `C`
/// and object `F` as raw shapes.
pub(crate) fn icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    desktop_icon(
        &mut out,
        form,
        cut,
        PRIMARY_ORIGIN.0,
        PRIMARY_ORIGIN.1,
        PRIMARY_SCALE,
        false,
    );
    out
}

/// The folded tab's object shapes inside its 26 px icon box: the same class
/// `C` and object `F` at `(13, 13)` and `1×`.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    desktop_icon(
        &mut out,
        form,
        cut,
        MINI_ICON_CENTRE.0,
        MINI_ICON_CENTRE.1,
        MINI_ICON_SCALE,
        false,
    );
    out
}

/// The eight busy-wheel segments at `elapsed` seconds: `at(319, 62, 2t, …)`
/// with each segment turned by the accumulated `TAU / 8`, the first four in
/// `o` and the last four in `L`.
pub(crate) fn wheel_shapes(elapsed: f64) -> Vec<Shape> {
    let mut out = Vec::with_capacity(WHEEL_SEGMENTS);
    for j in 0..WHEEL_SEGMENTS {
        let angle = (elapsed * WHEEL_RATE + (j as f64 + 1.) * std::f64::consts::TAU / 8.) as f32;
        let (sin, cos) = angle.sin_cos();
        let turn = |px: f32, py: f32| {
            (
                WHEEL_CENTRE.0 + px * cos - py * sin,
                WHEEL_CENTRE.1 + px * sin + py * cos,
            )
        };
        let points = vec![
            turn(WHEEL_SEG_X, WHEEL_SEG_Y),
            turn(WHEEL_SEG_X + WHEEL_SEG_WIDTH, WHEEL_SEG_Y),
            turn(
                WHEEL_SEG_X + WHEEL_SEG_WIDTH,
                WHEEL_SEG_Y + WHEEL_SEG_HEIGHT,
            ),
            turn(WHEEL_SEG_X, WHEEL_SEG_Y + WHEEL_SEG_HEIGHT),
        ];
        let ink = if j > 3 {
            Ink::Raw(WHITE)
        } else {
            Ink::Outline(ORANGE)
        };
        out.push(Shape::Polygon { points, ink });
    }
    out
}

/// The expanded plate's shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the dyed drawer, the 2 px pale frame, the pale
/// title rail, the left gadget well, the two depth gadgets, the vertical
/// scroller, the primary object and the eight-segment busy wheel.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    let title = title_height(text_size);
    let drawer = Ink::Raw(DRAWER_BLUE);
    let pale = Ink::Raw(WHITE);
    rect(&mut out, 0., 0., width, height, drawer);
    edge(&mut out, 0., 0., width, height, pale, FRAME);
    rect(
        &mut out,
        RAIL_TOP,
        RAIL_TOP,
        width - 2. * RAIL_TOP,
        title - RAIL_TOP,
        pale,
    );
    // The left gadget well and its pale plate and orange latch.
    rect(&mut out, WELL_X, WELL_Y, WELL_WIDTH, WELL_HEIGHT, drawer);
    rect(
        &mut out,
        WELL_PLATE.0,
        WELL_PLATE.1,
        WELL_PLATE.2,
        WELL_PLATE.3,
        pale,
    );
    rect(
        &mut out,
        WELL_LATCH.0,
        WELL_LATCH.1,
        WELL_LATCH.2,
        WELL_LATCH.3,
        Ink::OnRail(ORANGE),
    );
    // The two depth gadgets: the leading button's paired rectangle is pale,
    // the trailing button's orange.
    for x in [width - GADGET_RIGHT_FIRST, width - GADGET_RIGHT_SECOND] {
        rect(&mut out, x, GADGET_TOP, GADGET_WIDTH, GADGET_HEIGHT, drawer);
        rect(
            &mut out,
            x + GADGET_PAIR_ONE.0,
            GADGET_TOP + GADGET_PAIR_ONE.1,
            GADGET_PAIR_ONE.2,
            GADGET_PAIR_ONE.3,
            pale,
        );
        let pair_two = if (x - (width - GADGET_RIGHT_SECOND)).abs() < 0.01 {
            Ink::Outline(ORANGE)
        } else {
            pale
        };
        rect(
            &mut out,
            x + GADGET_PAIR_TWO.0,
            GADGET_TOP + GADGET_PAIR_TWO.1,
            GADGET_PAIR_TWO.2,
            GADGET_PAIR_TWO.3,
            pair_two,
        );
        edge(
            &mut out,
            x + GADGET_PAIR_TWO.0,
            GADGET_TOP + GADGET_PAIR_TWO.1,
            GADGET_PAIR_TWO.2,
            GADGET_PAIR_TWO.3,
            drawer,
            1.,
        );
    }
    // The right-hand vertical scroller and its pale thumb with the orange
    // insert.
    rect(
        &mut out,
        width - SCROLLER_RIGHT,
        title,
        SCROLLER_WIDTH,
        height - title - SCROLLER_BOTTOM,
        pale,
    );
    rect(
        &mut out,
        width - THUMB_RIGHT,
        title + THUMB_TOP_PAD,
        THUMB_WIDTH,
        THUMB_HEIGHT,
        pale,
    );
    rect(
        &mut out,
        width - THUMB_RIGHT,
        title + THUMB_TOP_PAD + THUMB_INSET_PAD,
        THUMB_WIDTH,
        THUMB_INSET_HEIGHT,
        Ink::OnRail(ORANGE),
    );
    out.extend(icon_shapes(form, cut));
    out.extend(wheel_shapes(elapsed));
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the dyed field,
/// the 2 px pale frame, the white inner field, the trailing 22 × 24 gadget
/// with its paired pale rectangles and its pair of blue edges, and the 26 px
/// white icon box. The object is the separate [`tab_icon_shapes`] canvas
/// inside that box.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    let drawer = Ink::Raw(DRAWER_BLUE);
    let pale = Ink::Raw(WHITE);
    rect(&mut out, 0., 0., width, height, drawer);
    edge(&mut out, 0., 0., width, height, pale, FRAME);
    rect(
        &mut out,
        FRAME,
        FRAME,
        width - 2. * FRAME,
        height - 2. * FRAME,
        pale,
    );
    let gadget_x = width - TAB_GADGET_RIGHT;
    let gadget_y = (height - TAB_GADGET_HEIGHT) / 2.;
    rect(
        &mut out,
        gadget_x,
        gadget_y,
        TAB_GADGET_WIDTH,
        TAB_GADGET_HEIGHT,
        drawer,
    );
    rect(
        &mut out,
        gadget_x + GADGET_PAIR_ONE.0,
        gadget_y + GADGET_PAIR_ONE.1,
        GADGET_PAIR_ONE.2,
        GADGET_PAIR_ONE.3,
        pale,
    );
    rect(
        &mut out,
        gadget_x + GADGET_PAIR_TWO.0,
        gadget_y + GADGET_PAIR_TWO.1,
        GADGET_PAIR_TWO.2,
        GADGET_PAIR_TWO.3,
        pale,
    );
    edge(
        &mut out,
        gadget_x + GADGET_PAIR_TWO.0,
        gadget_y + GADGET_PAIR_TWO.1,
        GADGET_PAIR_TWO.2,
        GADGET_PAIR_TWO.3,
        drawer,
        1.,
    );
    let box_top = (height - TAB.mark) / 2.;
    rect(&mut out, TAB.inset, box_top, TAB.mark, TAB.mark, pale);
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size: the frame, rail, well, gadgets, scroller, primary object and
/// eight wheel segments. An explicit bounded proxy, not a frame time.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 67;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes at the standard plate and text size, or the folded tab's
/// strip shapes plus its mini object. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            expanded_shapes(form, cut, LINE_SIZE, PLATE_WIDTH, PLATE_HEIGHT, 0.).len()
        }
        Density::Tab => tab_shapes(TAB.width, TAB.height).len() + tab_icon_shapes(form, cut).len(),
    }
}
