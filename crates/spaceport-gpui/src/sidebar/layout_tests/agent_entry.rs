// ABOUTME: Checks a clicked agent row against the saved Briefing entry choice.
// ABOUTME: Keeps this build's fallback on the pane and the open view untouched.
use super::*;
use crate::{NavigationTarget, state::ConnectionStatus};
use gpui::{Point, VisualTestContext};
use spaceport_settings::AgentEntry;

/// The window a person is in with `entry` saved: one connected host whose
/// agents panel lists the fixture's two agents and whose Briefing roster read
/// the same snapshot.
fn window_with(
    entry: AgentEntry,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> SpaceportWindow {
    crate::bind_keys(cx);
    let mut view = fixture_window(window, cx);
    let listing = snapshot(1);
    let Some(_observed) = view.endpoints[0].read_snapshot_for_test(listing.clone()) else {
        panic!("the endpoint's Briefing roster read the fixture snapshot");
    };
    view.live.snapshot = Some(Arc::new(listing));
    view.live.status = ConnectionStatus::Connected;
    view.config.agent_entry = entry;
    view
}

/// The centre of `selector`, after the frame that lays it out, so a click lands
/// on the row the person sees.
fn row(selector: &'static str, cx: &mut VisualTestContext) -> Point<Pixels> {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} not painted"))
        .center()
}

/// A Briefing choice opens the roster surface: the click selects the agent by
/// its stable key and covers the terminal with the reading, while queueing no
/// navigation, making no connection and reading no snapshot. The saved choice
/// stays what the person wrote.
#[gpui::test]
fn a_briefing_choice_opens_the_roster_surface(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, window, cx));
    cx.simulate_resize(size(px(800.), px(600.)));
    let (generation, listing, endpoint_listing) = view.read_with(cx, |view, _| {
        (
            view.endpoints[0].briefing_attachment().generation(),
            view.live.snapshot.clone(),
            view.endpoints[0].live().snapshot.clone(),
        )
    });

    let position = row("row-agent-p0", cx);
    cx.simulate_click(position, Modifiers::default());

    view.read_with(cx, |view, _| {
        assert!(
            view.briefing_surface.is_some(),
            "the selection opens the Briefing roster surface"
        );
        assert_eq!(
            view.pending_navigation, None,
            "opening Briefing queues no focus request"
        );
        assert_eq!(view.selected_endpoint, 0);
        assert_eq!(view.config.agent_entry, AgentEntry::Briefing);
        // No session was reconnected and no reading was taken to decide.
        assert_eq!(
            view.endpoints[0].briefing_attachment().generation(),
            generation
        );
        assert!(
            Arc::ptr_eq(
                &view.live.snapshot.clone().unwrap(),
                &listing.clone().unwrap()
            ),
            "the click read no new snapshot"
        );
        assert!(
            Arc::ptr_eq(
                &view.endpoints[0].live().snapshot.clone().unwrap(),
                &endpoint_listing.clone().unwrap()
            ),
            "the endpoint kept the snapshot it had already read"
        );
        assert_eq!(view.live.status, ConnectionStatus::Connected);
    });
}

/// The same click with the shipped choice opens that same pane, so turning the
/// choice on and off changes the next decision alone: the pane a row opens
/// stands either way, and nothing about the window's session differs.
#[gpui::test]
fn the_shipped_choice_opens_the_same_pane(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| window_with(AgentEntry::Existing, window, cx));
    cx.simulate_resize(size(px(800.), px(600.)));

    let position = row("row-agent-p0", cx);
    cx.simulate_click(position, Modifiers::default());

    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p0".into()))
        );
        assert_eq!(view.config.agent_entry, AgentEntry::Existing);
    });
}
