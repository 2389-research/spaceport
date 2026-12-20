//! The box's music: consent, the score that plays, the clock the sound drives,
//! and the one window of the app that owns it.

use super::*;
use crate::about::session::Stopped;
use spaceport_sound::music::{Fault, START_VOLUME};
use spaceport_sound::tracker::RATE;

/// The box's ten scores are the ones it ships, and the module a scene names is
/// the score its picker row plays: every scene's bytes decode, and to the loop
/// length the kit's `spec/score.json` gives that picker.
#[test]
fn every_scene_plays_the_score_its_row_names() {
    let spec: serde_json::Value = serde_json::from_str(about_score_spec()).unwrap();
    let tracks = spec.as_array().expect("the spec is a list of tracks");
    for scene in Scene::ALL {
        let score = spaceport_sound::tracker::decode(scene.score())
            .unwrap_or_else(|error| panic!("{scene:?} does not decode: {error}"));
        let track = tracks
            .iter()
            .find(|track| track["picker"] == u64::from(scene.slot()))
            .unwrap_or_else(|| panic!("{scene:?}'s picker is not in the spec"));
        assert_eq!(
            score.frames(),
            track["loop_samples_32000"].as_u64().unwrap() as usize,
            "{scene:?} plays a score that is not its own"
        );
    }
}

/// The kit's score spec, compiled into the renderer verbatim.
fn about_score_spec() -> &'static str {
    include_str!("../render/score.json")
}

/// A box that has not been asked for sound has played nothing and opened no
/// device: the same bytes it will decode when the reader asks are not read
/// before then.
#[gpui::test]
fn opening_the_box_plays_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert!(view.about.music_off, "the box opened with sound on");
        assert!(view.about_music.asked().is_empty(), "the box asked to play");
        assert_eq!(view.about_music.decoded(), 0, "the box decoded a score");
        assert_eq!(view.about_music.heard(), None);
    });
}

/// The Music control is the reader's consent: pressing it decodes the scene's
/// score — and only then — and plays it from the instant the picture is on, at
/// the level About starts at.
#[gpui::test]
fn the_music_toggle_plays_the_scene_score(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    frame(&view, cx, 2.);
    cx.simulate_keystrokes("m");
    view.read_with(cx, |view, _| {
        assert!(!view.about.music_off, "the reader's press did not consent");
        assert!(view.about_music.asked().is_empty(), "it played unasked");
    });
    // The frame after the press is the one that asks for the score.
    view.update(cx, |view, cx| view.follow_about_music(cx));
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_music.decoded(), 1, "the score was not decoded");
    });
    // The score arrives: the song starts at the second the picture shows.
    view.update(cx, |view, cx| {
        let pending = view.about_music.pending().expect("no decode was asked");
        assert_eq!(pending.scene, view.about.scene);
        view.finish_about_song(pending, Ok(score()), cx);
    });
    view.read_with(cx, |view, _| {
        let asked = view.about_music.asked();
        assert_eq!(asked.len(), 1, "the box asked for {} songs", asked.len());
        assert_eq!(asked[0].start, view.about.scene_time.seconds());
        assert_eq!(asked[0].start, 2.);
        assert_eq!(asked[0].volume, START_VOLUME);
        assert_eq!(asked[0].frames, score().frames());
        assert_eq!(view.about_music.heard(), Some(2.));
    });
}

