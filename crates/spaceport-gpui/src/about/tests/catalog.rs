//! The typed catalog: the ten scenes the kit's `spec/scenes.json` lists, the
//! three identifiers that are deliberately different numbers, and the order the
//! picker walks.

use super::*;
use crate::about::catalog::{SPEC, Scene, SpecTrack};

/// The catalog is the kit's spec, entry for entry, in the order the picker
/// lists them: the table is held to the compiled-in file rather than to a
/// second transcription of it.
#[test]
fn the_catalog_is_the_kits_spec() {
    let tracks = match SpecTrack::parse(SPEC) {
        Ok(tracks) => tracks,
        Err(error) => panic!("the kit's spec is not readable: {error}"),
    };
    assert_eq!(tracks.len(), Scene::ALL.len(), "the spec's ten scenes");
    for (at, track) in tracks.iter().enumerate() {
        let scene = Scene::ALL[at];
        assert_eq!(usize::from(scene.slot()), track.picker, "{scene:?}'s place");
        assert_eq!(scene.name(), track.name, "{scene:?}'s name");
        assert_eq!(scene.slug(), track.slug, "{scene:?}'s slug");
        assert_eq!(scene.module(), track.module, "{scene:?}'s module");
        assert_eq!(scene.bpm(), track.bpm, "{scene:?}'s tempo");
        assert_eq!(
            scene.renderer(),
            track.renderer_id,
            "{scene:?}'s renderer id"
        );
    }
}

/// Three identifiers, three numbers: the picker's place from one, the renderer
/// arm field.c draws at, and the module the scene was written with. The spec's
/// one wrap — scene 01 is renderer 9 — is carried from the file, not recomputed.
#[test]
fn the_scene_number_the_renderer_and_the_module_stay_apart() {
    let mut renderers: Vec<usize> = Vec::new();
    for scene in Scene::ALL {
        let slot = usize::from(scene.slot());
        assert_eq!(scene.renderer(), (slot + 8) % Scene::ALL.len(), "{scene:?}");
        assert!(!renderers.contains(&scene.renderer()), "{scene:?} twice");
        renderers.push(scene.renderer());
    }
    assert_eq!(renderers.len(), Scene::ALL.len(), "every arm is drawn once");
    // The slots are the menu's numbering, from one, in display order.
    for (at, scene) in Scene::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(scene.slot()), at + 1, "{scene:?}");
    }
}

/// A slug names one scene and nothing else: in any case, with the spaces a pin
/// may carry around it, and never a scene the catalog does not hold.
#[test]
fn a_slug_names_its_own_scene() {
    for scene in Scene::ALL {
        assert_eq!(Scene::named(scene.slug()), Some(scene));
        assert_eq!(
            Scene::named(&format!("  {}  ", scene.slug().to_ascii_uppercase())),
            Some(scene)
        );
    }
    for name in ["", " ", "outer track", "no-such-scene", "outer-track!"] {
        assert_eq!(Scene::named(name), None, "{name:?} named a scene");
    }
}

/// The picker walks the display order and wraps at either end: what Next,
/// Previous and the number keys all share.
#[test]
fn the_picker_wraps_in_display_order() {
    let mut walked = Vec::new();
    let mut scene = Scene::FIRST;
    for _ in 0..Scene::ALL.len() {
        walked.push(scene);
        scene = scene.step(true);
    }
    assert_eq!(walked, Scene::ALL);
    assert_eq!(scene, Scene::FIRST, "next wraps back to the first");
    assert_eq!(Scene::FIRST.step(false), Scene::ALL[Scene::ALL.len() - 1]);
    // Backwards is the same ring the other way.
    let mut back = Scene::FIRST;
    for _ in 0..Scene::ALL.len() {
        back = back.step(false);
    }
    assert_eq!(back, Scene::FIRST);
}
