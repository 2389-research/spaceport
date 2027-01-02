// ABOUTME: Per-treatment project rooms, oversized-host fits and isolate overhead for measure.rs.
// ABOUTME: Moved verbatim from measure.rs so the module stays under the 1000-line limit.

//! The per-treatment text-room and host-fit helpers of
//! [`super`]: which project room a treatment leaves its project line, the
//! separator and ordinal reservation Afterimage, Gold Seam, Palace and Raster
//! Rush make, and the oversized-host fit for plates painted at the Atlas's own
//! host scale above the lower line (AX-02). Every function here is the one
//! `measure.rs` carried before the split, moved without change; the shared
//! line fitting and the placement ladder stay in [`super`].

use super::*;

/// The room the expanded plate's project line may use: Waybill's whole main
/// zone (the host row keeps the room the symbol and its gap leaves),
/// Interchange's mono row clear of the ordinal's own box at x = 313 with the
/// pane's code beside the project, International's lower row clear of the
/// registration bar and the code beside it (PRD §42), Afterimage's, Gold
/// Seam's and Palace's lower line clear of the ordinal beside the project,
/// Bower's 208 px Atlas name maximum inside its 225 px centred column
/// (PRD §53), Border Load's 267 px room clear of its rainbow corner, Filer's
/// 193 px room clear of its tag at x = 284, One Bit's 146-unit title clearing,
/// or every other treatment's host column.
pub(super) fn expanded_project_room(
    style: Style,
    metrics: Metrics,
    display: &Display,
    room: f32,
    inputs: &Inputs<'_>,
) -> Option<f32> {
    match style {
        Style::Waybill => Some(metrics.width - 2. * metrics.inset - style.stub()),
        Style::Afterimage => line_project_room(
            display,
            room,
            inputs,
            afterimage::SEPARATOR,
            inputs.text_size,
        ),
        Style::GoldSeam => {
            line_project_room(display, room, inputs, goldseam::SEPARATOR, inputs.text_size)
        }
        Style::Palace => {
            line_project_room(display, room, inputs, palace::SEPARATOR, inputs.text_size)
        }
        Style::RasterRush => line_project_room(
            display,
            room,
            inputs,
            rasterrush::SEPARATOR,
            inputs.text_size,
        ),
        Style::Professional => {
            let size = professional::project_size(inputs.text_size);
            line_project_room(display, room, inputs, professional::SEPARATOR, size)
                .map(|room| room.min(professional::STATUS_ROOM))
        }
        Style::BorderLoad => {
            // Border Load sets the project at x = 19 with no Atlas maximum; the
            // app elides it to the 267 units clear of the rainbow corner.
            Some(borderload::PROJECT_MAX_WIDTH)
        }
        // Filer sets the project at x = 91 with a 400-unit Atlas maximum that
        // runs past the plate; the app elides it to the 193 units clear of the
        // tag's lead at x = 284.
        Style::Filer => Some(filer::PROJECT_MAX_WIDTH),
        Style::Ready => {
            // Ready centres the project inside two six-character asterisk runs
            // at the title's pixel advance; an unsupported run falls back to
            // native shaping and reserves the asterisks in the shaped face.
            let size = ready::project_size(inputs.text_size);
            let project = display.project.as_deref().unwrap_or("");
            let reserved =
                ready::title_decor_advance(project, inputs.text_size).unwrap_or_else(|| {
                    (inputs.advance)(Role::Project, ready::TITLE_LEAD_DECOR, size)
                        + (inputs.advance)(Role::Project, ready::TITLE_TRAIL_DECOR, size)
                });
            (reserved <= room).then(|| (room - reserved).max(0.))
        }
        Style::Interchange => {
            let mono = interchange::mono_room();
            let code = display
                .line
                .iter()
                .find(|part| part.role == Role::Code)
                .map_or(0., |part| {
                    (inputs.advance)(Role::Code, &part.shaped(), inputs.text_size) + metrics.gap
                });
            (code <= mono).then_some(mono - code)
        }
        Style::International => {
            let lower = international::lower_room();
            let code = display
                .line
                .iter()
                .find(|part| part.role == Role::Code)
                .map_or(0., |part| {
                    (inputs.advance)(Role::Code, &part.shaped(), inputs.text_size) + metrics.gap
                });
            (code <= lower).then(|| (lower - code).max(0.))
        }
        Style::Bower => Some(bower::PROJECT_MAX_WIDTH),
        Style::CutPaste => cutpaste::project_room(display, metrics, inputs),
        _ => Some(room),
    }
}

