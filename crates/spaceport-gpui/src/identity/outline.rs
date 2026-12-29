// ABOUTME: Reads a sign's path data into contours, and fits them into the mark's box.
// ABOUTME: Plain geometry in the 32-unit view box, so the fit is provable without a window.

//! §26 draws a sign in a 32-unit view box and fits it into the box the measure
//! step returned without stretching it: one scale for both axes, centred, so
//! the shape never distorts. This module is that rule as data — contours of
//! lines and curves, plus the scale and origin that place them — and holds no
//! GPUI type, so its tests run headless.
//!
//! Path data is read for the commands the published table uses: absolute
//! `M L H V C Q T A Z`. Anything else — a relative command, an `S`, a rotated
//! arc — is refused rather than approximated, because a sign drawn half right is
//! worse than a mark with no artwork. The fill rule is even-odd (VS-01, §26),
//! which is how a closed inner contour punches a hole, so the contours keep the
//! direction the atlas wrote them in and nothing is re-wound.

use super::measure::Rect;

/// The view box every published sign is drawn in (PRD §26).
pub(crate) const VIEW: f32 = 32.;

/// A quarter turn in radians: an arc is split into pieces no larger than this,
/// each of which one cubic stands in for.
const QUARTER_TURN: f32 = std::f32::consts::FRAC_PI_2;

/// A full turn in radians.
const TURN: f32 = std::f32::consts::TAU;

/// What one cubic's control points reach along the tangent to stand in for a
/// quarter of an ellipse: the classic `4/3 · tan(θ/4)`.
const ARC_CONTROL: f32 = 4. / 3.;

/// One point in the sign's own coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Point {
    /// Across, from the view box's left edge.
    pub(crate) x: f32,
    /// Down, from the view box's top edge.
    pub(crate) y: f32,
}

/// One instruction of a contour, from the point before it to the point it ends
/// at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Segment {
    /// A straight line to the point.
    Line {
        /// Where the line ends.
        to: Point,
    },
    /// A quadratic curve: one control point between the ends.
    Quadratic {
        /// The point the curve bends toward.
        control: Point,
        /// Where the curve ends.
        to: Point,
    },
    /// A cubic curve: two control points between the ends.
    Cubic {
        /// The first point the curve bends toward.
        control_a: Point,
        /// The second point the curve bends toward.
        control_b: Point,
        /// Where the curve ends.
        to: Point,
    },
}

impl Segment {
    /// Where the segment leaves the pen.
    pub(crate) fn to(self) -> Point {
        match self {
            Self::Line { to } | Self::Quadratic { to, .. } | Self::Cubic { to, .. } => to,
        }
    }

    /// This segment with every point placed by `place`.
    fn placed(self, place: impl Fn(Point) -> Point) -> Self {
        match self {
            Self::Line { to } => Self::Line { to: place(to) },
            Self::Quadratic { control, to } => Self::Quadratic {
                control: place(control),
                to: place(to),
            },
            Self::Cubic {
                control_a,
                control_b,
                to,
            } => Self::Cubic {
                control_a: place(control_a),
                control_b: place(control_b),
                to: place(to),
            },
        }
    }
}

/// One contour: where it starts, and the segments that leave it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Subpath {
    /// The segments of the contour, in drawing order.
    pub(crate) segments: Vec<Segment>,
    /// Where the contour starts, and where closing it returns to.
    pub(crate) start: Point,
}

/// A sign's contours, which an even-odd fill reads as one shape (PRD §26).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Outline {
    /// The contours, in the order the path data draws them. Even-odd filling
    /// makes their direction irrelevant: a contour inside another is a hole.
    pub(crate) subpaths: Vec<Subpath>,
}

impl Outline {
    /// The contours `data` draws, or `None` when it is not path data this build
    /// reads.
    pub(crate) fn parse(data: &str) -> Option<Self> {
        let mut reader = Reader::new(data);
        let mut pen = Pen::default();
        loop {
            reader.skip();
            if reader.at_end() {
                break;
            }
            pen.draw(reader.command()?, &mut reader)?;
        }
        pen.finish()
    }

    /// These contours fitted into `mask` in the 32-unit published sign view
    /// box.
    pub(crate) fn fitted(&self, mask: Rect) -> Self {
        self.fitted_in(mask, VIEW, Point::default())
    }

