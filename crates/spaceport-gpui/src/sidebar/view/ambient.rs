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
//! panel's light rather than as a picture on nothing. It makes no accessibility
//! node. One style takes the pointer over the gap — the fleet garden: it is
//! handed a playfield of its own and the fleet the window's hosts report, so a
//! hover draws this view again, a click opens the row a creature stands for, and
//! a click in the gap nudges the creature under it or ripples where it landed.
//! The fleet weather is handed a press of its own as well: a press anywhere on
//! the panel ripples its field, with no hover and no hitbox. Every style is also
//! handed the gap as the ambient gallery's click target, so a click on the empty
//! space opens the gallery beside the sidebar. Flashover, Xenotype and the garden
//! can be thrown there too, and keep their motion here between frames.

use crate::{sidebar::surroundings::Swell, window::SpaceportWindow};
use gpui::{
    AnyElement, AnyView, App, Context, Empty, Entity, StyleRefinement, WeakEntity, Window, div,
    prelude::*,
};
use spaceport_sidebar::ambient;

pub(crate) struct AmbientView {
    window: WeakEntity<SpaceportWindow>,
    /// What the fleet garden keeps between frames: the pointer, its press and
    /// release edges, the click it is settling and the creatures the last frame
    /// drew. Built the first time a style that takes the pointer draws, and
    /// dropped when this view draws again under a style that does not, so only
    /// the garden holds any of it.
    playfield: Option<ambient::garden::Playfield>,
    /// The press the fleet weather takes anywhere on the panel: one ripple at a
    /// time, made while the weather draws and dropped when this view draws a
    /// style that does not take the pointer.
    ripple: Option<ambient::fleet::RippleField>,
    /// The motion a hand has given the scene, made while a style that can be thrown
    /// draws and dropped with it.
    momentum: Option<ambient::Momentum>,
    /// The gap box as the ambient gallery's click target, made once and shared
    /// into every frame's layer from then on. Every style draws it; a style
    /// with no gap box registers no listener.
    gap: Option<ambient::GapTarget>,
    /// The fleet the last frame drew from, so a fleet the window's hosts report
    /// differently knows whether the scene has anything new to show.
    drawn_fleet: Option<ambient::Fleet>,
    /// The machines' load as the scene shows it, on its way to the latest reading.
    load: Swell,
    /// How many frames this view has drawn, for the re-render budget a scene
    /// with rows over it has to keep.
    #[cfg(test)]
    pub(crate) renders: usize,
}

impl AmbientView {
    pub(crate) fn new(window: WeakEntity<SpaceportWindow>) -> Self {
        Self {
            window,
            playfield: None,
            ripple: None,
            momentum: None,
            gap: None,
            drawn_fleet: None,
            load: Swell::default(),
            #[cfg(test)]
            renders: 0,
        }
    }

    /// Draws again when `fleet` differs from the one the last frame drew: under
    /// reduced motion the scene holds its first frame and nothing else here
    /// would take a new one, so without this a creature whose row went away
    /// would keep sitting in the gap and a click on it would open a pane that is
    /// gone. The beacon's mark shares the hold, so a fleet whose blocked count
    /// moved lights or clears it the same way.
    pub(crate) fn see_fleet(&self, fleet: &ambient::Fleet, cx: &mut Context<Self>) {
        if self
            .drawn_fleet
            .as_ref()
            .is_some_and(|drawn| fleet.holds(drawn))
        {
            return;
        }
        cx.notify();
    }

    /// The creatures the garden's last frame drew, for a test that drives the
    /// pointer onto one.
    #[cfg(test)]
    pub(crate) fn garden_glyphs(&self) -> Vec<ambient::garden::Glyph> {
        self.playfield
            .as_ref()
            .map(|playfield| playfield.noted().to_vec())
            .unwrap_or_default()
    }

    /// The click the garden's playfield is still settling, for a test that
    /// clicks it: the creature it nudged or the place it rippled.
    #[cfg(test)]
    pub(crate) fn garden_touch(&self) -> Option<ambient::garden::Touch> {
        self.playfield
            .as_ref()
            .and_then(ambient::garden::Playfield::touch)
    }

    /// Where the playfield's press landed, in panel pixels, for a test that
    /// drives the pointer onto the garden and onto a row beside it.
    #[cfg(test)]
    pub(crate) fn garden_press(&self) -> Option<(f32, f32)> {
        self.playfield
            .as_ref()
            .and_then(ambient::garden::Playfield::pressed_at)
    }

    /// Where the playfield's last release landed, in panel pixels.
    #[cfg(test)]
    pub(crate) fn garden_release(&self) -> Option<(f32, f32)> {
        self.playfield
            .as_ref()
            .and_then(ambient::garden::Playfield::released_at)
    }

    /// The ripple the fleet weather is still settling, for a test that presses
    /// the panel: where it landed and the loop's second it did.
    #[cfg(test)]
    pub(crate) fn weather_ripple(&self) -> Option<ambient::fleet::Ripple> {
        self.ripple
            .as_ref()
            .and_then(ambient::fleet::RippleField::ripple)
    }

    /// The motion a hand has given the scene, for a test or a native run that
    /// throws it.
    #[cfg(any(test, feature = "integration-test"))]
    pub(crate) fn thrown(&self) -> Option<ambient::Momentum> {
        self.momentum.clone()
    }

    /// The cursor the gap offered the window on the last painted frame, for a
    /// test that drives the pointer onto the gap and onto a row beside it.
    #[cfg(test)]
    pub(crate) fn gap_cursor(&self) -> Option<gpui::CursorStyle> {
        self.gap.as_ref().and_then(ambient::GapTarget::cursor)
    }