/// Afterimage's, Gold Seam's, Palace's, Raster Rush's and Professional's
/// project room on a line the Atlas sets a separator and the ordinal on
/// (`name / num2`, `name   #num`, `project  –  tag`), or `None` when the
/// ordinal and separator alone overflow the line. `size` is the title the
/// project is fitted at: the body for the first four, which draw the line at
/// the body size, and Professional's own title size, which draws it 1.25×
/// above the body (AX-02).
pub(super) fn line_project_room(
    display: &Display,
    room: f32,
    inputs: &Inputs<'_>,
    separator: &str,
    size: f32,
) -> Option<f32> {
    let has_project = display
        .project
        .as_deref()
        .is_some_and(|project| !project.is_empty());
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    let reserved = match (has_project, ordinal) {
        (true, Some(part)) => {
            (inputs.advance)(Role::Ordinal, &part.shaped(), size)
                + (inputs.advance)(Role::Ordinal, separator, size)
        }
        _ => 0.,
    };
    (reserved <= room).then(|| (room - reserved).max(0.))
}

/// A host painted at the Atlas's own scale above the lower line: shaped at
/// `size` and elided to `room`, rather than the body-size line [`fit_line`]
/// fits (AX-02). A host that cannot fit even elided folds the badge to its tab
/// rather than dropping the headline.
pub(super) fn fit_oversized_host(
    display: &mut Display,
    inputs: &Inputs<'_>,
    size: f32,
    room: f32,
) -> bool {
    let Some(index) = display.line.iter().position(|part| part.role == Role::Host) else {
        return true;
    };
    let shaped = |part: &Part| (inputs.advance)(Role::Host, &part.shaped(), size);
    if shaped(&display.line[index]) <= room {
        return true;
    }
    let overhead = isolate_overhead(Role::Host, inputs, size);
    let fitted = elide(
        &display.line[index].text,
        (room - overhead).max(0.),
        inputs,
        Role::Host,
        size,
    );
    if fitted.is_empty() {
        return false;
    }
    display.line[index].text = fitted;
    shaped(&display.line[index]) <= room
}

/// The shape size and the room of a host the treatment paints at the Atlas's
/// own scale above its lower line, or `None` where the host stands on the
/// shared line (AX-02). Afterimage's 40/14 host is capped at its 188-unit
/// maximum, Interchange's 41/14 at its 207-unit maximum and the room the plate
/// leaves, International's 57/15 at the plate's room and Palace's 47/13 at its
/// 254-unit maximum. Gold Seam's 53/15
/// host is capped at its 190-unit maximum, which bounds the glyph run alone:
/// the bidi isolate pair the shared list wraps a host in measures 0.6 em in
/// the app's fallback face but paints as nothing, and at 200% text counting it
/// would leave room for one glyph and its ellipsis. Workplace's 30/14 host is
/// capped at its 186-unit maximum, which keeps it clear of its desktop icon,
/// Inspector's 28/13 host at its 171-unit maximum, Border Load's 28/14 host at
/// its 174-unit maximum, which keeps it clear of the `TAB ` line, and Filer's
/// 15/15 header path at the Atlas's 236-unit centred maximum less its `ADFS::`
/// prefix and `.$` suffix.
pub(super) fn oversized_host(style: Style, inputs: &Inputs<'_>, room: f32) -> Option<(f32, f32)> {
    match style {
        Style::Afterimage => Some((
            afterimage::host_size(inputs.text_size),
            afterimage::HOST_MAX_WIDTH,
        )),
        Style::Interchange => Some((
            interchange::host_size(inputs.text_size),
            room.min(interchange::HOST_MAX_WIDTH),
        )),
        Style::International => Some((international::host_size(inputs.text_size), room)),
        Style::GoldSeam => {
            let size = goldseam::host_size(inputs.text_size);
            Some((
                size,
                goldseam::HOST_MAX_WIDTH + isolate_overhead(Role::Host, inputs, size),
            ))
        }
        Style::Palace => Some((palace::host_size(inputs.text_size), palace::HOST_MAX_WIDTH)),
        Style::RasterRush => Some(rasterrush::host_room(inputs)),
        Style::WindowShade => Some((
            windowshade::host_size(inputs.text_size),
            windowshade::HOST_MAX_WIDTH,
        )),
        Style::NetworkNeighbor => Some((
            networkneighbor::host_size(inputs.text_size),
            networkneighbor::HOST_MAX_WIDTH,
        )),
        Style::Workbench => Some((
            workbench::host_size(inputs.text_size),
            workbench::HOST_MAX_WIDTH,
        )),
        Style::Tracker => Some((
            tracker::host_size(inputs.text_size),
            tracker::HOST_MAX_WIDTH,
        )),
        Style::Photon => Some((photon::host_size(inputs.text_size), photon::HOST_MAX_WIDTH)),
        Style::Pinstripe => Some((
            pinstripe::host_size(inputs.text_size),
            pinstripe::HOST_MAX_WIDTH,
        )),
        Style::Professional => Some((
            professional::host_size(inputs.text_size),
            professional::HOST_MAX_WIDTH,
        )),
        Style::Workplace => Some((
            workplace::host_size(inputs.text_size),
            workplace::HOST_MAX_WIDTH,
        )),
        Style::Inspector => Some((
            inspector::host_size(inputs.text_size),
            inspector::HOST_MAX_WIDTH,
        )),
        Style::Ready => Some((ready::host_size(inputs.text_size), ready::HOST_MAX_WIDTH)),
        Style::BorderLoad => Some((
            borderload::host_size(inputs.text_size),
            borderload::HOST_MAX_WIDTH,
        )),
        Style::GreenDesk => Some((
            greendesk::host_size(inputs.text_size),
            greendesk::HOST_MAX_WIDTH,
        )),
        Style::Filer => {
            let size = filer::host_size(inputs.text_size);
            let decoration = (inputs.advance)(Role::Host, filer::PATH_PREFIX, size)
                + (inputs.advance)(Role::Host, filer::PATH_SUFFIX, size);
            Some((size, filer::host_room(decoration)))
        }
        Style::OneBit => Some((onebit::host_size(inputs.text_size), onebit::HOST_MAX_WIDTH)),
        _ => None,
    }
}

