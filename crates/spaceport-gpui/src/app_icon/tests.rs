//! `app_icon`'s tests: the artwork the Dock draws, and the style it draws it
//! in.

use super::*;

#[test]
fn bundled_default_hands_the_dock_back_to_the_builds_own_icon() {
    assert!(clears(AppIcon::Default, true));
    assert!(!clears(AppIcon::Default, false));
    for &icon in AppIcon::ALL
        .iter()
        .filter(|icon| **icon != AppIcon::Default)
    {
        assert!(!clears(icon, true), "{}", icon.name());
        assert!(!clears(icon, false), "{}", icon.name());
    }
}

#[test]
#[allow(clippy::expect_used)]
fn every_icon_choice_has_a_512_square_png_the_dock_can_draw() {
    use gpui::AssetSource as _;

    for &icon in AppIcon::ALL {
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

#[test]
fn embedded_icon_is_a_nonempty_1024_square_png() {
    let stable = include_bytes!("../../../../assets/icons/spaceport-icon.png").as_slice();
    let worktree =
        include_bytes!("../../../../assets/icons/spaceport-worktree-1024.png").as_slice();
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

#[cfg(target_os = "macos")]
#[test]
#[allow(clippy::expect_used)]
fn dock_icons_decode_with_all_standard_and_retina_representations() {
    use objc2::AnyThread;
    use objc2_app_kit::NSImage;
    use objc2_foundation::NSData;

    let stable = include_bytes!("../../../../assets/icons/Spaceport.icns").as_slice(); // i18n: data
    let worktree = include_bytes!("../../../../assets/icons/Spaceport-worktree.icns").as_slice(); // i18n: data
    assert_ne!(stable, worktree);
    assert_eq!(
        ICNS,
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

/// The six styles macOS 26's Appearance pane offers, as it records them.
#[cfg(target_os = "macos")]
mod style {
    use super::super::{
        AppIcon,
        appearance::{self, Appearance, Style, Tone},
        render,
    };
    use image::{Rgba, RgbaImage};

    /// What `spaceport-icon`'s palette reads as: one sheet of paper and one
    /// black hole, side by side, both fully opaque.
    fn artwork() -> RgbaImage {
        RgbaImage::from_pixel(2, 1, Rgba([255, 255, 255, 255]))
    }

    /// The same, with the second pixel black.
    fn artwork_with_a_dark_pixel() -> RgbaImage {
        let mut image = artwork();
        image.put_pixel(1, 0, Rgba([0, 0, 0, 255]));
        image
    }

    #[test]
    fn every_style_macos_26_records_is_read() {
        for (theme, style, tone) in [
            ("RegularLight", Style::Regular, Tone::Light),
            ("RegularDark", Style::Regular, Tone::Dark),
            ("TintedLight", Style::Tinted, Tone::Light),
            ("TintedDark", Style::Tinted, Tone::Dark),
            ("ClearLight", Style::Clear, Tone::Light),
            ("ClearDark", Style::Clear, Tone::Dark),
        ] {
            assert_eq!(
                Appearance::parse(theme, false),
                Appearance { style, tone },
                "{theme}"
            );
        }
    }

    /// `Automatic` is the tone that follows the Mac's light or dark appearance:
    /// a Mac that records `TintedAutomatic` draws a tinted alternate in both.
    #[test]
    fn an_automatic_tone_follows_the_macs_appearance() {
        for (theme, style) in [
            ("RegularAutomatic", Style::Regular),
            ("TintedAutomatic", Style::Tinted),
            ("ClearAutomatic", Style::Clear),
        ] {
            assert_eq!(
                Appearance::parse(theme, false),
                Appearance {
                    style,
                    tone: Tone::Light
                },
                "{theme} in a light appearance"
            );
            assert_eq!(
                Appearance::parse(theme, true),
                Appearance {
                    style,
                    tone: Tone::Dark
                },
                "{theme} in a dark appearance"
            );
        }
        assert!(Appearance::parse("TintedAutomatic", false).recolours());
        assert!(Appearance::parse("TintedAutomatic", true).recolours());
        assert!(!Appearance::parse("RegularAutomatic", false).recolours());
    }

    #[test]
    fn a_style_this_build_does_not_know_draws_the_artwork_in_full_colour() {
        for theme in ["", "Regular", "tintedDark", "TintedFuchsia"] {
            assert_eq!(
                Appearance::parse(theme, false),
                Appearance::REGULAR,
                "{theme}"
            );
            assert!(!Appearance::parse(theme, false).recolours(), "{theme}");
        }
        // Only a light tone in the Regular style leaves the artwork alone.
        assert!(!Appearance::parse("RegularLight", false).recolours());
        for theme in [
            "RegularDark",
            "TintedLight",
            "TintedDark",
            "ClearLight",
            "ClearDark",
        ] {
            assert!(Appearance::parse(theme, false).recolours(), "{theme}");
        }
    }

    #[test]
    fn the_accent_follows_the_systems_accent_choice() {
        // No key is the multicolour default, which macOS draws as blue.
        assert_eq!(appearance::accent(None), appearance::accent(Some(4)));
        assert_eq!(appearance::accent(Some(9)), appearance::accent(None));
        let mut chosen: Vec<_> = (-1..=6)
            .map(|value| appearance::accent(Some(value)))
            .collect();
        let offered = chosen.len();
        chosen.sort_unstable();
        chosen.dedup();
        assert_eq!(
            chosen.len(),
            offered,
            "every accent reads as its own colour"
        );
    }

    #[test]
    fn a_tinted_icon_draws_the_artwork_in_the_system_accent() {
        let accent = [0x00, 0x7a, 0xff];
        let tinted = render::styled(
            &artwork_with_a_dark_pixel(),
            Appearance::parse("TintedDark", false),
            accent,
        );
        // The paper keeps its alpha and takes the accent whole.
        assert_eq!(
            *tinted.get_pixel(0, 0),
            Rgba([accent[0], accent[1], accent[2], 255])
        );
        // The hole keeps the plate the dark tone draws on, and its alpha.
        let Rgba([red, green, blue, alpha]) = *tinted.get_pixel(1, 0);
        assert_eq!(alpha, 255);
        assert!(red < 0x30 && green < 0x30 && blue < 0x30, "dark plate");
    }

    #[test]
    fn a_tinted_icon_differs_from_the_artwork_it_styles() {
        let source = alternate();
        for theme in [
            "TintedDark",
            "TintedLight",
            "ClearDark",
            "ClearLight",
            "RegularDark",
        ] {
            let styled =
                render::styled(&source, Appearance::parse(theme, false), [0x00, 0x7a, 0xff]);
            assert_ne!(styled, source, "{theme}");
            assert_eq!(styled.dimensions(), source.dimensions(), "{theme}");
            assert_eq!(
                styled.pixels().map(|pixel| pixel.0[3]).collect::<Vec<_>>(),
                source.pixels().map(|pixel| pixel.0[3]).collect::<Vec<_>>(),
                "{theme} keeps the artwork's alpha"
            );
        }
    }

    #[test]
    fn a_clear_icon_shows_the_plate_through_the_silhouette() {
        let source = artwork();
        let accent = [0x00, 0x7a, 0xff];
        let tinted = render::styled(&source, Appearance::parse("TintedDark", false), accent);
        let clear = render::styled(&source, Appearance::parse("ClearDark", false), accent);
        assert_ne!(tinted, clear);
        assert_ne!(
            *clear.get_pixel(0, 0),
            Rgba([accent[0], accent[1], accent[2], 255])
        );
    }

    #[test]
    #[allow(clippy::expect_used)]
    fn a_styled_icon_encodes_as_a_512_square_rgba_png() {
        let source = alternate();
        let styled = render::styled(
            &source,
            Appearance::parse("TintedLight", false),
            [0x62, 0xba, 0x46],
        );
        let mut encoded = Vec::new();
        styled
            .write_to(
                &mut std::io::Cursor::new(&mut encoded),
                image::ImageFormat::Png,
            )
            .expect("a styled icon encodes");
        assert_eq!(&encoded[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&encoded[16..20], &512_u32.to_be_bytes());
        assert_eq!(&encoded[20..24], &512_u32.to_be_bytes());
        let decoded = image::load_from_memory(&encoded)
            .expect("a styled icon decodes")
            .to_rgba8();
        assert_eq!(decoded.dimensions(), (512, 512));
    }

    /// The embedded 512px artwork of one alternate, as the Dock draws it.
    #[allow(clippy::expect_used)]
    fn alternate() -> RgbaImage {
        use gpui::AssetSource as _;
        let path = spaceport_icons::app_icon(AppIcon::GreenAlien);
        let png = spaceport_icons::Icons
            .load(path)
            .ok()
            .flatten()
            .expect("every alternate has embedded artwork");
        image::load_from_memory(&png)
            .expect("the embedded alternate decodes")
            .to_rgba8()
    }
}