    /// Whether the gap target still records a pointer inside its box, for a
    /// test that removes the box while the pointer rests on it.
    #[cfg(test)]
    pub(crate) fn gap_hovered(&self) -> bool {
        self.gap.as_ref().is_some_and(ambient::GapTarget::hovered)
    }

    /// Clears the pointer the gap target last recorded, for a window whose
    /// scene is not mounted this frame: no gap box is drawn to see the pointer
    /// leave, so a hover from before must not linger.
    pub(crate) fn gap_idle(&self) {
        if let Some(gap) = &self.gap {
            gap.idle();
        }
        if let Some(momentum) = &self.momentum {
            momentum.idle();
        }
    }

    /// The sidebar's free region as the ambient gallery's click target, made
    /// once and shared into every frame's layer from then on. A hover draws
    /// this view again so the pointer affordance follows the pointer, a click
    /// opens the gallery beside the sidebar, and an open menu or gallery keeps
    /// the press for itself.
    fn gap_target(&mut self, cx: &mut Context<Self>) -> ambient::GapTarget {
        if let Some(gap) = &self.gap {
            return gap.clone();
        }
        let me = cx.entity().downgrade();
        let opener = self.window.clone();
        let cover = self.window.clone();
        let gap = ambient::GapTarget::new(
            move |cx: &mut App| {
                let _ = me.update(cx, |_, cx| cx.notify());
            },
            move |window: &mut Window, cx: &mut App| {
                let _ = opener.update(cx, |view, cx| view.open_ambient_picker(window, cx));
            },
            move |cx: &mut App| {
                cover
                    .read_with(cx, |view, _| view.menu.page.is_some())
                    .unwrap_or(true)
            },
        );
        self.gap = Some(gap.clone());
        gap
    }

    /// The playfield the garden takes the pointer with, made once and shared
    /// into every frame's animation from then on. It reports through this view,
    /// which draws again when the pointer comes to another creature or leaves
    /// one, and through the window, whose row selection a click on a creature
    /// takes.
    fn playfield(&mut self, cx: &mut Context<Self>) -> ambient::garden::Playfield {
        if let Some(playfield) = &self.playfield {
            return playfield.clone();
        }
        let me = cx.entity().downgrade();
        let host = self.window.clone();
        let playfield = ambient::garden::Playfield::new(
            move |cx: &mut App| {
                let _ = me.update(cx, |_, cx| cx.notify());
            },
            move |endpoint: &str, pane: &str, window: &mut Window, cx: &mut App| {
                let _ = host.update(cx, |view, cx| {
                    view.visit_agent(endpoint, pane, window, cx);
                });
            },
        );
        self.playfield = Some(playfield.clone());
        playfield
    }

    /// The motion the scene keeps between frames, kept while the style and the
    /// motion setting stay as they are.
    fn momentum(&mut self, reduced: bool, cx: &mut Context<Self>) -> Option<ambient::Momentum> {
        let kind = self
            .window
            .read_with(cx, |view, _| view.config.sidebar_style.ambient)
            .ok()
            .and_then(ambient::momentum::Kind::of);
        self.momentum = kind.map(|kind| match self.momentum.take() {
            Some(momentum) if momentum.suits(kind, reduced) => momentum,
            _ => {
                let me = cx.entity().downgrade();
                ambient::Momentum::new(kind, reduced, move |cx: &mut App| {
                    let _ = me.update(cx, |_, cx| cx.notify());
                })
            }
        });
        self.momentum.clone()
    }

    /// The press the fleet weather keeps between frames, made once and shared
    /// into the layer's pointer watch from then on.
    fn ripple_field(&mut self) -> ambient::fleet::RippleField {
        self.ripple
            .get_or_insert_with(ambient::fleet::RippleField::new)
            .clone()
    }
}

impl Render for AmbientView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        // A style that takes the pointer is given a playfield for it; every
        // other style, and a closed window, is handed none, and a playfield a
        // style before it kept is dropped so the scene that replaces the garden
        // holds no creature.
        let pointer_style = self
            .window
            .read_with(cx, |view, _| {
                ambient::garden::draws(view.config.sidebar_style.ambient)
            })
            .unwrap_or(false);
        if !pointer_style {
            self.playfield = None;
        }
        let playfield = pointer_style.then(|| self.playfield(cx));
        // The fleet weather is the one scene a press anywhere on the panel
        // ripples, and no other style keeps a press across its frames.
        let tap_style = self
            .window
            .read_with(cx, |view, _| {
                ambient::fleet::draws(view.config.sidebar_style.ambient)
            })
            .unwrap_or(false);
        // Under Reduce Motion GPUI holds the loop at its first second (delta
        // 0), so a press would never age: the weather takes no ripple then at
        // all and a press draws the held frame, as the un-pressed one does.
        let reduced = cx.reduce_motion();
        if !tap_style || reduced {
            self.ripple = None;
        }
        let ripple = (tap_style && !reduced).then(|| self.ripple_field());
        let pointer = ambient::Pointer {
            playfield,
            ripple,
            momentum: self.momentum(reduced, cx),
            gap: Some(self.gap_target(cx)),
        };
        let fleet = self
            .window
            .read_with(cx, |view, _| view.ambient_fleet())
            .unwrap_or_default();
        // What `see_fleet` compares the fleet the window reports next against.
        self.drawn_fleet = Some(fleet.clone());
        let fleet = if reduced {
            fleet.at_rest()
        } else {
            let load = self.load.toward(fleet.load(), crate::motion::now());
            fleet.under(load)
        };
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
                        view.config.sidebar_style.ambient_ornaments,
                        view.ambient_ink(),
                        fleet,
                        &view.ambient_occupancy,
                        pointer,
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