/// The room a folded tab leaves its line, and the extra trailing reservation
/// past `2 · inset + mark + mark_gap`: WindowShade reserves its trailing shade
/// square (17 px plus a 5 px gap) and caps its centred title at the Atlas 107
/// units, Workbench reserves its trailing 22 × 24 gadget (20 px past the
/// reserved right inset), Tracker reserves its trailing depth gadget (23 units)
/// and caps its centred line at the Atlas 121 units, Photon reserves its
/// trailing control (14 px) and caps its centred title at the Atlas 112 units,
/// Pinstripe reserves its 7-unit Atlas right margin and caps the title at the
/// Atlas 119 units, Professional reserves its trailing control bevel (18 px
/// plus a 5 px gap) and caps its centred title at the Atlas 111 units,
/// Workplace reserves its right title button (21 px) and caps its centred
/// title at the Atlas 115 units, Inspector reserves its 16 px close box and
/// caps its centred title at the Atlas 123 units, Border Load reserves its
/// rainbow corner (the Atlas mini's 36 px at `v = 6` plus a 4 px gap) at the
/// title column's lead while the tab keeps its preferred width, Green Desk
/// reserves its trailing 21-unit gadget while the tab keeps that width, and
/// Filer its trailing 23-unit depth bevel while it keeps that width, all three
/// dropping that reservation to trim the decoration first once the pane
/// squeezes the tab narrower, and all three set no cap, so no line touches
/// either control or margin; One Bit reserves the 3 px dotted shadow band its
/// plate leaves at the right, which is part of the plate at every width, and
/// sets no cap; every other style keeps the full room and no extra reservation.
///
/// The room is what the painter's `tab_title_box` actually draws: the base
/// minus the reservation, capped at the title maximum. Subtracting it only
/// afterwards would fit text into the margin the painter never draws in.
/// Workbench's Atlas mini sets no title maximum, so its cap is infinite.
pub(super) fn tab_room(style: Style, metrics: Metrics, widest: f32) -> (f32, f32) {
    let base = widest - 2. * metrics.inset - metrics.mark - metrics.mark_gap;
    let (max_title, trail) = match style {
        Style::WindowShade => (windowshade::TAB_TITLE_MAX, windowshade::TAB_TRAIL),
        Style::NetworkNeighbor => (networkneighbor::TAB_TITLE_MAX, networkneighbor::TAB_TRAIL),
        Style::Workbench => (f32::INFINITY, workbench::TAB_TRAIL),
        Style::Tracker => (tracker::TAB_TITLE_MAX, tracker::TAB_TRAIL),
        Style::Photon => (photon::TAB_TITLE_MAX, photon::TAB_TRAIL),
        Style::Pinstripe => (pinstripe::TAB_TITLE_MAX, pinstripe::TAB_TRAIL),
        Style::Professional => (professional::TAB_TITLE_MAX, professional::TAB_TRAIL),
        Style::Workplace => (workplace::TAB_TITLE_MAX, workplace::TAB_TRAIL),
        Style::Inspector => (inspector::TAB_TITLE_MAX, inspector::TAB_TRAIL),
        Style::BorderLoad => (
            f32::INFINITY,
            if widest >= metrics.width {
                borderload::TAB_TRAIL
            } else {
                0.
            },
        ),
        Style::GreenDesk => (
            f32::INFINITY,
            if widest >= metrics.width {
                greendesk::TAB_TRAIL
            } else {
                0.
            },
        ),
        Style::Filer => (
            f32::INFINITY,
            if widest >= metrics.width {
                filer::TAB_TRAIL
            } else {
                0.
            },
        ),
        Style::OneBit => (f32::INFINITY, onebit::TAB_TRAIL),
        _ => return (base, 0.),
    };
    ((base - trail).clamp(0., max_title), trail)
}

/// What isolating a part adds to its shaped width at `size`, measured with the
/// same advance the line uses, so an isolate the font draws with width is
/// budgeted.
pub(crate) fn isolate_overhead(role: Role, inputs: &Inputs<'_>, size: f32) -> f32 {
    let sample = Part {
        role,
        text: "a".to_owned(),
    };
    (inputs.advance)(role, &sample.shaped(), size) - (inputs.advance)(role, "a", size)
}
