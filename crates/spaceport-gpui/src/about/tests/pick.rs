//! One pin resolver for both lists: what a legacy demo pin, a catalog slug, a
//! mixed-case or padded pin, and a pin that names nothing each do to an open,
//! in a build that keeps the pins and one that does not.

use super::*;
use crate::about::catalog::Scene;
use crate::about::demos::{self, Demo};
use crate::about::pick::{Opening, opening_with};
use std::ffi::OsStr;

/// The opening a development build takes from `demo` and `scene`, with `entropy`
/// making whatever pick the pins leave.
fn development(demo: Option<&str>, scene: Option<&str>, entropy: u64) -> Opening {
    opening_with(demo.map(OsStr::new), scene.map(OsStr::new), true, entropy)
}

/// The opening a release build takes from the same two pins.
fn release(demo: Option<&str>, scene: Option<&str>, entropy: u64) -> Opening {
    opening_with(demo.map(OsStr::new), scene.map(OsStr::new), false, entropy)
}

/// Every demo of the legacy five still lands on its demo, and names no scene:
/// the old pins are what QA of the overlay has always used.
#[test]
fn an_old_pin_lands_on_its_demo() {
    for demo in demos::POOL {
        let opening = development(Some(demo.name()), None, 4);
        assert_eq!(opening.demo, demo);
        assert_eq!(opening.scene, Scene::ALL[4 % Scene::ALL.len()]);
    }
}

/// `SPACEPORT_ABOUT_DEMO` resolves against both lists: a catalog slug selects
/// its scene, whatever case and padding the pin carries, and the legacy demo is
/// still the pick the overlay would paint.
#[test]
fn a_demo_pin_resolves_against_the_new_catalog_too() {
    for scene in Scene::ALL {
        for pinned in [
            scene.slug().to_owned(),
            format!("  {}  ", scene.slug()),
            scene.slug().to_ascii_uppercase(),
            format!("\t{}\n", scene.slug()),
        ] {
            let opening = development(Some(&pinned), None, 3);
            assert_eq!(opening.scene, scene, "{pinned:?}");
            assert_eq!(opening.demo, demos::choose_with(None, 3));
        }
    }
}

/// `SPACEPORT_ABOUT_SCENE` selects by the new catalog's slug, and wins over the
/// demo pin's own scene where both name one, so a QA session can hold the
/// overlay's demo and a different scene at once.
#[test]
fn the_scene_pin_selects_its_own_scene() {
    for scene in Scene::ALL {
        let pinned = format!(" {} ", scene.slug().to_ascii_uppercase());
        let opening = development(Some("copper"), Some(&pinned), 6);
        assert_eq!(opening.scene, scene);
        assert_eq!(opening.demo, Demo::CopperBars, "the demo pin still holds");
    }
    // A scene pin has no say over the overlay's demo, which its own pin holds.
    let opening = development(Some("plasma"), Some("burn-rate"), 6);
    assert_eq!(opening.scene, Scene::BurnRate);
    assert_eq!(opening.demo, Demo::Plasma);
}

/// A pin that names neither list is a typo: a development build lands on the
/// catalog's first scene, so a QA run is reproducible, and a release build never
/// read the pin at all.
#[test]
fn a_bad_pin_falls_back_to_the_catalog_in_development_only() {
    for bad in ["no-such-scene", "outer track", "copper!"] {
        assert_eq!(
            development(Some(bad), None, 7).scene,
            Scene::FIRST,
            "{bad:?} in development"
        );
        assert_eq!(
            release(Some(bad), None, 7),
            release(None, None, 7),
            "{bad:?} in a release build"
        );
    }
}

/// A pin variable that carries no name asks for nothing: an empty variable is
/// how a shell un-sets one, so it opens on the pick rather than on a fallback.
#[test]
fn a_blank_pin_asks_for_nothing() {
    for blank in ["", "   ", "\t"] {
        assert_eq!(
            development(Some(blank), None, 5),
            development(None, None, 5),
            "{blank:?}"
        );
    }
}

/// The pins are a development build's: a release build opens on the pick both
/// lists make from the host's entropy, whatever the environment says.
#[test]
fn a_release_build_ignores_the_pins() {
    let pinned = release(Some("burn-rate"), Some("copper"), 2);
    assert_eq!(pinned, release(None, None, 2));
    assert_eq!(pinned.scene, Scene::ALL[2 % Scene::ALL.len()]);
    assert_eq!(pinned.demo, demos::choose_with(None, 2));
}

/// The box picks once per open: the same entropy gives the same opening, every
/// whole number lands on a scene, and the pick is total over the catalog.
#[test]
fn the_pick_is_made_once_over_the_whole_catalog() {
    let mut seen: Vec<Scene> = Vec::new();
    for entropy in 0..Scene::ALL.len() as u64 {
        let opening = development(None, None, entropy);
        assert_eq!(
            opening,
            development(None, None, entropy),
            "entropy {entropy}"
        );
        assert_eq!(
            opening.scene.slot() as u64,
            entropy % Scene::ALL.len() as u64 + 1
        );
        assert!(!seen.contains(&opening.scene), "{:?} twice", opening.scene);
        seen.push(opening.scene);
    }
    assert_eq!(seen.len(), Scene::ALL.len(), "the pick walks the catalog");
}

/// The resolver's answer is the two lists' own, so no second spelling of a name
/// can drift: a padded, mixed-case pin lands where the name itself does.
#[test]
fn a_pin_lands_where_its_name_does() {
    for demo in demos::POOL {
        let padded = format!("  {}  ", demo.name().to_ascii_uppercase());
        assert_eq!(development(Some(&padded), None, 0).demo, demo);
        assert_eq!(Demo::named(&padded), Some(demo));
    }
    for scene in Scene::ALL {
        let padded = format!(" {} ", scene.slug().to_ascii_uppercase());
        assert_eq!(development(Some(&padded), None, 0).scene, scene);
        assert_eq!(Scene::named(&padded), Some(scene));
    }
}
