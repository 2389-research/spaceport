//! The About box's own state: one session an open, the stops its keyboard
//! walks, and the order its Escape stack unwinds in. Read here without a
//! window, because none of it needs one.

use super::*;
use crate::about::Scene;
use crate::about::demos::Demo;
use crate::about::session::{AboutSession, Control, Copy, Field, Route};

/// The session one ordinary open starts with.
fn open() -> AboutSession {
    AboutSession::open(false, Demo::Starfield, Field::Ok, false)
}

/// Two opens of the box never share a token, even on the same scene: late work
/// from an earlier open can tell it outlived its document.
#[test]
fn every_open_takes_a_fresh_token() {
    let first = open();
    let second = open();
    assert_ne!(first.token(), second.token());
    assert_ne!(AboutSession::default().token(), first.token());
    // The token is the session's own; nothing else it holds is shared.
    assert_eq!(first.scene, second.scene);
}

/// Every control acts in a box whose reader has asked for sound and whose
/// process may play it: the arrows and the picker choose the scene the live stage
/// draws, motion pauses it, the options and the expansion are the page's own
/// surfaces, Music is the consent to the score and the volume row sets its level.
/// The two that need a song to act say so where there is none, and a process that
/// may play no sound at all is the case where the Music toggle says so too.
#[test]
fn the_controls_act_where_the_box_can_honour_them() {
    let mut session = open();
    let offered = |session: &AboutSession| {
        Control::ALL
            .into_iter()
            .filter(|control| control.enabled(session))
            .collect::<Vec<_>>()
    };
    // A box that opened silent has no level to set.
    assert_eq!(
        offered(&session),
        Control::ALL
            .into_iter()
            .filter(|control| *control != Control::Volume)
            .collect::<Vec<_>>()
    );
    assert!(!Control::Volume.enabled(&session));
    // With the reader's consent every control acts, the volume row included.
    session.start_music();
    assert_eq!(offered(&session), Control::ALL);
    assert!(!Control::Music.enabled(&mute(session.clone())));
}

/// The same session in a process that may play no sound at all.
fn mute(mut session: AboutSession) -> AboutSession {
    session.sound = false;
    session
}

/// Tab walks the stops a still can honour, in document order, and wraps; with
/// the stage expanded the document is out of reach, so only what stays on
/// screen keeps a stop.
#[test]
fn tab_walks_the_stops_the_document_offers() {
    let mut session = open();
    session.start_music();
    let mut walked = Vec::new();
    for _ in 0..Field::ALL.len() {
        session.focused = session.step(false);
        walked.push(session.focused);
    }
    // From OK, a full turn of Tab visits every stop in document order.
    assert_eq!(walked, Field::ALL);
    // Backwards is the same ring the other way: from the stop Tab left it on,
    // a full turn of Shift-Tab arrives at the same place.
    let at = session.focused;
    for _ in 0..Field::ALL.len() {
        session.focused = session.step(true);
    }
    assert_eq!(session.focused, at);

    // A box with the music off has no level to set, so its volume row keeps no
    // stop: a stop that does nothing is a stop that lies.
    session.stop_music(None);
    session.focused = Field::Music;
    assert_eq!(session.step(false), Field::Copy);

    session.focused = Field::Expand;
    session.toggle_expanded();
    let mut expanded = Vec::new();
    for _ in 0..3 {
        session.focused = session.step(false);
        expanded.push(session.focused);
    }
    assert_eq!(expanded, [Field::Ok, Field::Options, Field::Expand]);
}

/// Escape unwinds the page's own surfaces in the reference's order, and only
/// then belongs to the box: whatever is over the artwork first, then the
/// expansion, then the close.
#[test]
fn escape_unwinds_the_surface_then_the_expansion() {
    let mut session = open();
    session.toggle_options();
    assert!(session.escape(), "the options are the first surface");
    assert!(!session.options);
    assert!(!session.escape(), "nothing else was open");

    session.toggle_picker();
    assert!(session.escape(), "the scene menu is a surface too");
    assert!(!session.picker);

    session.toggle_expanded();
    assert!(session.expanded);
    assert!(session.escape());
    assert!(!session.expanded);
    assert!(!session.escape(), "the box itself is the chrome's to close");
}

