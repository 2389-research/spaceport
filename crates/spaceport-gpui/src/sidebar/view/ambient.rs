//! The ambient scene in a view of its own.
//!
//! The scene's loop asks GPUI for a frame sixty times a second, and GPUI
//! re-renders the view drawing an animation on each one, along with every view
//! above it. Drawn inside the cached sidebar, that rebuilt every workspace and
//! agent row each tick, which with forty workspaces cost more than the scene
//! itself. So the scene draws here, in a view the window mounts beside the
//! sidebar's rows: a tick re-renders this view and the window over it, and the
//! rows view keeps its cache.
//!
//! The view fills the panel the rows sit in and lays the panel's own colour
//! before the scene, because the rows paint over it: a scene has to read as the
//! panel's light rather than as a picture on nothing. It takes no pointer
//! events and makes no accessibility node.

use crate::window::SpaceportWindow;
use gpui::{
    AnyElement, AnyView, Context, Empty, Entity, StyleRefinement, WeakEntity, Window, div,
    prelude::*,
};
use spaceport_sidebar::ambient;

pub(crate) struct AmbientView {
    window: WeakEntity<SpaceportWindow>,
    /// How many frames this view has drawn, for the re-render budget a scene
    /// with rows over it has to keep.
    #[cfg(test)]
    pub(crate) renders: usize,
}

impl AmbientView {
    pub(crate) fn new(window: WeakEntity<SpaceportWindow>) -> Self {
        Self {
            window,
            #[cfg(test)]
            renders: 0,
        }
    }
}

impl Render for AmbientView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        // A closed window leaves nothing to draw.
        self.window
            .update(cx, |view, _| {
                let theme = &view.theme;
                div()
                    .debug_selector(|| "sidebar-ambient-view".into())
                    .size_full()
                    // The fill the panel would paint had no scene been laid on
                    // it: the rows above this view are their own colour only.
                    .bg(view.fill().panel(theme.sidebar_background()))
                    .children(ambient::layer(
                        view.config.sidebar_style.ambient,
                        ambient::Ink::of(theme),
                        view.blocked_agents(),
                        &view.ambient_occupancy,
                    ))
                    .into_any_element()
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

/// The scene's view, laid over the panel `rows` fill: a cached view of its own,
/// so only a tick of the scene or a frame the rows rebuild draws it.
pub(crate) fn element(view: &Entity<AmbientView>) -> AnyElement {
    AnyView::from(view.clone())
        .cached(StyleRefinement::default().absolute().inset_0())
        .into_any_element()
}