    /// These contours fitted into `mask`, reading the path data in a
    /// `view`-unit box whose upper left corner is `origin` in the data's own
    /// coordinates.
    pub(crate) fn fitted_in(&self, mask: Rect, view: f32, origin: Point) -> Self {
        let (scale, corner) = fit_in(mask, view, origin);
        let place = |point: Point| Point {
            x: corner.x + point.x * scale,
            y: corner.y + point.y * scale,
        };
        Self {
            subpaths: self
                .subpaths
                .iter()
                .map(|subpath| Subpath {
                    segments: subpath
                        .segments
                        .iter()
                        .map(|segment| segment.placed(place))
                        .collect(),
                    start: place(subpath.start),
                })
                .collect(),
        }
    }
}

/// The scale the 32-unit view box is drawn at inside `mask`, and the point its
/// upper left corner lands on: the smaller of the two sides, so the shape keeps
/// its proportions (VS-03), and the slack split evenly, so it stays centred.
pub(crate) fn fit(mask: Rect) -> (f32, Point) {
    fit_in(mask, VIEW, Point::default())
}

/// The scale a `view`-unit box whose upper left corner is `origin` in the
/// data's coordinates is drawn at inside `mask`, and the point the box's upper
/// left corner lands on.
pub(crate) fn fit_in(mask: Rect, view: f32, origin: Point) -> (f32, Point) {
    let scale = mask.width().min(mask.height()) / view;
    let corner = Point {
        x: mask.left + (mask.width() - view * scale) / 2. - origin.x * scale,
        y: mask.top + (mask.height() - view * scale) / 2. - origin.y * scale,
    };
    (scale, corner)
}

/// The pen while one sign's data is read: where it is, the open contour, and
/// the control point a smooth `T` mirrors.
#[derive(Default)]
struct Pen {
    /// Where the pen is now.
    at: Point,
    /// The control point of the last quadratic, which a `T` mirrors. Only a
    /// quadratic leaves one: after any other command, SVG puts the mirrored
    /// control on the pen itself.
    control: Option<Point>,
    /// The contour being drawn, once the data has opened one.
    open: Option<Subpath>,
    /// A segment drawn before any contour was opened, which no sign does.
    stray: bool,
    /// The contours finished so far.
    subpaths: Vec<Subpath>,
}

impl Pen {
    /// Draws one command's argument sets, refusing anything the table does not
    /// use.
    fn draw(&mut self, command: u8, reader: &mut Reader<'_>) -> Option<()> {
        match command {
            b'M' => self.move_to(reader),
            b'L' => self.line_to(reader),
            b'H' => self.horizontal(reader),
            b'V' => self.vertical(reader),
            b'C' => self.cubic_to(reader),
            b'Q' => self.quadratic_to(reader),
            b'T' => self.smooth_to(reader),
            b'A' => self.arc_to(reader),
            b'Z' => {
                self.close();
                Some(())
            }
            _ => None,
        }
    }

    /// `M`: start a contour, and draw a line to every further pair.
    fn move_to(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        let start = reader.point_option()?;
        self.close();
        self.open = Some(Subpath {
            segments: Vec::new(),
            start,
        });
        self.at = start;
        self.control = None;
        while let Some(to) = reader.point_option() {
            self.line(to);
        }
        Some(())
    }

    /// `L`: a line to every pair.
    fn line_to(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some(to) = reader.point_option() {
            self.line(to);
        }
        Some(())
    }

    /// `H`: a line to every x, keeping the pen's y.
    fn horizontal(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some(x) = reader.number_option() {
            let to = Point { x, y: self.at.y };
            self.line(to);
        }
        Some(())
    }

    /// `V`: a line to every y, keeping the pen's x.
    fn vertical(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some(y) = reader.number_option() {
            let to = Point { x: self.at.x, y };
            self.line(to);
        }
        Some(())
    }

    /// `C`: a cubic for every control pair and end point.
    fn cubic_to(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some((control_a, control_b, to)) = reader.cubic_option() {
            self.segment(Segment::Cubic {
                control_a,
                control_b,
                to,
            });
            self.control = None;
        }
        Some(())
    }

    /// `Q`: a quadratic for every control point and end point.
    fn quadratic_to(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some((control, to)) = reader.quadratic_option() {
            self.segment(Segment::Quadratic { control, to });
            self.control = Some(control);
        }
        Some(())
    }

