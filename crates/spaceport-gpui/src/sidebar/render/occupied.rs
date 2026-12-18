//! Reporting a sidebar part's bounds for the ambient layer behind the rows.
//!
//! The layer draws a study in the space the panel's headings, rows, field,
//! split edge and footers leave, so it has to know where those parts were laid
//! out. A part reports itself through [`occupied`], which draws it unchanged
//! and remembers the bounds GPUI gave it: a wrapper div would report its own
//! children and could move what it wrapped, and the parts here include an
//! absolutely placed row and a resize grip.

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
        measured(element, &self.ambient_occupancy, Reported::Run)
    }

    /// `element`, laid out exactly as it would be alone, reported to this
    /// window's ambient layer as the locked ambient lane it draws in rather
    /// than as an occupied run.
    pub(super) fn measured_lane(&self, element: impl IntoElement) -> Measured {
        measured(element, &self.ambient_occupancy, Reported::Lane)
    }
}

/// What a reported element says about itself: an occupied run the scene keeps
/// clear, or the locked lane the scene draws in.
#[derive(Clone, Copy)]
enum Reported {
    Run,
    Lane,
}

/// `element`, laid out exactly as it would be alone, reported to `occupancy` as
/// a run of the panel its rows fill, or as the lane the scene draws in.
fn measured(element: impl IntoElement, occupancy: &Occupancy, reported: Reported) -> Measured {
    Measured {
        inner: element.into_any_element(),
        occupancy: occupancy.clone(),
        reported,
    }
}

/// An element that draws another and reports where it landed.
pub(super) struct Measured {
    inner: AnyElement,
    occupancy: Occupancy,
    reported: Reported,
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
        match self.reported {
            Reported::Run => self.occupancy.see(bounds),
            Reported::Lane => self.occupancy.see_lane(bounds),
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
