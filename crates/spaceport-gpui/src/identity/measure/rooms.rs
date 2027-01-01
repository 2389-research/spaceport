// ABOUTME: The per-treatment text rooms and oversized host fits, read by the measure step.
// ABOUTME: Measures each treatment's project line and host with the shared advance; no GPUI type.

//! The expanded plate's project room and the oversized host fits for the
//! treatments whose Atlas branch sets a separate text room: Afterimage's and
//! Palace's centred project/ordinal lines, Interchange's and International's
//! oversized hosts and Waybill's, International's and Bower's columns. The
//! shared measure step reads these through [`self`](super), so the room a
//! treatment's type may use is stated with the treatment's own geometry and the
//! fitting runs on the same measured advance.

use super::super::afterimage;
use super::super::bower;
use super::super::display::{Display, Metrics, Part, Role, Style};
use super::super::interchange;
use super::super::international;
use super::super::palace;
use super::{Inputs, elide};

/// The room the expanded plate's project line may use: Waybill's whole main
/// zone (the host row keeps the room the symbol and its gap leaves),
/// Afterimage's and Palace's lower line less the separator and the ordinal the
/// Atlas sets beside the project, Interchange's mono row clear of the ordinal's
/// own box at x = 313 with the pane's code beside the project, International's
/// lower row clear of the registration bar and the code beside it (PRD §42),
/// Bower's 208 px Atlas name maximum inside its 225 px centred column (PRD
/// §53), or every other treatment's host column.
pub(super) fn expanded_project_room(
    style: Style,
    metrics: Metrics,
    display: &Display,
    room: f32,
    inputs: &Inputs<'_>,
) -> Option<f32> {
    match style {
        Style::Waybill => Some(metrics.width - 2. * metrics.inset - style.stub()),
        Style::Afterimage => afterimage_project_room(display, room, inputs),
        Style::Palace => palace_project_room(display, room, inputs),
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
        _ => Some(room),
    }
}

/// Afterimage's project room: its 190 px lower line less the separator and the
/// ordinal the Atlas sets beside the project (`name / num2`), or `None` when
/// the ordinal and separator alone overflow the line.
pub(super) fn afterimage_project_room(
    display: &Display,
    room: f32,
    inputs: &Inputs<'_>,
) -> Option<f32> {
    let has_project = display
        .project
        .as_deref()
        .is_some_and(|project| !project.is_empty());
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    let reserved = match (has_project, ordinal) {
        (true, Some(part)) => {
            (inputs.advance)(Role::Ordinal, &part.shaped(), inputs.text_size)
                + (inputs.advance)(Role::Ordinal, afterimage::SEPARATOR, inputs.text_size)
        }
        _ => 0.,
    };
    (reserved <= room).then(|| (room - reserved).max(0.))
}

/// Afterimage's host fit: the host is painted at the Atlas 40/14 scale, so it
/// is shaped at [`afterimage::host_size`] and elided to the Atlas 188 px
/// maximum width. The ordinal and the project/ordinal separator live on the
/// lower line and are budgeted by [`afterimage_project_room`].
pub(super) fn fit_afterimage(display: &mut Display, inputs: &Inputs<'_>) -> bool {
    let Some(index) = display.line.iter().position(|part| part.role == Role::Host) else {
        return true;
    };
    let size = afterimage::host_size(inputs.text_size);
    let room = afterimage::HOST_MAX_WIDTH;
    let shaped = |part: &Part| (inputs.advance)(Role::Host, &part.shaped(), size);
    if shaped(&display.line[index]) <= room {
        return true;
    }
    let sample = Part {
        role: Role::Host,
        text: "a".to_owned(),
    };
    let overhead = (inputs.advance)(Role::Host, &sample.shaped(), size)
        - (inputs.advance)(Role::Host, "a", size);
    let budget = (room - overhead).max(0.);
    let fitted = elide(&display.line[index].text, budget, inputs, Role::Host, size);
    if fitted.is_empty() {
        return false;
    }
    display.line[index].text = fitted;
    shaped(&display.line[index]) <= room
}

