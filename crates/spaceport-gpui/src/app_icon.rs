//! The Dock artwork: the saucer every bundle ships, or the alternate the
//! saved config names. Nothing inside the app's windows changes with it.
//!
//! macOS draws it through AppKit, both at launch and when the choice changes
//! while the app runs. The shipped choice comes from the bundle's compiled
//! Icon Composer catalog, which is what lets macOS 26 style it for Dark,
//! Tinted, and Clear; an alternate reaches the Dock as one flat image, so the
//! app recolours that image for the style and accent the Mac records
//! (`appearance`, `render`) and draws it again when they change (`native`).
//! Linux and Windows take their icon from the desktop entry and the
//! executable, so the setters here do nothing there.
// i18n: migrated
use spaceport_settings::AppIcon;

#[cfg(target_os = "macos")]
mod appearance;
#[cfg(target_os = "macos")]
mod native;
#[cfg(target_os = "macos")]
mod render;
#[cfg(test)]
mod tests;

/// The artwork this build ships, read back by the test that checks it is
/// still a 1024-square PNG.
#[cfg(test)]
pub(super) const PNG: &[u8] = if env!("HERDR_BUILD_WORKTREE").as_bytes()[0] == b'1' {
    include_bytes!("../../../assets/icons/spaceport-worktree-1024.png")
} else {
    include_bytes!("../../../assets/icons/spaceport-icon.png")
};

// AppKit selects a directly rendered representation for the Dock's size and
// backing scale, rather than downsampling one large image.
#[cfg(target_os = "macos")]
const ICNS: &[u8] = if env!("HERDR_BUILD_WORKTREE").as_bytes()[0] == b'1' {
    include_bytes!("../../../assets/icons/Spaceport-worktree.icns") // i18n: data
} else {
    include_bytes!("../../../assets/icons/Spaceport.icns") // i18n: data
};

/// Whether drawing `icon` gives the Dock back to the icon the bundle declares,
/// which macOS 26 styles for Dark, Tinted, and Clear by itself. `declared` is
/// what the build's Info.plist names in `CFBundleIconName` or
/// `CFBundleIconFile`, read once by `native`.
///
/// A `cargo run` build declares none, and a stripped one may hold the key with
/// nothing in it; both keep the default choice a drawn image, so an unbundled
/// build still shows the artwork it ships.
///
/// Only a macOS build draws an icon; the tests check the choice everywhere.
#[cfg(any(target_os = "macos", test))]
fn clears(icon: AppIcon, declared: Option<&str>) -> bool {
    icon == AppIcon::Default && declared.is_some_and(|name| !name.trim().is_empty())
}

/// Names the process, and draws `icon` as the Dock's own where the bundle
/// does not already draw it.
#[cfg(target_os = "macos")]
pub fn install(icon: AppIcon) {
    use objc2::MainThreadMarker;
    use objc2_foundation::{NSProcessInfo, NSString};

    let Some(_main_thread) = MainThreadMarker::new() else {
        return;
    };
    NSProcessInfo::processInfo()
        .setProcessName(&NSString::from_str(crate::constants::WINDOW_TITLE));
    // A bundled app draws its own icon from Info.plist, so the shipped choice
    // is already in place; only an alternate replaces it.
    if clears(icon, native::declared()) {
        return;
    }
    apply(icon);
}

#[cfg(not(target_os = "macos"))]
pub fn install(_icon: AppIcon) {}

/// Draws `icon` as the app's own, as the Dock shows it.
#[cfg(target_os = "macos")]
pub fn apply(icon: AppIcon) {
    native::draw(icon);
}

#[cfg(not(target_os = "macos"))]
pub fn apply(_icon: AppIcon) {}

/// Draws the Dock's icon again when the icon style or accent the Mac records
/// changed under it. The Dock keeps the last image the app set, so a switch to
/// Dark, Tinted, or Clear reaches an alternate only through this; the bundle's
/// own icon follows the system by itself.
///
/// The icon is the one already drawn, never one a caller names: two windows
/// watch the style, and a caller's own copy of the choice can trail the change
/// another window already applied.
#[cfg(target_os = "macos")]
pub fn follow_system_style() {
    native::follow_system_style();
}

#[cfg(not(target_os = "macos"))]
pub fn follow_system_style() {}

/// The artwork `icon` is drawn from: the bundled multi-resolution ICNS for the
/// shipped choice, and the embedded 512px PNG for an alternate.
#[cfg(target_os = "macos")]
fn artwork(icon: AppIcon) -> Option<std::borrow::Cow<'static, [u8]>> {
    use gpui::AssetSource as _;
    match icon {
        AppIcon::Default => Some(std::borrow::Cow::Borrowed(ICNS)),
        chosen => spaceport_icons::Icons
            .load(spaceport_icons::app_icon(chosen))
            .ok()
            .flatten(),
    }
}

#[cfg(all(target_os = "macos", feature = "integration-test"))]
pub fn verify_native() -> anyhow::Result<()> {
    use anyhow::Context as _;
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    let mtm = MainThreadMarker::new().context("icon check must run on the main thread")?;
    let application = NSApplication::sharedApplication(mtm);
    // A bundle that declares an icon draws the Dock's artwork from its own
    // catalog, so a build that handed the Dock back reports no image here and
    // what the Dock shows is the bundle's.
    let Some(image) = application.applicationIconImage() else {
        anyhow::ensure!(
            clears(AppIcon::Default, native::declared()),
            "NSApplication has no icon and the bundle declares none"
        );
        eprintln!("ICON native PASS: the bundle draws its own icon"); // i18n: data
        return Ok(());
    };
    let size = image.size();
    if !image.isValid() || size.width != 512. || size.height != 512. {
        anyhow::bail!("invalid native icon: {size:?}");
    }
    eprintln!("ICON native PASS: valid NSApplication image, 512x512 points");
    Ok(())
}
