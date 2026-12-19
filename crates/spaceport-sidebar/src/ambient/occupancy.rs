//! What the sidebar's own parts fill, measured for the ambient layer: the panel
//! the layer paints into and the runs down it that headings, rows, the search
//! field, the split edge and the footers occupy. A study draws in the space
//! those runs leave, so it needs them as GPUI laid them out rather than as a
//! row count implies: a pinned host, a field in place of a heading and a footer
//! that appears move the gap without changing any count.
//!
//! The measurement follows the frame. The app opens a frame, each part that
//! paints reports the bounds it was laid out at, and the layer reads what the
//! frame before reported, because the layer is the panel's first child and is
//! laid out before the parts it watches. A panel nothing has measured yet has no
//! gap to draw in, which is why the layer shows its floor alone until the first
//! measurement arrives.
//!
//! The gap the layer last drew a study in is kept here beside the measurement:
//! the layer hands it back to the stage on the next frame, so a split that
//! changes which gap is largest does not move the figure while the runs it is
//! choosing between are within a couple of pixels of each other, and it hands it
//! back only while the rows still leave it their own clearance.

use super::stage;
use gpui::{Bounds, Pixels};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// The panel the ambient layer paints into, in window pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A panel's size and the runs of it the sidebar's parts occupy, in pixels from
/// the panel's top edge, sorted and merged. `lane` is the locked ambient lane's
/// run when the sidebar fixes one, which the layer draws in instead of the
/// roomiest run the parts leave.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Occupied {
    pub width: f32,
    pub height: f32,
    pub bands: Vec<(f32, f32)>,
    /// The locked ambient lane's `top..bottom`, in panel pixels, when one was
    /// measured on the frame the layer draws against.
    pub lane: Option<(f32, f32)>,
}

/// The sidebar's measurement, shared between the frame that lays it out and the
/// ambient layer drawn behind it. Every clone reads and writes the same
/// measurement.
#[derive(Clone, Debug, Default)]
pub struct Occupancy {
    panel: Rc<Cell<Option<Panel>>>,
    /// The runs this frame's parts reported, in window pixels.
    laying_out: Rc<RefCell<Vec<(f32, f32)>>>,
    /// The runs the frame before reported, waiting for the ambient layer.
    laid_out: Rc<RefCell<Vec<(f32, f32)>>>,
    /// The lane this frame's parts reported, in window pixels.
    laying_out_lane: Rc<Cell<Option<(f32, f32)>>>,
    /// The lane the frame before reported, waiting for the ambient layer.
    laid_out_lane: Rc<Cell<Option<(f32, f32)>>>,
    /// The gap the ambient layer last drew a study in, in panel pixels, kept
    /// while it is still in contention with the roomiest run the rows leave.
    retained: Rc<Cell<Option<(f32, f32)>>>,
}

impl Occupancy {
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a frame: what the frame before reported becomes what the ambient
    /// layer draws against, and this frame's report starts empty.
    pub fn begin(&self) {
        let mut laying_out = self.laying_out.borrow_mut();
        *self.laid_out.borrow_mut() = core::mem::take(&mut *laying_out);
        self.laid_out_lane.set(self.laying_out_lane.take());
    }

    /// Reports the panel the ambient layer paints into, in window pixels.
    pub fn see_panel(&self, bounds: Bounds<Pixels>) {
        self.panel.set(Some(Panel {
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        }));
    }

    /// Reports `bounds` as one run of the sidebar that paints here.
    pub fn see(&self, bounds: Bounds<Pixels>) {
        self.see_all(core::slice::from_ref(&bounds));
    }

    /// Reports each of `bounds` as a run of the sidebar that paints there: the
    /// children of a list report one run per row.
    fn see_all(&self, bounds: &[Bounds<Pixels>]) {
        let mut laying_out = self.laying_out.borrow_mut();
        laying_out.extend(
            bounds
                .iter()
                .map(|bounds| (f32::from(bounds.top()), f32::from(bounds.bottom()))),
        );
    }

    /// Reports each of `bounds` as occupied, cut to `within`, the part of the
    /// list they were laid out in that is on screen: a row scrolled past its
    /// list's edge is not painted, so it is not occupied either.
    pub fn see_within(&self, within: Bounds<Pixels>, bounds: &[Bounds<Pixels>]) {
        let (top, bottom) = (f32::from(within.top()), f32::from(within.bottom()));
        let mut laying_out = self.laying_out.borrow_mut();
        laying_out.extend(bounds.iter().map(|bounds| {
            (
                f32::from(bounds.top()).max(top),
                f32::from(bounds.bottom()).min(bottom),
            )
        }));
    }

    /// Reports `bounds` as the locked ambient lane the sidebar laid out, in
    /// window pixels: the layer draws the scene in that run rather than in the
    /// roomiest run the parts leave. It is not an occupied band, so a study does
    /// not treat the lane as a row.
    pub fn see_lane(&self, bounds: Bounds<Pixels>) {
        self.laying_out_lane
            .set(Some((f32::from(bounds.top()), f32::from(bounds.bottom()))));
    }

    /// The panel and the runs it occupied when the sidebar last laid out, in
    /// panel pixels, or `None` while the layer has not painted into a panel.
    pub fn occupied(&self) -> Option<Occupied> {
        let panel = self.panel.get()?;
        let runs: Vec<(f32, f32)> = self
            .laid_out
            .borrow()
            .iter()
            .map(|&(lo, hi)| (lo - panel.y, hi - panel.y))
            .collect();
        Some(Occupied {
            width: panel.width,
            height: panel.height,
            bands: merge(&runs, panel.height),
            lane: self
                .laid_out_lane
                .get()
                .map(|(lo, hi)| (lo - panel.y, hi - panel.y)),
        })
    }

    /// The gap the ambient layer last drew a study in, in panel pixels from the
    /// panel's top edge, or `None` before it has drawn one or while the rows no
    /// longer leave it the clearance `rows` gave it. The stage keeps a gap it is
    /// offered only while it is still in contention with the roomiest run, so a
    /// gap that was chosen while the rows were longer is not drawn in once they
    /// shrink, and the clearance here is what stops a row that moved into a held
    /// gap from being drawn over.
    pub(crate) fn retained_gap(&self, rows: &[(f32, f32)]) -> Option<(f32, f32)> {
        self.retained
            .get()
            .filter(|&(top, bottom)| stage::clears_rows(top, bottom, rows))
    }

    /// Remembers `gap`, in panel pixels from the panel's top edge, as the gap
    /// the ambient layer drew a study in: the stage holds it for the next frame
    /// while it stays in contention with the roomiest run and the rows still
    /// leave it [`retained_gap`](Self::retained_gap)'s clearance.
    pub(crate) fn retain_gap(&self, gap: (f32, f32)) {
        self.retained.set(Some(gap));
    }
}

/// The `runs` as sorted, merged intervals inside a panel `height` tall: what
/// falls outside the panel is cut, and runs that overlap or touch join, so no
/// part of the panel is named occupied twice.
fn merge(runs: &[(f32, f32)], height: f32) -> Vec<(f32, f32)> {
    let mut cut: Vec<(f32, f32)> = runs
        .iter()
        .map(|&(lo, hi)| (lo.max(0.), hi.min(height)))
        .filter(|(lo, hi)| hi > lo)
        .collect();
    cut.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f32, f32)> = Vec::with_capacity(cut.len());
    for (lo, hi) in cut {
        match merged.last_mut() {
            Some(last) if lo <= last.1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

#[cfg(test)]
mod tests;
