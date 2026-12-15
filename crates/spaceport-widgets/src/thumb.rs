//! Where a thumb sits over the content it scrolls, and how far dragging it
//! scrolls: the same math along either axis, shared by a group's tab strip and
//! the Settings panes' scrollbars.

/// The narrowest the thumb draws, so a strip of many tabs keeps one to grab.
const MIN_THUMB: f32 = 24.;

/// Where a thumb sits over the content it scrolls. The math is the same along
/// either axis, so the settings window's vertical scrollbar and the tab strip's
/// horizontal one both use it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumb {
    pub left: f32,
    pub width: f32,
}

impl Thumb {
    /// The thumb for a strip `viewport` wide that scrolls `max` further,
    /// scrolled `scrolled` of the way; none when its tabs fit.
    pub fn of(viewport: f32, max: f32, scrolled: f32) -> Option<Self> {
        if viewport <= 0. || max < 0.5 {
            return None;
        }
        let width =
            (viewport * viewport / (viewport + max)).clamp(MIN_THUMB.min(viewport), viewport);
        let left = (scrolled / max).clamp(0., 1.) * (viewport - width);
        Some(Self { left, width })
    }

    /// How far a strip scrolls with this thumb moved to `left`.
    pub fn scrolled_at(self, viewport: f32, max: f32, left: f32) -> f32 {
        let travel = viewport - self.width;
        if travel <= 0. {
            return 0.;
        }
        (left / travel).clamp(0., 1.) * max
    }

    /// How far into the thumb the pointer at `pointer` takes hold of it, along
    /// a track starting at `track_start`: the host keeps it for the drag that
    /// follows, so the thumb does not jump under the pointer.
    pub fn grabbed_at(self, track_start: f32, pointer: f32) -> f32 {
        pointer - track_start - self.left
    }

    /// How far the content scrolls with this thumb dragged to `pointer`, along
    /// a `viewport` track starting at `track_start`, the pointer having taken
    /// hold of it `grab` in; clamped to the ends, so a pointer past either one
    /// scrolls to the end and no further.
    pub fn dragged_to(
        self,
        viewport: f32,
        max: f32,
        track_start: f32,
        pointer: f32,
        grab: f32,
    ) -> f32 {
        self.scrolled_at(viewport, max, pointer - track_start - grab)
    }
}

#[cfg(test)]
mod tests;