    /// `T`: a quadratic whose control mirrors the last one about the pen.
    fn smooth_to(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some(to) = reader.point_option() {
            let control = match self.control {
                Some(control) => Point {
                    x: 2. * self.at.x - control.x,
                    y: 2. * self.at.y - control.y,
                },
                None => self.at,
            };
            self.segment(Segment::Quadratic { control, to });
            self.control = Some(control);
        }
        Some(())
    }

    /// `A`: an elliptical arc, read as the cubics that stand in for it.
    fn arc_to(&mut self, reader: &mut Reader<'_>) -> Option<()> {
        while let Some(arc) = reader.arc_option() {
            if arc.rotation != 0. {
                return None;
            }
            for segment in arc.curves(self.at) {
                self.segment(segment);
            }
            self.control = None;
        }
        Some(())
    }

    /// Adds one segment to the open contour.
    fn segment(&mut self, segment: Segment) {
        self.at = segment.to();
        match self.open.as_mut() {
            Some(open) => open.segments.push(segment),
            None => self.stray = true,
        }
    }

    /// Adds a line to the open contour.
    fn line(&mut self, to: Point) {
        self.segment(Segment::Line { to });
        self.control = None;
    }

    /// Ends the open contour, as `Z` and the start of the next one do. The fill
    /// closes the contour itself, so no closing segment is added.
    fn close(&mut self) {
        if let Some(open) = self.open.take()
            && !open.segments.is_empty()
        {
            self.subpaths.push(open);
        }
    }

    /// The contours read, once the data has ended: nothing drawn, or a segment
    /// drawn before any contour was opened, is refused.
    fn finish(mut self) -> Option<Outline> {
        self.close();
        (!self.subpaths.is_empty() && !self.stray).then_some(Outline {
            subpaths: self.subpaths,
        })
    }
}

/// One arc as the path data states it, in SVG's elliptical form (SVG 1.1
/// F.6.5): the radii, the rotation, the two flags and the end point.
struct Arc {
    /// Whether the arc takes the longer way round.
    large_arc: bool,
    /// The radii the ellipse is drawn with.
    radii: Point,
    /// The rotation of the x axis, in degrees.
    rotation: f32,
    /// Which way the arc turns.
    sweep: bool,
    /// Where the arc ends.
    to: Point,
}

impl Arc {
    /// The cubics that draw this arc from `from`, split into pieces no larger
    /// than a quarter turn.
    fn curves(&self, from: Point) -> Vec<Segment> {
        let (mut rx, mut ry) = (self.radii.x.abs(), self.radii.y.abs());
        if rx == 0. || ry == 0. {
            return vec![Segment::Line { to: self.to }];
        }
        let to = self.to;
        // The arc in the frame whose origin is the chord's middle.
        let (dx, dy) = ((from.x - to.x) / 2., (from.y - to.y) / 2.);
        let reach = (dx * dx) / (rx * rx) + (dy * dy) / (ry * ry);
        if reach > 1. {
            // The radii are too small to span the chord, so SVG scales them up.
            let step = reach.sqrt();
            rx *= step;
            ry *= step;
        }
        let den = rx * rx * dy * dy + ry * ry * dx * dx;
        let side = if self.large_arc == self.sweep {
            -1.
        } else {
            1.
        };
        let root = if den > 0. {
            let square = rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx;
            side * (square.max(0.) / den).sqrt()
        } else {
            0.
        };
        let (across, down) = (root * rx * dy / ry, -root * ry * dx / rx);
        let centre = Point {
            x: (from.x + to.x) / 2. + across,
            y: (from.y + to.y) / 2. + down,
        };
        let start = angle(dx - across, dy - down, rx, ry);
        let end = angle(-dx - across, -dy - down, rx, ry);
        let mut turn = end - start;
        if self.sweep && turn < 0. {
            turn += TURN;
        }
        if !self.sweep && turn > 0. {
            turn -= TURN;
        }
        let pieces = (turn.abs() / QUARTER_TURN).ceil().max(1.);
        let step = turn / pieces;
        let at = |position: f32| Point {
            x: centre.x + rx * position.cos(),
            y: centre.y + ry * position.sin(),
        };
        let pull = ARC_CONTROL * (step / 4.).tan();
        let mut curves = Vec::with_capacity(pieces as usize);
        let mut position = start;
        for piece in 0..pieces as usize {
            let last = piece + 1 == pieces as usize;
            // The last piece ends exactly where the data says, so an arc that
            // nearly closes on itself does close.
            let next = if last { end } else { position + step };
            let close = if last { to } else { at(next) };
            let begin = at(position);
            curves.push(Segment::Cubic {
                control_a: Point {
                    x: begin.x - pull * rx * position.sin(),
                    y: begin.y + pull * ry * position.cos(),
                },
                control_b: Point {
                    x: close.x + pull * rx * next.sin(),
                    y: close.y - pull * ry * next.cos(),
                },
                to: close,
            });
            position = next;
        }
        curves
    }
}

