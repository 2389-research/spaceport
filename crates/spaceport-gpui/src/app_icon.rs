//! The Dock artwork: the saucer every bundle ships, or the alternate the
//! saved config names. Nothing inside the app's windows changes with it.
//!
//! macOS draws it through AppKit, both at launch and when the choice changes
//! while the app runs. Linux and Windows take their icon from the desktop
//! entry and the executable, so the setters here do nothing there.
// i18n: migrated
use spaceport_settings::AppIcon;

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

/// Names the process, and draws `icon` as the Dock's own where the bundle
/// does not already draw it.
#[cfg(target_os = "macos")]
pub fn install(icon: AppIcon) {
    use objc2::MainThreadMarker;
    use objc2_foundation::{NSBundle, NSProcessInfo, NSString};

    let Some(_main_thread) = MainThreadMarker::new() else {
        return;
    };
    NSProcessInfo::processInfo()
        .setProcessName(&NSString::from_str(crate::constants::WINDOW_TITLE));
    // A bundled app draws its own icon from Info.plist, so the shipped choice
    // is already in place; only an alternate replaces it.
    if icon == AppIcon::Default
        && NSBundle::mainBundle()
            .objectForInfoDictionaryKey(&NSString::from_str("CFBundleIconFile"))
            .is_some()
    {
        return;
    }
    apply(icon);
}

#[cfg(not(target_os = "macos"))]
pub fn install(_icon: AppIcon) {}

/// Draws `icon` as the app's own, as the Dock shows it.
#[cfg(target_os = "macos")]
pub fn apply(icon: AppIcon) {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let Some(image) = artwork(icon)
        .and_then(|bytes| NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&bytes)))
    else {
        tracing::error!(
            "Unable to decode the embedded {} icon",
            crate::constants::WINDOW_TITLE
        );
        return;
    };
    // SAFETY: GPUI has initialized AppKit, the main-thread marker gates access,
    // and the setter receives a live, non-null NSImage (never None).
    #[allow(unsafe_code)]
    unsafe {
        NSApplication::sharedApplication(main_thread).setApplicationIconImage(Some(&image));
    }
}

#[cfg(not(target_os = "macos"))]
pub fn apply(_icon: AppIcon) {}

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
    let image = NSApplication::sharedApplication(mtm)
        .applicationIconImage()
        .context("NSApplication has no icon")?;
    let size = image.size();
    if !image.isValid() || size.width != 512. || size.height != 512. {
        anyhow::bail!("invalid native icon: {size:?}");
    }
    eprintln!("ICON native PASS: valid NSApplication image, 512x512 points");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::PNG;

    #[test]
    #[allow(clippy::expect_used)]
    fn every_icon_choice_has_a_512_square_png_the_dock_can_draw() {
        use gpui::AssetSource as _;

        for &icon in spaceport_settings::AppIcon::ALL {
            let path = spaceport_icons::app_icon(icon);
            let png = spaceport_icons::Icons
                .load(path)
                .expect("the icon source reads its own assets")
                .expect("every choice has embedded artwork");
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "{path}");
            assert_eq!(&png[16..20], &512_u32.to_be_bytes(), "{path}");
            assert_eq!(&png[20..24], &512_u32.to_be_bytes(), "{path}");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[allow(clippy::expect_used)]
    fn dock_icons_decode_with_all_standard_and_retina_representations() {
        use objc2::AnyThread;
        use objc2_app_kit::NSImage;
        use objc2_foundation::NSData;

        let stable = include_bytes!("../../../assets/icons/Spaceport.icns").as_slice(); // i18n: data
        let worktree = include_bytes!("../../../assets/icons/Spaceport-worktree.icns").as_slice(); // i18n: data
        assert_ne!(stable, worktree);
        assert_eq!(
            super::ICNS,
            if env!("HERDR_BUILD_WORKTREE") == "1" {
                worktree
            } else {
                stable
            }
        );
        for bytes in [stable, worktree] {
            let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))
                .expect("embedded ICNS must decode in AppKit");
            assert!(image.isValid());
            assert_eq!(image.size().width, 512.);
            assert_eq!(image.size().height, 512.);
            let representations = image.representations();
            assert_eq!(representations.len(), 10);
            for points in [16, 32, 128, 256, 512] {
                for scale in [1, 2] {
                    assert!(
                        representations.iter().any(|rep| {
                            rep.pixelsWide() == points * scale
                                && rep.pixelsHigh() == points * scale
                                && rep.size().width == points as f64
                                && rep.size().height == points as f64
                        }),
                        "missing {points}pt @{scale}x representation"
                    );
                }
            }
        }
    }

    #[test]
    fn embedded_icon_is_a_nonempty_1024_square_png() {
        let stable = include_bytes!("../../../assets/icons/spaceport-icon.png").as_slice();
        let worktree =
            include_bytes!("../../../assets/icons/spaceport-worktree-1024.png").as_slice();
        assert_ne!(stable, worktree);
        for png in [stable, worktree] {
            assert!(png.len() > 33);
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(&png[12..16], b"IHDR");
            assert_eq!(&png[16..20], &1024_u32.to_be_bytes());
            assert_eq!(&png[20..24], &1024_u32.to_be_bytes());
        }
        assert_eq!(
            PNG,
            if env!("HERDR_BUILD_WORKTREE") == "1" {
                worktree
            } else {
                stable
            }
        );
    }
}