/// With the sound on the picture follows the audio: the clock reads the seconds
/// the device has presented, a motion pause freezes every pixel — the score
/// strip with them — while the song plays on, and resuming plays against the
/// audio position.
#[gpui::test]
fn the_clock_follows_the_sound_through_a_pause(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);

    // Two tenths of a second presented: the picture is where the sound is.
    let heard = view.read_with(cx, |view, _| view.about_music.heard().unwrap());
    view.update(cx, |view, _| view.about_music.present(RATE as u64 / 5));
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.scene_time.seconds(), heard + 0.2);
        assert_eq!(view.about.module_time.seconds(), heard + 0.2);
    });

    // A pause freezes the picture at the instant it shows, and the score strip
    // with it: the drawing's clock does not move however long the sound runs.
    cx.simulate_keystrokes("space");
    let held = view.read_with(cx, |view, _| view.about.scene_time.seconds());
    view.update(cx, |view, _| view.about_music.present(RATE as u64 / 2));
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert!(view.about.paused);
        assert_eq!(view.about.scene_time.seconds(), held, "a pause moved");
        assert_eq!(
            view.about_music.heard(),
            Some(held + 0.5),
            "the song stopped with the picture"
        );
    });

    // Resuming plays against the audio position, not the frozen frame.
    cx.simulate_keystrokes("space");
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert!(!view.about.paused);
        assert_eq!(view.about.scene_time.seconds(), held + 0.5);
    });
}

/// A selection mid-song stops the song that was playing and starts the new
/// scene's from zero, and selecting the scene already on the stage asks for
/// nothing at all.
#[gpui::test]
fn a_selection_restarts_the_song_and_reselecting_does_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    view.update(cx, |view, _| view.about_music.present(RATE as u64));
    frame(&view, cx, 0.5);
    assert!(view.read_with(cx, |view, _| view.about.scene_time.seconds() >= 1.));

    // The next scene: the song that was playing stops there, and the scene's own
    // score is what the box asks for next.
    let next = view.read_with(cx, |view, _| view.about.scene.step(true));
    cx.simulate_keystrokes("right");
    view.update(cx, |view, cx| view.follow_about_music(cx));
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.scene, next);
        assert_eq!(view.about_music.heard(), None, "the old song plays on");
        assert_eq!(view.about_music.decoded(), 2, "no new score was asked");
        assert_eq!(view.about.scene_time.seconds(), 0., "the clocks restarted");
    });
    view.update(cx, |view, cx| {
        let pending = view.about_music.pending().expect("no decode was asked");
        assert_eq!(pending.scene, next);
        view.finish_about_song(pending, Ok(score()), cx);
    });
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_music.asked().len(), 2);
        assert_eq!(
            view.about_music.asked()[1].start,
            0.,
            "the new song does not start at the new picture"
        );
    });

    // The scene already on the stage is no new song: nothing is stopped, asked
    // for or decoded by pressing its own number.
    let (asked, decoded) = view.read_with(cx, |view, _| {
        (view.about_music.asked().len(), view.about_music.decoded())
    });
    let number = view.read_with(cx, |view, _| view.about.scene.slot());
    cx.simulate_keystrokes(&number.to_string());
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_music.asked().len(), asked, "the song restarted");
        assert_eq!(view.about_music.decoded(), decoded, "a score decoded");
        assert!(view.about_music.heard().is_some(), "the song stopped");
    });
}

/// One box is heard at a time: a second window taking the sound turns the first
/// box's music off, and the first window's record of it says so.
#[gpui::test]
fn a_second_window_takes_the_sound_from_the_first(cx: &mut TestAppContext) {
    let first = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let second = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    cx.update(|app| {
        for window in [first, second] {
            window
                .update(app, |view, window, cx| view.open_about(window, cx))
                .unwrap();
            // Each window asks for its own scene's score and gets it.
            window
                .update(app, |view, _, cx| {
                    view.toggle_about_music(cx);
                    view.follow_about_music(cx);
                    let pending = view.about_music.pending().expect("no decode");
                    view.finish_about_song(pending, Ok(score()), cx);
                })
                .unwrap();
        }
    });
    // The second window's press took the sound from the first.
    let (first, second) = cx.update(|app| (first.root(app).unwrap(), second.root(app).unwrap()));
    assert!(
        cx.read(|app| first.read(app).about.music_off),
        "the first box still has the sound"
    );
    assert!(
        cx.read(|app| first.read(app).about_music.heard().is_none()),
        "the first box's song plays on"
    );
    assert!(cx.read(|app| !second.read(app).about.music_off));
    assert!(cx.read(|app| second.read(app).about_music.heard().is_some()));
}

