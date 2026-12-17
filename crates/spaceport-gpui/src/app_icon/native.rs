//! AppKit's side of the Dock icon: the style macOS records, and the image that
//! carries it.
//!
//! The Dock keeps the last image the app set, so an alternate has to be drawn
//! again whenever the system's icon style changes — and the shipped choice has
//! to hand the Dock back to the bundle, whose compiled catalog the system
//! styles itself.

use super::{
    AppIcon,
    appearance::{self, Appearance},
    artwork, clears, render,
};
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::{NSBundle, NSData, NSNumber, NSString, NSUserDefaults};
use std::sync::{Mutex, OnceLock};

/// The global defaults macOS 26 records the icon style and the accent in.
const THEME_KEY: &str = "AppleIconAppearanceTheme"; // i18n: data
const ACCENT_KEY: &str = "AppleAccentColor"; // i18n: data

/// The bundle keys that make the system draw the app's own icon, with its own
/// Dark, Tinted, and Clear styling: `CFBundleIconName` names Icon Composer's
/// compiled catalog, `CFBundleIconFile` a flattened `.icns`. A `cargo run`
/// build declares neither.
// i18n: data
const BUNDLE_ICON_KEYS: [&str; 2] = ["CFBundleIconName", "CFBundleIconFile"];

/// The style and accent one draw used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Recorded {
    appearance: Appearance,
    accent: [u8; 3],
}

/// The style and accent the Mac records now. `dark` names whether the Mac's
/// appearance is dark now, which the theme's `Automatic` tone follows.
fn recorded(main_thread: MainThreadMarker) -> Recorded {
    let application = NSApplication::sharedApplication(main_thread);
    let dark = application
        .effectiveAppearance()
        .name()
        .to_string()
        .contains("Dark"); // i18n: data
    let defaults = NSUserDefaults::standardUserDefaults();
    let theme = defaults
        .stringForKey(&NSString::from_str(THEME_KEY))
        .map(|name| name.to_string());
    let chosen = defaults
        .objectForKey(&NSString::from_str(ACCENT_KEY))
        .and_then(|value| value.downcast::<NSNumber>().ok())
        .map(|value| value.integerValue() as i64);
    Recorded {
        appearance: Appearance::parse(theme.as_deref().unwrap_or_default(), dark),
        accent: appearance::accent(chosen),
    }
}

/// The icon `bundle`'s Info.plist names under either of `BUNDLE_ICON_KEYS`,
/// which is what makes the system draw the app's own icon. A value that is not
/// a string names no icon.
fn declared_in(bundle: &NSBundle) -> Option<String> {
    BUNDLE_ICON_KEYS.iter().find_map(|key| {
        bundle
            .objectForInfoDictionaryKey(&NSString::from_str(key))
            .and_then(|value| value.downcast::<NSString>().ok())
            .map(|name| name.to_string())
    })
}

/// The icon the bundle declares. It cannot change under a running process, so
/// it is read once.
pub(super) fn declared() -> Option<&'static str> {
    static DECLARED: OnceLock<Option<String>> = OnceLock::new();
    DECLARED
        .get_or_init(|| declared_in(&NSBundle::mainBundle()))
        .as_deref()
}

/// The icon the Dock's image is of, in the style it was drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Drawn {
    icon: AppIcon,
    recorded: Recorded,
}

/// What the Dock's image was last drawn from, so the style the Mac records is
/// compared against it rather than drawing the artwork again.
static DRAWN: Mutex<Option<Drawn>> = Mutex::new(None);

fn drawn() -> Option<Drawn> {
    *DRAWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn remember(drawn: Option<Drawn>) {
    *DRAWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = drawn;
}

/// Draws `icon` as the Dock's own, or gives the Dock back to the bundle's icon
/// when that is the shipped choice.
pub(super) fn draw(icon: AppIcon) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let application = NSApplication::sharedApplication(main_thread);
    if clears(icon, declared()) {
        // SAFETY: GPUI has initialized AppKit and the main-thread marker gates
        // access. `applicationIconImage` is nullable, so None is the documented
        // way to restore the icon Info.plist names.
        #[allow(unsafe_code, reason = "2026-12-14: the AppKit setter is unsafe")]
        unsafe {
            application.setApplicationIconImage(None);
        }
        remember(None);
        return;
    }
    let recorded = recorded(main_thread);
    let Some(image) = image(icon, recorded) else {
        tracing::error!(
            "Unable to decode the embedded {} icon",
            crate::constants::WINDOW_TITLE
        );
        return;
    };
    // SAFETY: GPUI has initialized AppKit, the main-thread marker gates access,
    // and the setter receives a live, non-null NSImage.
    #[allow(unsafe_code, reason = "2026-12-14: the AppKit setter is unsafe")]
    unsafe {
        application.setApplicationIconImage(Some(&image));
    }
    remember(Some(Drawn { icon, recorded }));
}

/// Draws the Dock's icon again when the style or accent the Mac records changed
/// under it. The icon is the one already drawn, so a window that has not yet
/// reloaded the choice cannot revert what another window applied. The bundle's
/// own icon is styled by the system, and a draw that left it in place recorded
/// nothing to follow.
pub(super) fn follow_system_style() {
    let Some(current) = drawn() else {
        return;
    };
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    if current.recorded != recorded(main_thread) {
        draw(current.icon);
    }
}

/// `icon`'s artwork in the style `recorded` asks for, as AppKit decodes it.
fn image(icon: AppIcon, recorded: Recorded) -> Option<objc2::rc::Retained<NSImage>> {
    let bytes = artwork(icon)?;
    // Only an alternate is a flat image this can recolour. The shipped choice's
    // ICNS is AppKit's own container, drawn as it is where the bundle declares
    // no icon and the system cannot style the choice itself.
    let recolour = icon != AppIcon::Default && recorded.appearance.recolours();
    let bytes = if recolour {
        recoloured(&bytes, recorded)?
    } else {
        bytes.into_owned()
    };
    NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&bytes))
}

/// `png` recoloured for `recorded`, encoded back to a PNG AppKit decodes.
fn recoloured(png: &[u8], recorded: Recorded) -> Option<Vec<u8>> {
    let source = image::load_from_memory(png).ok()?.to_rgba8();
    let styled = render::styled(&source, recorded.appearance, recorded.accent);
    let mut encoded = Vec::new();
    styled
        .write_to(
            &mut std::io::Cursor::new(&mut encoded),
            image::ImageFormat::Png,
        )
        .ok()?;
    Some(encoded)
}
