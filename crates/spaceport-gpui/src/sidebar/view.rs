// ABOUTME: Renders the sidebar with a cache for ordinary terminal redraws.
// ABOUTME: Rebuilds its subtree while accessibility needs nodes on every frame.
//! The sidebar as a cached child view.
//!
//! Terminal output redraws the window many times a second, and rebuilding and
//! laying out every workspace and agent row each time cost more than painting
//! the terminal. GPUI reuses a cached view's layout and paint until that view
//! is notified, so the window notifies this one whenever it is notified itself
//! (`SpaceportWindow::new` observes itself), and a surface-only update redraws the
//! window without notifying it (`SpaceportWindow::redraw_terminal`). Moving
//! marks, the status marks and the activity bar's busy pulse, draw in the
//! window's mark layer (`mark_layer`), so their frames do not invalidate it
//! either. The optional ambient scene behind the rows is the other exception:
//! it draws in a view of its own ([`ambient::AmbientView`]) beside this one, so
//! its sixty frames a second repaint a canvas and leave this cached view alone.
//!
//! The rows still come from `SpaceportWindow::render_sidebar`, so their listeners
//! and state stay where they were.

mod ambient;

pub(crate) use ambient::AmbientView;

use super::{SidebarMode, agents::Indicators};
use crate::direction::Logical;
use crate::window::SpaceportWindow;
use gpui::{
    AnyElement, AnyView, Empty, Entity, StyleRefinement, ViewElement, WeakEntity, Window, div,
    prelude::*, px,
};

pub(crate) struct SidebarView {
    window: WeakEntity<SpaceportWindow>,
    /// The scene's view, told to redraw whenever these rows are laid out
    /// again: a study draws in the gap the rows leave, so rows that moved
    /// move the figure with them.
    ambient: WeakEntity<AmbientView>,
    indicators: Indicators,
    #[cfg(test)]
    pub(crate) renders: usize,
}

impl SidebarView {
    pub(crate) fn new(
        window: WeakEntity<SpaceportWindow>,
        ambient: WeakEntity<AmbientView>,
        indicators: Indicators,
    ) -> Self {
        Self {
            window,
            ambient,
            indicators,
            #[cfg(test)]
            renders: 0,
        }
    }

    pub(crate) fn set_indicators(&mut self, indicators: Indicators, cx: &mut Context<Self>) {
        if self.indicators != indicators {
            self.indicators = indicators;
            cx.notify();
        }
    }

    /// Tells the scene's view to draw again, as these rows lay out: what the
    /// rows below report is where a study is cut, and a scene holding its
    /// first frame under reduced motion has no other frame to take.
    fn ambient_row_frame(&self, view: &SpaceportWindow, cx: &mut Context<SpaceportWindow>) {
        if view.ambient_layer_shown() {
            let _ = self.ambient.update(cx, |_, cx| cx.notify());
        }
    }
}

impl Render for SidebarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        #[cfg(feature = "integration-test")]
        {
            cx.default_global::<crate::performance::Counts>()
                .sidebar_renders += 1;
        }
        // Every moving mark is reserved again below.
        if let Some(marks) = crate::mark_layer::Marks::of(window, cx) {
            marks.forget(cx.entity_id());
        }
        // A closed window leaves nothing to draw.
        self.window
            .update(cx, |view, cx| {
                self.ambient_row_frame(view, cx);
                match view.sidebar_mode() {
                    _ if view.activity_bar_leads() => view
                        .render_activity(self.indicators, window, cx)
                        .into_any_element(),
                    SidebarMode::Rail => view
                        .render_rail(self.indicators, window, cx)
                        .into_any_element(),
                    _ => view
                        .render_sidebar(self.indicators, window, cx)
                        .into_any_element(),
                }
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

/// The sidebar in the window body, `width` wide as its mode lays it out. The
/// outer style repeats the sidebar's own root, which GPUI lays out without
/// rendering while the cache holds. GPUI does not replay accessibility nodes
/// from cached views, so active accessibility needs the actual subtree each frame.
pub(crate) fn element(
    view: &Entity<SidebarView>,
    width: f32,
    accessibility_active: bool,
) -> ViewElement<AnyView> {
    let view = AnyView::from(view.clone());
    if accessibility_active {
        return view.into_element();
    }
    view.cached(
        StyleRefinement::default()
            .w(px(width))
            .flex_none()
            .h_full()
            .min_h_0(),
    )
}

/// The sidebar's panel in the window body, `width` wide as its mode lays it
/// out: the rows and whatever else the sidebar draws, with the ambient scene
/// under them when `ambient` is given. The scene fills the panel from `inset`,
/// the panel's start corner, because the activity bar's icons and title take a
/// share of the column the scene does not lie under. The inset is the start's,
/// as the activity bar is laid out from the start: the scene sits below and to
/// the bar's right in a right-to-left language.
///
/// A panel with no scene is the element alone, as it has always been.
pub(crate) fn panel(
    rows: ViewElement<AnyView>,
    ambient: Option<&Entity<AmbientView>>,
    width: f32,
    inset: (f32, f32),
) -> AnyElement {
    let Some(ambient) = ambient else {
        return rows.into_any_element();
    };
    let (start, top) = inset;
    div()
        .debug_selector(|| "sidebar-panel".into())
        .relative()
        .flex_none()
        .w(px(width))
        .h_full()
        .min_h_0()
        .child(
            div()
                .absolute()
                .inset_s(px(start))
                .inset_e(px(0.))
                .top(px(top))
                .bottom_0()
                // Nothing of a scene reaches past the panel it lights.
                .overflow_hidden()
                .child(ambient::element(ambient)),
        )
        .child(rows)
        .into_any_element()
}

impl SpaceportWindow {
    /// Whether the sidebar column draws the rows panel: the expanded panel,
    /// alone or beside the activity bar. The rail, a hidden sidebar and an
    /// activity section are surfaces of their own, and no scene lies behind
    /// them.
    pub(crate) fn draws_sidebar_rows(&self) -> bool {
        self.activity_section().is_none() && matches!(self.sidebar_mode(), SidebarMode::Expanded)
    }

    /// Whether the ambient scene draws behind the sidebar's rows this frame:
    /// a style is on, and the column draws the panel it lies behind.
    pub(crate) fn ambient_layer_shown(&self) -> bool {
        spaceport_sidebar::ambient::draws(self.config.sidebar_style.ambient)
            && self.draws_sidebar_rows()
    }

    /// Where the scene's panel starts inside the sidebar column, from the
    /// column's start corner: the whole column, unless the activity bar leads
    /// it, where the bar's icons and the Workspaces title take the column's
    /// first `BAR_WIDTH` and `activity_title_height()` from the start.
    pub(crate) fn ambient_inset(&self) -> (f32, f32) {
        match self.activity_bar_leads() {
            true => (super::activity::BAR_WIDTH, self.activity_title_height()),
            false => (0., 0.),
        }
    }
}

#[cfg(test)]
mod tests;