/// A device that goes away takes the consent with it: the toggle says off, the
/// box says why in its own line, the document stays usable, and nothing is
/// asked for again until the reader asks.
#[gpui::test]
fn a_device_that_fails_says_so_and_never_retries(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    let asked = view.read_with(cx, |view, _| view.about_music.asked().len());
    view.update(cx, |view, _| view.about_music.fail(Fault::Lost));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    frame(&view, cx, 0.5);
    // Redraw for the footer the box now says it in.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(view.about.music_off, "a failed device left the sound on");
        assert_eq!(view.about.stopped, Some(Stopped::Device));
        assert_eq!(view.about_music.heard(), None);
    });
    assert!(
        cx.debug_bounds("about-music-stopped").is_some(),
        "the box did not say why the music stopped"
    );
    assert!(
        cx.debug_bounds("about-reading").is_some(),
        "the document was taken away with the sound"
    );

    // Nothing is retried: frames and presses of the box ask for no song.
    for seconds in [0.5, 0.5, 0.5] {
        frame(&view, cx, seconds);
    }
    cx.simulate_keystrokes("right");
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_music.asked().len(), asked, "the box retried");
        assert!(view.about.music_off);
    });
}

/// A score that will not decode says the same: consent cleared, the line in the
/// footer, nothing retried, and the document as usable as it was.
#[gpui::test]
fn a_score_that_will_not_decode_says_so(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    cx.simulate_keystrokes("m");
    view.update(cx, |view, cx| view.follow_about_music(cx));
    view.update(cx, |view, cx| {
        let pending = view.about_music.pending().expect("no decode was asked");
        let broken = spaceport_sound::tracker::decode(b"not a module");
        assert!(broken.is_err(), "the fixture decodes");
        view.finish_about_song(pending, broken, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(view.about.music_off);
        assert_eq!(view.about.stopped, Some(Stopped::Score));
        assert!(view.about_music.asked().is_empty());
    });
    assert!(cx.debug_bounds("about-music-stopped").is_some());
    // The document answers its own keys still.
    let opened = view.read_with(cx, |view, _| view.about.scene);
    cx.simulate_keystrokes("right");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.scene),
        opened.step(true)
    );
}

/// A score that arrives after the box has closed is dropped where it lands: it
/// releases its memory, and the next open starts silent whatever it was.
#[gpui::test]
fn a_score_that_arrives_after_the_close_is_discarded(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    let pending = view.update(cx, |view, cx| {
        view.toggle_about_music(cx);
        view.follow_about_music(cx);
        view.about_music.pending().expect("no decode was asked")
    });
    cx.update(|window, cx| view.update(cx, |view, cx| view.dismiss_menu(window, cx)));
    view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
    view.update(cx, |view, cx| {
        view.finish_about_song(pending, Ok(score()), cx)
    });
    view.read_with(cx, |view, _| {
        assert!(view.about_music.asked().is_empty(), "a closed box played");
    });
    // The next open is silent: consent is per open, and nothing of it survives.
    open_the_box(&view, cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.about.music_off,
            "the box opened with the last sound on"
        );
        assert!(view.about_music.asked().is_empty());
        assert_eq!(view.about_music.heard(), None);
    });
}