/// One surface over the artwork at a time: opening either dismisses the other,
/// and expanding the stage dismisses both.
#[test]
fn one_surface_at_a_time_stands_over_the_artwork() {
    let mut session = open();
    session.toggle_options();
    session.toggle_picker();
    assert!(session.picker && !session.options);
    session.toggle_options();
    assert!(session.options && !session.picker);
    session.toggle_picker();
    session.toggle_expanded();
    assert!(session.expanded && !session.options && !session.picker);
}

/// The digits name the scenes the way the picker numbers them, and 0 is the
/// tenth: the whole catalog is reachable without a tenth key.
#[test]
fn the_digits_choose_the_scenes_the_picker_lists() {
    let mut session = open();
    assert_eq!(session.scene, Scene::ALL[0]);
    // From the second scene on, in the order the menu lists them, with 0 for
    // the tenth.
    for (at, scene) in Scene::ALL.iter().enumerate().skip(1) {
        let number = ((at + 1) % 10) as u8;
        assert!(session.choose(number), "{number} chose nothing");
        assert_eq!(session.scene, *scene, "{number}");
    }
    // The current scene's own digit is the reference's no-op.
    assert!(!session.choose(0));
    assert_eq!(session.scene, Scene::ALL[Scene::ALL.len() - 1]);
}

/// A refused copy marks the version rather than pretending it was written.
#[test]
fn a_refused_copy_marks_the_version() {
    let mut session = open();
    assert_eq!(session.copy, Copy::Idle);
    assert_eq!(session.copy("1.0.0", |_| true), Copy::Copied);
    assert_eq!(session.copy, Copy::Copied);
    assert_eq!(session.copy("1.0.0", |_| false), Copy::Failed);
    assert_eq!(session.copy, Copy::Failed);
    // The version handed over is the version shown.
    let mut written = None;
    session.copy("9.9.9", |version| {
        written = Some(version.to_owned());
        true
    });
    assert_eq!(written.as_deref(), Some("9.9.9"));
}

/// The picker names the scene with its slot, its name and the tempo of its
/// score; the whole of that is what it announces, and the two shorter forms a
/// narrow row draws keep the slot.
#[test]
fn the_picker_names_the_scene() {
    let session = open();
    let label = session.scene_label();
    assert!(label.contains("01"), "{label}");
    assert!(label.contains(Scene::OuterTrack.name()), "{label}");
    assert!(label.contains("116"), "{label}");
    let without_tempo = session.scene_label_without_tempo();
    assert!(
        without_tempo.contains(Scene::OuterTrack.name()),
        "{without_tempo}"
    );
    assert!(!without_tempo.contains("116"), "{without_tempo}");
    let slot = session.slot_label();
    assert!(slot.contains("01") && slot.contains("10"), "{slot}");
    assert!(!slot.contains(Scene::OuterTrack.name()), "{slot}");
}

/// The development switch picks the animated overlay and nothing else does: the
/// ordinary open is the 1.0 route.
#[test]
fn the_development_switch_picks_the_legacy_route() {
    assert_eq!(
        AboutSession::open(true, Demo::Plasma, Field::Ok, false).route,
        Route::Legacy
    );
    assert_eq!(open().route, Route::Document);
}

/// The clocks, run forward by a frame of the box's own tick.
fn ran(session: &mut AboutSession, seconds: f64) -> bool {
    let token = session.token();
    session.tick(token, seconds, None, false)
}

/// A selection is a new picture: both clocks start from zero. Selecting the
/// scene already on the stage is a no-op, so pressing its own number never
/// restarts it, and the reader's pause, treatment and palette survive either
/// way.
#[test]
fn a_selection_restarts_both_clocks_and_the_current_scene_does_nothing() {
    let mut session = open();
    session.music_off = false;
    assert!(ran(&mut session, 1.5));
    assert_eq!(session.scene_time.seconds(), 1.5);
    assert_eq!(session.module_time.seconds(), 1.5);
    session.paused = true;
    session.style = Style::Pixel;

    assert!(session.select(Scene::BurnRate));
    assert_eq!(session.scene, Scene::BurnRate);
    assert_eq!(session.scene_time.seconds(), 0.);
    assert_eq!(session.module_time.seconds(), 0.);
    assert!(session.paused, "a pause is the reader's, not the scene's");
    assert_eq!(session.style, Style::Pixel);

    assert!(ran(&mut session, 2.));
    let held = (session.scene_time, session.module_time);
    assert!(!session.select(Scene::BurnRate), "the current scene again");
    assert_eq!((session.scene_time, session.module_time), held);
}

