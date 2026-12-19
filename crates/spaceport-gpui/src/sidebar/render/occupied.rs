//! Reporting a sidebar part's bounds for the ambient layer behind the rows.
//!
//! The layer draws a study in the space the panel's headings, rows, field,
//! split edge and footers leave, so it has to know where those parts were laid
//! out. A part reports itself through [`occupied`], which draws it unchanged
//! and remembers the bounds GPUI gave it: a wrapper div would report its own
//! children and could move what it wrapped, and the parts here include an
//! absolutely placed row and a resize grip. The lane an owner locked reports
//! through the same element, as the run the figure takes whole rather than as a
//! band the rows paint over.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};
use spaceport_sidebar::ambient::Occupancy;

use crate::SpaceportWindow;

impl SpaceportWindow {
    /// `element`, laid out exactly as it would be alone, reported to this
    /// window's ambient layer as a run of the panel the sidebar fills.
    pub(super) fn occupied(&self, element: impl IntoElement) -> Measured {
        measured(element, &self.ambient_occupancy, Run::Band)
    }

    /// `element`, laid out exactly as it would be alone, reported to this
    /// window's ambient layer as the lane a locked ambient height is drawn in.
    pub(super) fn lane(&self, element: impl IntoElement) -> Measured {
        measured(element, &self.ambient_occupancy, Run::Lane)
    }
}

/// What a measured part reports itself as: a band the rows paint over, or the
/// lane a locked ambient height is drawn in.
#[derive(Clone, Copy)]
enum Run {
    Band,
    Lane,
}

/// `element`, laid out exactly as it would be alone, reported to `occupancy` as
/// a `run` of the panel.
fn measured(element: impl IntoElement, occupancy: &Occupancy, run: Run) -> Measured {
    Measured {
        inner: element.into_any_element(),
        occupancy: occupancy.clone(),
        run,
    }
}

/// An element that draws another and reports where it landed.
pub(super) struct Measured {
    inner: AnyElement,
    occupancy: Occupancy,
    run: Run,
}

impl Element for Measured {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        // Laid out as the element itself, so the bounds below are its own.
        (self.inner.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        match self.run {
            Run::Band => self.occupancy.see(bounds),
            Run::Lane => self.occupancy.see_lane(bounds),
        }
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}