/// Hiding the window stops the song and keeps the reader's consent: nothing is
/// asked for while the box is hidden, and the song comes back at the phase the
/// frozen picture holds when the window returns.
#[gpui::test]
fn hiding_the_window_stops_the_song_and_showing_resumes_it(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    let held = view.read_with(cx, |view, _| view.about.scene_time.seconds());
    assert!(
        view.read_with(cx, |view, _| view.about_music.heard().is_some()),
        "the song never started"
    );
    let decoded = view.read_with(cx, |view, _| view.about_music.decoded());
    // The window goes away: the box hides, the song stops, consent stays.
    cx.deactivate_window();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.about_visibility(window, cx));
    });
    view.read_with(cx, |view, _| {
        assert!(view.about.hidden, "the box did not hide");
        assert!(view.about_music.heard().is_none(), "a hidden box played on");
        assert!(
            !view.about.music_off,
            "hiding withdrew the reader's consent"
        );
    });
    for _ in 0..3 {
        view.update(cx, |view, cx| view.follow_about_music(cx));
    }
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.about_music.decoded(),
            decoded,
            "a hidden box asked for a score"
        );
        assert!(view.about_music.heard().is_none());
    });
    // The window comes back: the song is asked for again at the frozen phase.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.about_visibility(window, cx));
    });
    view.update(cx, |view, cx| view.follow_about_music(cx));
    let pending = view.update(cx, |view, _| {
        view.about_music.pending().expect("no decode was asked")
    });
    view.update(cx, |view, cx| {
        view.finish_about_song(pending, Ok(score()), cx)
    });
    view.read_with(cx, |view, _| {
        assert!(!view.about.hidden);
        let asked = view.about_music.asked();
        assert_eq!(asked.len(), 2);
        assert_eq!(
            asked[1].start, held,
            "the song did not resume at the frozen phase"
        );
        assert!(view.about_music.heard().is_some());
    });
}

/// Closing the box stops the song and gives the sound back: the box's own route,
/// the same one that retires the stage's picture, takes both.
#[gpui::test]
fn closing_the_box_takes_the_sound_with_it(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    cx.update(|window, cx| view.update(cx, |view, cx| view.dismiss_menu(window, cx)));
    let window = view.entity_id();
    view.read_with(cx, |view, cx| {
        assert!(view.about_music.heard().is_none(), "the song plays on");
        assert!(
            !Owner::owned_by(cx, window),
            "the closed box still holds the app's sound"
        );
    });
}

/// A selection made while another scene's score is still decoding starts only
/// the final scene: the answer that arrives for the scene the reader has left is
/// dropped where it lands.
#[gpui::test]
fn a_superseded_score_is_discarded(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    // Two decodes asked for in one frame, as a reader who moves on before the
    // first score arrives leaves them: the box is on the second scene only.
    let (left, wanted) = view.update(cx, |view, _| {
        view.about.start_music();
        let open = view.about.token();
        let left = view.about_music.ask(view.about.scene, open);
        let next = view.about.scene.step(true);
        assert!(view.about.select(next));
        (left, view.about_music.ask(next, open))
    });
    assert_ne!(left, wanted, "the box is waiting on the scene it left");
    // The scene the reader left answers first, and plays nothing.
    view.update(cx, |view, cx| view.finish_about_song(left, Ok(score()), cx));
    view.read_with(cx, |view, _| {
        assert!(view.about_music.asked().is_empty(), "a left scene played");
        assert_eq!(view.about_music.heard(), None);
    });
    // The scene the reader is on answers, and plays.
    view.update(cx, |view, cx| {
        view.finish_about_song(wanted, Ok(score()), cx)
    });
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_music.asked().len(), 1);
        assert!(view.about_music.heard().is_some());
    });
}

/// The sound generation is its own: what the stage draws in a different palette,
/// treatment or lettering never restarts the song, and neither does the size it
/// is drawn at.
#[gpui::test]
fn a_change_of_look_never_restarts_the_song(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    view.update(cx, |view, _| view.about_music.present(RATE as u64 / 5));
    frame(&view, cx, 0.5);
    let heard = view.read_with(cx, |view, _| view.about_music.heard());
    cx.simulate_keystrokes("v");
    cx.simulate_keystrokes("h");
    cx.simulate_resize(size(px(360.), px(600.)));
    frame(&view, cx, 0.5);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.style, Style::Pixel);
        assert!(!view.about.lettering);
        assert_eq!(view.about_music.asked().len(), 1, "the look restarted it");
        assert_eq!(view.about_music.decoded(), 1, "the look decoded a score");
        assert_eq!(view.about_music.heard(), heard);
    });
}