/// V and H are the picture's presentation, not its clock: swapping the
/// treatment keeps the instant, and hiding the lettering changes nothing but
/// the lettering.
#[test]
fn the_treatment_and_the_lettering_keep_the_instant() {
    let mut session = open();
    assert!(ran(&mut session, 2.25));
    let held = (session.scene_time, session.module_time);
    session.style = Style::Vector;
    session.toggle_style();
    assert_eq!(session.style, Style::Pixel);
    assert_eq!((session.scene_time, session.module_time), held);
    assert!(session.lettering);
    session.toggle_lettering();
    assert!(!session.lettering);
    assert_eq!(session.style, Style::Pixel, "H kept the treatment");
    assert_eq!((session.scene_time, session.module_time), held);
    assert!(!session.paused, "H kept the motion");
    session.toggle_lettering();
    assert!(session.lettering);
}

/// Space stops the drawing's motion and nothing else: the scene clock holds
/// while the module clock keeps the song's place, so music that is already
/// playing carries on through a motion pause.
#[test]
fn motion_pauses_the_scene_clock_and_leaves_the_module_running() {
    let mut session = open();
    session.music_off = false;
    session.toggle_motion();
    assert!(session.paused);
    assert!(ran(&mut session, 1.));
    assert_eq!(session.scene_time.seconds(), 0., "the drawing moved");
    assert_eq!(session.module_time.seconds(), 1., "the song stopped");
    // With the music off there is no playhead to keep: nothing moves at all.
    session.music_off = true;
    let held = (session.scene_time, session.module_time);
    assert!(
        !ran(&mut session, 1.),
        "a paused, silent box asked for a frame"
    );
    assert_eq!((session.scene_time, session.module_time), held);
    session.toggle_motion();
    assert!(ran(&mut session, 1.));
    assert_eq!(session.scene_time.seconds(), 1.);
}

/// Hide and show suspend both clocks, and only the open that asked resumes
/// them: a tick or a show left over from a box that has closed moves nothing.
/// A box whose reader paused stays paused across the suspension.
#[test]
fn hiding_suspends_both_clocks_and_only_the_same_open_resumes_them() {
    let mut session = open();
    session.music_off = false;
    assert!(ran(&mut session, 1.));
    session.hide();
    assert!(!ran(&mut session, 1.), "a hidden box ran its clocks");
    assert_eq!(session.scene_time.seconds(), 1.);
    assert_eq!(session.module_time.seconds(), 1.);

    let stale = session.token();
    let reopened = AboutSession::default();
    assert_ne!(
        reopened.token(),
        stale,
        "the open that closed is not this one"
    );
    assert!(!session.show(reopened.token()), "another open's show");
    assert!(!ran(&mut session, 1.), "a refused show left the box hidden");
    assert!(session.show(stale));
    assert!(ran(&mut session, 1.));
    assert_eq!(session.scene_time.seconds(), 2.);

    // The reader's pause survives the suspension, so showing the box again
    // resumes only what the same open still asks for: the drawing stays where
    // the reader paused it, and with the music off nothing moves at all.
    session.toggle_motion();
    session.music_off = true;
    session.hide();
    session.show(stale);
    assert!(!ran(&mut session, 1.), "a paused box resumed on its own");
}

/// Expanding the stage keeps the clocks and the reading place, and gives back
/// the stop the document held: nothing the reader had is lost to a look closer
/// at the artwork.
#[test]
fn an_expansion_keeps_the_clocks_the_place_and_the_stop() {
    let mut session = open();
    assert!(ran(&mut session, 2.));
    let held = (session.scene_time, session.module_time);
    session.reading.set_offset(point(px(0.), px(-30.)));
    let place = session.reading.offset();
    session.focused = Field::Repository;
    session.toggle_expanded();
    assert!(session.expanded);
    assert_eq!(
        session.focused,
        Field::Expand,
        "the document left the panel"
    );
    assert_eq!(
        (session.scene_time, session.module_time),
        held,
        "expanding cost a phase"
    );
    assert_eq!(session.reading.offset(), place, "expanding lost the place");
    session.toggle_expanded();
    assert!(!session.expanded);
    assert_eq!(session.focused, Field::Repository, "the stop came back");
    assert_eq!((session.scene_time, session.module_time), held);
    assert_eq!(session.reading.offset(), place);
}

