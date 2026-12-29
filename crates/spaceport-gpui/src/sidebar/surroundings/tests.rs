#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::{
    host_load::{Load, Memory},
    sidebar::layout_tests::{fixture_window, full_draw, run_frames, snapshot},
    state::ConnectionStatus,
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use spaceport_control_protocol::protocol::hosts::MemoryPressure;
use spaceport_remote::Host;
use spaceport_settings::Ambient;
use std::{prelude::v1::test, sync::Arc};

const START: u64 = 1_798_139_262_181;

/// A listing with one agent in `status`, the `sequence`th change.
fn listing(status: AgentStatus, sequence: u64) -> ClientShellSnapshot {
    let mut listing = snapshot(1);
    listing.revision = sequence;
    listing.agents.truncate(1);
    listing.agents[0].agent_status = status;
    listing.agents[0].state_change_seq = sequence;
    listing
}

/// What the scenes hear at `now` of the agent `last` lists.
fn heard(live: &LiveState, last: &ClientShellSnapshot, now: u64) -> Option<ambient::Turn> {
    turn(live, &last.agents[0], now)
}

#[test]
fn a_change_the_window_saw_names_the_state_before_it() {
    let mut live = LiveState::default();
    live.idle_tracker
        .observe(&listing(AgentStatus::Working, 1), START);
    let done = listing(AgentStatus::Done, 2);
    live.idle_tracker.observe(&done, START + 60_000);
    assert_eq!(
        heard(&live, &done, START + 61_500),
        Some(ambient::Turn {
            from: Some(AgentStatus::Working),
            age: 1.5
        })
    );
}

#[test]
fn an_agent_met_in_its_state_or_after_a_gap_did_not_just_change() {
    let mut live = LiveState::default();
    let working = listing(AgentStatus::Working, 1);
    live.idle_tracker.observe(&working, START);
    let met = heard(&live, &working, START + 1_000).unwrap();
    assert_eq!((met.from, met.age), (None, 1.));
    live.idle_tracker.interrupt();
    let done = listing(AgentStatus::Done, 2);
    live.idle_tracker.observe(&done, START + 5_000);
    assert_eq!(heard(&live, &done, START + 6_000).unwrap().from, None);
}

#[test]
fn a_state_renewed_is_no_change_of_state() {
    let mut live = LiveState::default();
    live.idle_tracker
        .observe(&listing(AgentStatus::Blocked, 1), START);
    let again = listing(AgentStatus::Blocked, 2);
    live.idle_tracker.observe(&again, START + 1_000);
    assert_eq!(heard(&live, &again, START + 2_000).unwrap().from, None);
}

#[test]
fn a_clock_set_back_and_an_unknown_agent_say_nothing() {
    let mut live = LiveState::default();
    let idle = listing(AgentStatus::Idle, 1);
    assert_eq!(heard(&live, &idle, START), None);
    live.idle_tracker.observe(&idle, START);
    assert_eq!(heard(&live, &idle, START - 1), None);
}

#[test]
fn strain_is_the_harder_pressed_of_processor_and_memory() {
    let strain = |cpu, memory| Load { cpu, memory }.strain();
    assert_eq!(strain(None, Memory::Unavailable), 0.);
    assert_eq!(strain(Some(12.), Memory::Percent(60.)), 0., "at rest");
    assert_eq!(strain(Some(60.), Memory::Unavailable), 0.5);
    assert_eq!(strain(Some(400.), Memory::Unavailable), 1.);
    assert_eq!(strain(Some(f32::NAN), Memory::Percent(f32::NAN)), 0.);
    assert_eq!(strain(Some(10.), Memory::Percent(89.)), 0.5);
    let pressed = |pressure| strain(None, Memory::Pressure(pressure));
    assert_eq!(pressed(MemoryPressure::Normal), 0.);
    assert_eq!(pressed(MemoryPressure::Warn), 0.5);
    assert_eq!(pressed(MemoryPressure::Critical), 1.);
}

#[test]
fn a_new_reading_is_followed_and_never_jumped_to() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut load = Swell::default();
    assert_eq!(load.toward(0.2, start), 0.2, "the first is shown at once");
    assert_eq!(load.toward(1., at(10_000)), 0.2);
    let half = load.toward(1., at(11_000));
    assert!((0.2..1.).contains(&half), "{half}");
    // Turning back part way starts from where it is.
    assert_eq!(load.toward(0., at(11_000)), half);
    assert!(load.toward(0., at(11_100)) < half);
    assert_eq!(load.toward(0., at(20_000)), 0.);
}

/// A window drawing `style` with one connected host.
fn window(
    style: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = style;
        view.live.snapshot = Some(Arc::new(snapshot(2)));
        view.live.status = ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    (panel, cx)
}

#[gpui::test]
fn the_busiest_machine_reaches_the_scenes(cx: &mut TestAppContext) {
    let (panel, cx) = window(Ambient::Xenotype, cx);
    panel.update(cx, |view, _| {
        let hosts = view.watched_hosts();
        assert!(hosts.contains(&Host::Local), "{hosts:?}");
        assert_eq!(view.ambient_fleet().load(), 0., "nothing was read");
        let busy = |cpu| Load {
            cpu: Some(cpu),
            memory: Memory::Unavailable,
        };
        view.host_load.seed(Host::Local, busy(60.));
        assert_eq!(view.ambient_fleet().load(), 0.5);
        // A machine the window no longer watches is not one of its own.
        view.host_load.seed(Host::Ssh("gone".into()), busy(100.));
        assert_eq!(view.ambient_fleet().load(), 0.5);
    });
}

#[gpui::test]
fn a_held_scene_draws_again_for_a_new_load_and_not_for_the_time(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = window(Ambient::Xenotype, cx);
    let renders = |cx: &mut VisualTestContext| {
        // Only what asked to be drawn again is: a full draw would count for all.
        run_frames(cx, 2, Duration::from_millis(20));
        panel.read_with(cx, |view, cx| view.ambient_view.read(cx).renders)
    };
    let see = |cx: &mut VisualTestContext| {
        panel.update(cx, |view, cx| view.see_ambient_fleet(cx));
    };
    let before = renders(cx);
    see(cx);
    assert_eq!(renders(cx), before, "nothing changed");
    panel.update(cx, |view, _| {
        let load = Load {
            cpu: Some(95.),
            memory: Memory::Unavailable,
        };
        view.host_load.seed(Host::Local, load);
    });
    see(cx);
    assert!(renders(cx) > before, "the load changed");
}