/// Palace's project room: its 218 px lower line less the separator and the
/// ordinal the Atlas sets beside the project (`cap + '   /   ' + num2`), or
/// `None` when the ordinal and separator alone overflow the line.
pub(super) fn palace_project_room(
    display: &Display,
    room: f32,
    inputs: &Inputs<'_>,
) -> Option<f32> {
    let has_project = display
        .project
        .as_deref()
        .is_some_and(|project| !project.is_empty());
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    let reserved = match (has_project, ordinal) {
        (true, Some(part)) => {
            (inputs.advance)(Role::Ordinal, &part.shaped(), inputs.text_size)
                + (inputs.advance)(Role::Ordinal, palace::SEPARATOR, inputs.text_size)
        }
        _ => 0.,
    };
    (reserved <= room).then(|| (room - reserved).max(0.))
}

/// Palace's host fit: the host is painted at the Atlas 47/13 scale, so it is
/// shaped at [`palace::host_size`] and elided to the Atlas 254 px maximum
/// width. The ordinal and the project/ordinal separator live on the lower line
/// and are budgeted by [`palace_project_room`].
pub(super) fn fit_palace(display: &mut Display, inputs: &Inputs<'_>) -> bool {
    let Some(index) = display.line.iter().position(|part| part.role == Role::Host) else {
        return true;
    };
    let size = palace::host_size(inputs.text_size);
    let room = palace::HOST_MAX_WIDTH;
    let shaped = |part: &Part| (inputs.advance)(Role::Host, &part.shaped(), size);
    if shaped(&display.line[index]) <= room {
        return true;
    }
    let sample = Part {
        role: Role::Host,
        text: "a".to_owned(),
    };
    let overhead = (inputs.advance)(Role::Host, &sample.shaped(), size)
        - (inputs.advance)(Role::Host, "a", size);
    let budget = (room - overhead).max(0.);
    let fitted = elide(&display.line[index].text, budget, inputs, Role::Host, size);
    if fitted.is_empty() {
        return false;
    }
    display.line[index].text = fitted;
    shaped(&display.line[index]) <= room
}

/// Interchange's oversized host fitted to the Atlas's 207 px maximum width and
/// the room the plate leaves, with the window's own shaping: its ordinal
/// stands apart at the far end and its code on the mono row, so only the
/// headline is elided here (Atlas `volumeArt` `ix = 5`, AX-02). A host that
/// cannot fit even elided folds the badge to its tab rather than dropping the
/// headline.
pub(super) fn fit_interchange(display: &mut Display, room: f32, inputs: &Inputs<'_>) -> bool {
    let size = interchange::host_size(inputs.text_size);
    let budget = room.min(interchange::HOST_MAX_WIDTH);
    let Some(index) = display.line.iter().position(|part| part.role == Role::Host) else {
        return true;
    };
    let shaped = |part: &Part| (inputs.advance)(Role::Host, &part.shaped(), size);
    if shaped(&display.line[index]) <= budget {
        return true;
    }
    let sample = Part {
        role: Role::Host,
        text: "a".to_owned(),
    };
    let overhead = (inputs.advance)(Role::Host, &sample.shaped(), size)
        - (inputs.advance)(Role::Host, "a", size);
    let fitted = elide(
        &display.line[index].text,
        (budget - overhead).max(0.),
        inputs,
        Role::Host,
        size,
    );
    if fitted.is_empty() {
        return false;
    }
    display.line[index].text = fitted;
    shaped(&display.line[index]) <= budget
}

/// International's oversized host fitted to `room` at [`international::host_size`]
/// with the window's own shaping: its ordinal lives on the dye block and its
/// code in the lower row, so only the headline is elided here (PRD §42,
/// AX-02). A host that cannot fit even elided folds the badge to its tab
/// rather than dropping the headline.
pub(super) fn fit_international(display: &mut Display, room: f32, inputs: &Inputs<'_>) -> bool {
    let size = international::host_size(inputs.text_size);
    let Some(index) = display.line.iter().position(|part| part.role == Role::Host) else {
        return true;
    };
    let shaped = |part: &Part| (inputs.advance)(Role::Host, &part.shaped(), size);
    if shaped(&display.line[index]) <= room {
        return true;
    }
    let sample = Part {
        role: Role::Host,
        text: "a".to_owned(),
    };
    let overhead = (inputs.advance)(Role::Host, &sample.shaped(), size)
        - (inputs.advance)(Role::Host, "a", size);
    let budget = (room - overhead).max(0.);
    let fitted = elide(&display.line[index].text, budget, inputs, Role::Host, size);
    if fitted.is_empty() {
        return false;
    }
    display.line[index].text = fitted;
    shaped(&display.line[index]) <= room
}