/// The box opens on one scene and stays on it: a tick, a treatment, the options
/// or an expansion never picks again, so nothing rotates on its own. Which scene
/// an open starts on is [`crate::about::pick`]'s, and lands with the live stage.
#[test]
fn the_box_keeps_the_scene_it_opened_on() {
    let mut session = open();
    assert_eq!(session.scene, Scene::OuterTrack);
    for seconds in [0.5, 0.5, 2.] {
        assert!(ran(&mut session, seconds));
    }
    session.toggle_style();
    session.toggle_lettering();
    session.toggle_options();
    session.toggle_motion();
    session.toggle_expanded();
    assert_eq!(session.scene, Scene::OuterTrack);
    assert_eq!(AboutSession::default().scene, Scene::OuterTrack);
}

/// The sound is where the picture is while a song plays: the box reads the
/// seconds the device has presented rather than counting frames of its own, so
/// the two are one phase however many times the score has looped. A motion pause
/// freezes the picture and not the song, and turning the music off keeps the
/// phase the reader was looking at instead of jumping back to it.
#[test]
fn a_song_is_the_clock_and_a_pause_holds_the_picture() {
    let mut session = open();
    session.start_music();
    assert!(!session.music_off);
    let token = session.token();
    // The device has presented 40.25 seconds of a score that loops every 33.1.
    assert!(session.tick(token, 0.5, Some(40.25), false));
    assert_eq!(session.scene_time.seconds(), 40.25);
    assert_eq!(session.module_time.seconds(), 40.25);

    // A pause holds every pixel while the song plays on.
    session.toggle_motion();
    assert!(
        session.tick(token, 0.5, Some(41.), false),
        "the song stopped"
    );
    assert_eq!(session.scene_time.seconds(), 40.25, "a pause moved");
    assert_eq!(session.module_time.seconds(), 41.);

    // Resuming plays against the audio position, not the frozen frame.
    session.toggle_motion();
    assert!(session.tick(token, 0.5, Some(41.5), false));
    assert_eq!(session.scene_time.seconds(), 41.5);

    // Music off rebases the visual clock at the phase it is showing, and the box
    // counts its own frames from there.
    session.stop_music(Some(41.5));
    assert!(session.tick(token, 1., None, false));
    assert_eq!(session.scene_time.seconds(), 42.5);
}

/// A box that may play no sound keeps its Music control out of the keyboard's
/// walk, so Tab never stops on a control that cannot act.
#[test]
fn a_box_that_may_not_play_keeps_no_music_stop() {
    let mut session = open();
    session.focused = Field::Expand;
    assert_eq!(session.step(false), Field::Music, "Music keeps its stop");
    session.focused = Field::Music;
    assert_eq!(session.step(true), Field::Expand);
    session.sound = false;
    session.focused = Field::Expand;
    assert_eq!(session.step(false), Field::Copy, "a silent box skips Music");
    assert_eq!(session.step(true), Field::Options);
}

/// Under QA slow motion the picture runs on the scaled motion clock while the
/// sound keeps its own speed, so the two diverge until slow mode exits.
#[test]
fn slow_motion_scales_the_picture_and_not_the_song() {
    let mut session = open();
    session.start_music();
    let token = session.token();
    assert!(session.tick(token, 0.5, Some(40.25), true));
    assert_eq!(session.module_time.seconds(), 40.25, "the song slowed down");
    assert_eq!(
        session.scene_time.seconds(),
        0.5,
        "the picture followed the song instead of the scaled clock"
    );
    assert!(session.tick(token, 0.25, Some(40.5), true));
    assert_eq!(session.scene_time.seconds(), 0.75);
    assert_eq!(session.module_time.seconds(), 40.5);
}

/// A stop the reader chose is not news: a device fault arriving after they
/// turned the music off leaves no notice in the footer, while a fault during
/// play is still reported.
#[test]
fn a_fault_after_the_music_was_turned_off_is_no_notice() {
    let mut chosen = open();
    chosen.start_music();
    chosen.stop_music(None);
    chosen.music_stopped(crate::about::session::Stopped::Device, None);
    assert!(
        chosen.stopped.is_none(),
        "a stop the reader chose was reported as a fault"
    );

    let mut playing = open();
    playing.start_music();
    playing.music_stopped(crate::about::session::Stopped::Device, None);
    assert_eq!(
        playing.stopped,
        Some(crate::about::session::Stopped::Device)
    );
}

