//! What one open of the box starts on: which of the ten scenes the stage shows
//! and which of the five legacy demos the overlay paints, picked once and never
//! rotated.
//!
//! A QA pin may name either list — `SPACEPORT_ABOUT_DEMO` the demo or the
//! scene, `SPACEPORT_ABOUT_SCENE` a scene by its catalog slug — and both are
//! read as the reader would type them: trimmed, in any case. The pins are a
//! development build's, like `SPACEPORT_ABOUT_CLASSIC`: a release build never
//! consults them, so a stray variable in someone's shell cannot change what
//! they see.
//!
//! A pin that names neither list is a typo rather than an absence. In a
//! development build it lands on the catalog's first scene, so a QA run is
//! reproducible; a release build has already ignored it.
//!
//! Without a pin, each list picks once from the host's own entropy — the same
//! source the five demos have always been picked from — so two opens of the box
//! can differ and no redraw ever changes the picture under the reader.

use super::catalog::Scene;
use super::demos::{self, Demo, PIN};
use std::{
    collections::hash_map::RandomState,
    ffi::OsStr,
    hash::{BuildHasher, Hasher},
};

/// The variable that pins a scene by its catalog slug, for QA.
pub(super) const SCENE_PIN: &str = "SPACEPORT_ABOUT_SCENE";

/// What a pin asked the box to open on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pinned {
    Demo(Demo),
    Scene(Scene),
}

/// What one open starts on: the scene the stage shows, and the demo the legacy
/// overlay paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Opening {
    pub(crate) demo: Demo,
    pub(crate) scene: Scene,
}

/// The opening this launch takes. A release build reads neither pin, so the
/// gate is the compile-time one rather than a flag it consults.
pub(super) fn opening() -> Opening {
    if !cfg!(debug_assertions) {
        return opening_with(None, None, false, entropy());
    }
    opening_with(
        std::env::var_os(PIN).as_deref(),
        std::env::var_os(SCENE_PIN).as_deref(),
        true,
        entropy(),
    )
}

/// The opening `demo_pin` and `scene_pin` ask for, in a build that keeps the
/// pins (`development`) or one that does not, with `entropy` making the
/// unpinned pick.
pub(super) fn opening_with(
    demo_pin: Option<&OsStr>,
    scene_pin: Option<&OsStr>,
    development: bool,
    entropy: u64,
) -> Opening {
    let pick_scene = || Scene::ALL[(entropy % Scene::ALL.len() as u64) as usize];
    if !development {
        return Opening {
            demo: demos::choose_with(None, entropy),
            scene: pick_scene(),
        };
    }
    let demo_asked = demo_pin.and_then(asked);
    let scene_asked = scene_pin.and_then(asked);
    // The scene pin names a slug; the demo pin resolves against both lists, so
    // an old pin still lands on its demo and a new one selects its scene.
    let scene = scene_asked
        .and_then(Scene::named)
        .or_else(|| demo_asked.and_then(Scene::named))
        .unwrap_or_else(|| {
            if [demo_asked, scene_asked]
                .into_iter()
                .flatten()
                .any(|text| pinned(text).is_none())
            {
                Scene::FIRST
            } else {
                pick_scene()
            }
        });
    Opening {
        demo: demo_asked
            .and_then(Demo::named)
            .unwrap_or_else(|| demos::choose_with(None, entropy)),
        scene,
    }
}

/// What `text` names, in either list.
fn pinned(text: &str) -> Option<Pinned> {
    Demo::named(text)
        .map(Pinned::Demo)
        .or_else(|| Scene::named(text).map(Pinned::Scene))
}

/// The name a pin variable carries, when it carries one: a variable that is
/// absent, is not text, or holds only blanks asks for nothing.
fn asked(pin: &OsStr) -> Option<&str> {
    pin.to_str().map(str::trim).filter(|name| !name.is_empty())
}

/// A number that differs between processes: `RandomState` is seeded from the
/// process's own randomness, and hashing a constant still mixes that seed in.
/// It is the box's one source of entropy, which a scene, a demo and B1's seed
/// are each drawn from once an open.
pub(super) fn entropy() -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u8(0);
    hasher.finish()
}