/// The angle an ellipse's parameter takes to reach the vector `(x, y)`.
fn angle(x: f32, y: f32, rx: f32, ry: f32) -> f32 {
    (y / ry).atan2(x / rx)
}

/// Where one sign's path data is read from, byte by byte.
struct Reader<'a> {
    /// The bytes being read.
    data: &'a [u8],
    /// How far they have been read.
    at: usize,
}

impl<'a> Reader<'a> {
    /// Reads `data`.
    fn new(data: &'a str) -> Self {
        Self {
            data: data.as_bytes(),
            at: 0,
        }
    }

    /// Whether every byte has been read.
    fn at_end(&self) -> bool {
        self.at >= self.data.len()
    }

    /// Passes over the spaces and commas between two tokens.
    fn skip(&mut self) {
        while matches!(self.data.get(self.at), Some(b' ' | b',' | b'\t' | b'\n')) {
            self.at += 1;
        }
    }

    /// The next command byte, which must be a letter.
    fn command(&mut self) -> Option<u8> {
        self.skip();
        let command = *self.data.get(self.at)?;
        if !command.is_ascii_alphabetic() {
            return None;
        }
        self.at += 1;
        Some(command)
    }

    /// The next number, if the data has one here.
    fn number_option(&mut self) -> Option<f32> {
        self.skip();
        let start = self.at;
        if matches!(self.data.get(self.at), Some(b'+' | b'-')) {
            self.at += 1;
        }
        let mut digits = self.digits();
        if self.data.get(self.at) == Some(&b'.') {
            self.at += 1;
            digits += self.digits();
        }
        if digits == 0 {
            self.at = start;
            return None;
        }
        std::str::from_utf8(&self.data[start..self.at])
            .ok()?
            .parse()
            .ok()
    }

    /// How many digits are read next, and moves past them.
    fn digits(&mut self) -> usize {
        let start = self.at;
        while matches!(self.data.get(self.at), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        self.at - start
    }

    /// The next coordinate pair, if the data has one here.
    fn point_option(&mut self) -> Option<Point> {
        let at = self.at;
        match (self.number_option(), self.number_option()) {
            (Some(x), Some(y)) => Some(Point { x, y }),
            _ => {
                self.at = at;
                None
            }
        }
    }

    /// The next cubic's two control points and end point, if the data has them.
    fn cubic_option(&mut self) -> Option<(Point, Point, Point)> {
        let at = self.at;
        match (
            self.point_option(),
            self.point_option(),
            self.point_option(),
        ) {
            (Some(control_a), Some(control_b), Some(to)) => Some((control_a, control_b, to)),
            _ => {
                self.at = at;
                None
            }
        }
    }

    /// The next quadratic's control point and end point, if the data has them.
    fn quadratic_option(&mut self) -> Option<(Point, Point)> {
        let at = self.at;
        match (self.point_option(), self.point_option()) {
            (Some(control), Some(to)) => Some((control, to)),
            _ => {
                self.at = at;
                None
            }
        }
    }

    /// The next arc, if the data has one here.
    fn arc_option(&mut self) -> Option<Arc> {
        let at = self.at;
        let arc = (|| {
            Some(Arc {
                radii: self.point_option()?,
                rotation: self.number_option()?,
                large_arc: self.number_option()? != 0.,
                sweep: self.number_option()? != 0.,
                to: self.point_option()?,
            })
        })();
        if arc.is_none() {
            self.at = at;
        }
        arc
    }
}