/// The host's reduced motion is the box's still: a box opened under it starts on
/// a composed still — the scene clock at zero and nothing to draw again — while
/// the score stays the reader's to ask for, and its playhead is not the picture's.
#[test]
fn reduced_motion_opens_on_a_composed_still_and_leaves_the_song_alone() {
    let mut still = AboutSession::open(false, Demo::Starfield, Field::Ok, true);
    assert!(
        still.still(),
        "a box opened under reduced motion is a still"
    );
    assert!(
        !still.paused,
        "the host's reduced motion is not the reader's pause"
    );
    // Silently, nothing runs at all: the picture is the frame it opened on.
    assert!(!ran(&mut still, 1.), "a still ran its scene clock");
    assert_eq!(still.scene_time.seconds(), 0.);
    assert!(!still.asks_for_picture(false, false));
    // The score may still play under a still picture, and it keeps its own
    // place while the frame holds.
    still.music_off = false;
    assert!(ran(&mut still, 1.), "the song stopped under a still");
    assert_eq!(still.scene_time.seconds(), 0., "a still moved the picture");
    assert_eq!(still.module_time.seconds(), 1.);
    assert!(
        !still.asks_for_picture(true, false),
        "a still painted again for its song"
    );
}

/// Reduced motion turned on during playback freezes where the picture is, and
/// turned off again it resumes from that frame rather than jumping to where the
/// clock would have been: one path in, one path out, and the reader's own pause
/// still holds through either.
#[test]
fn reduced_motion_freezes_mid_playback_and_resumes_from_the_frame_it_held() {
    let mut session = open();
    assert!(ran(&mut session, 2.));
    assert_eq!(session.scene_time.seconds(), 2.);
    // The host turns it on: the clock holds where the reader was looking.
    session.reduce_motion(true);
    assert!(!ran(&mut session, 3.), "the still ran its clock");
    assert_eq!(session.scene_time.seconds(), 2.);
    // And off again: one frame's worth from the held frame, not the three
    // seconds the still took.
    session.reduce_motion(false);
    assert!(ran(&mut session, 0.5));
    assert_eq!(session.scene_time.seconds(), 2.5);
    // A reader's pause under the still survives it: the drawing stays where they
    // left it once the host stops asking.
    session.reduce_motion(true);
    session.toggle_motion();
    session.reduce_motion(false);
    assert!(
        !ran(&mut session, 1.),
        "a pause lifted with the host's still"
    );
    assert_eq!(session.scene_time.seconds(), 2.5);
}

/// A song that stops by itself under a reduced still does not jump the picture
/// to the playhead: the still holds the frame the reader was looking at, as the
/// reader's own pause already did.
#[test]
fn a_stop_under_a_reduced_still_keeps_the_frame_it_held() {
    let mut session = open();
    session.start_music();
    let token = session.token();
    assert!(session.tick(token, 2., Some(40.), false));
    assert_eq!(session.scene_time.seconds(), 40.);
    session.reduce_motion(true);
    // The sound stops by itself while the host asks for a still.
    session.music_stopped(crate::about::session::Stopped::Device, Some(41.5));
    assert_eq!(
        session.scene_time.seconds(),
        40.,
        "a stop under a still jumped the picture to the playhead"
    );
}

/// The stage asks for a picture when its look or its box moved, and otherwise
/// only when the scene clock ran: a still — the reader's pause, or the host's
/// reduced motion — never asks for one because a song is playing beside it.
#[test]
fn a_still_asks_for_a_picture_only_when_its_look_or_box_moves() {
    let mut session = open();
    assert!(session.asks_for_picture(true, false), "a running scene");
    assert!(session.asks_for_picture(false, true), "a moved look");
    assert!(session.asks_for_picture(true, true));
    assert!(
        !session.asks_for_picture(false, false),
        "a still drew again"
    );

    session.toggle_motion();
    assert!(
        !session.asks_for_picture(true, false),
        "a pause painted for its song"
    );
    assert!(
        session.asks_for_picture(false, true),
        "a pause kept an old look"
    );

    session.reduce_motion(true);
    assert!(!session.asks_for_picture(true, false));
    assert!(session.asks_for_picture(false, true));
}
