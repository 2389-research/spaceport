//! A metric: a label, the number it counts and a detail line under it. A chat
//! card draws one for "Build time"; the Devices totals draw one per state.
//!
//! Every word, the size and weight each line draws in, the number's ink, the
//! space between the lines and how the detail takes a narrow width stay with
//! the caller, as do the mark beside the number and the cell around it. What
//! this module keeps is the arrangement both screens draw: the label, the
//! number beside its mark, then the detail.

use gpui::{prelude::*, *};

/// The space between a mark and the number it sits beside.
const MARK_GAP: f32 = 8.;

/// One line of a metric: its words, and the size, weight and ink it draws in.
#[derive(Clone, Copy)]
pub struct Part<'a> {
    pub color: u32,
    pub size: f32,
    pub text: &'a str,
    pub weight: FontWeight,
}

impl Part<'_> {
    /// The line as one text run, wrapping wherever its caller allows it.
    fn draw(self) -> Div {
        div()
            .text_size(px(self.size))
            .font_weight(self.weight)
            .text_color(rgb(self.color))
            .child(self.text.to_owned())
    }
}

/// The detail line, and what it does at a width too narrow for it: stop at the
/// edge with an ellipsis, or wrap onto more lines and grow the metric.
#[derive(Clone, Copy)]
pub enum Detail<'a> {
    Truncate(Part<'a>),
    Wrap(Part<'a>),
}

impl Detail<'_> {
    fn draw(self) -> Div {
        match self {
            Self::Truncate(part) => part.draw().truncate(),
            Self::Wrap(part) => part.draw(),
        }
    }
}

/// What one metric draws.
pub struct Metric<'a> {
    /// The line under the number; without one the metric ends at the number.
    pub detail: Option<Detail<'a>>,
    /// The space between the label, the number and the detail.
    pub gap: f32,
    pub label: Part<'a>,
    /// Drawn before the number and centered with it: the Devices totals' status
    /// dot, and nothing in a chat card.
    pub mark: Option<AnyElement>,
    pub value: Part<'a>,
}

/// Draws a metric's label, its number and its detail.
pub fn metric(parts: Metric<'_>) -> Div {
    let number = parts.value.draw();
    let line = match parts.mark {
        Some(mark) => div()
            .flex()
            .items_center()
            .gap(px(MARK_GAP))
            .child(mark)
            .child(number),
        None => number,
    };
    div()
        .flex()
        .flex_col()
        .gap(px(parts.gap))
        .child(parts.label.draw())
        .child(line)
        .when_some(parts.detail, |metric, detail| metric.child(detail.draw()))
}

#[cfg(test)]
mod tests;
