#!/usr/bin/env python3
# ABOUTME: Derive the alternate app icons the embedded artwork ships.
# ABOUTME: Mask each generated tile, keep its master, write the 512px copies.
# ABOUTME: Write the Dark and Tinted appearances of the iOS Home Screen icon.
"""Write the alternate app icons `assets/icons/app-icon-*.png`.

Each alternate was drawn on an opaque white field. This clears that field
to transparency, places the tile where the macOS template puts the shipped
saucer (824px inside a 1024px canvas, 100px a side), keeps the 1024px master
under `design/spaceport-icon/alternates/`, and writes the 512px copy the app
embeds for the Dock and the Settings picker.

The default icon is drawn from the shipped `spaceport-icon.png`, so every
choice in the picker is a 512px image.

It also writes the Dark and Tinted appearances iOS 18 and later draw the
Home Screen icon in, beside the default one in the mobile app icon set.

    python3 scripts/generate-app-icons.py PATH_TO_SOURCE_DIR
    python3 scripts/generate-app-icons.py --mobile

`PATH_TO_SOURCE_DIR` holds the generated files SOURCES names, and is read only
for the alternates; `--mobile` writes the Home Screen icon's appearances alone.
Both need Pillow, and pngquant to quantize the copies the app embeds.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
ICONS = ROOT / "assets" / "icons"
MASTERS = ROOT / "design" / "spaceport-icon" / "alternates"
MOBILE = ROOT / "mobile" / "apple" / "Assets.xcassets" / "AppIcon.appiconset"
# The macOS template: an 824px tile centred on 1024, 100px a side.
CANVAS = 1024
TILE = 824
EMBEDDED = 512
# How far from pure white a margin pixel may be and still count as margin.
WHITE = 40
# The value the flood fill leaves on the white field it reached.
REACHED = 128
# How far the Dark appearance deepens the icon's field, at its darkest.
TOWARD_BLACK = 0.45

# Each alternate: the name its app icon key is written with, and the
# generated file it was drawn to.
SOURCES = {
    "green-alien": "img_01M9TRX634G0X0QYRJP1NMP87M.png",
    "ufo-saucer": "img_01M9TRX5GTEP4MTXGN29AXTDN6.png",
    "holiday-winter": "img_01M9TRX7FDAB57AD1Q9SFTWGHH.png",
    "holiday-halloween": "img_01M9TRX4C8A3XQ2X0HF2ZZJJR2.png",
    "astro-cat": "img_01M9TRX6SJS5EVD933ZGWTV684.png",
}


def cleared(picture: Image.Image) -> Image.Image:
    """The picture with the white field around its tile turned transparent.

    Only white the corners reach is cleared, so a highlight inside the tile,
    such as the winter rocket's hat trim, keeps its place.
    """
    rgba = picture.convert("RGBA")
    white = rgba.convert("L").point(lambda value: 255 if value >= 255 - WHITE else 0)
    reached = white.copy()
    for corner in [(0, 0), (CANVAS - 1, 0), (0, CANVAS - 1), (CANVAS - 1, CANVAS - 1)]:
        ImageDraw.floodfill(reached, corner, REACHED, thresh=0)
    keep = reached.point(lambda value: 0 if value == REACHED else 255)
    rgba.putalpha(ImageChops.multiply(rgba.getchannel("A"), keep))
    return rgba


def tile(picture: Image.Image) -> Image.Image:
    """`picture`, cleared, trimmed and placed as the template's tile."""
    trimmed = cleared(picture)
    trimmed = trimmed.crop(trimmed.getbbox())
    scaled = trimmed.resize((TILE, TILE), Image.LANCZOS)
    canvas = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    offset = (CANVAS - TILE) // 2
    canvas.paste(scaled, (offset, offset), scaled)
    return canvas


def write(picture: Image.Image, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    picture.save(path, "PNG", optimize=True)
    print(f"{path.relative_to(ROOT)} {path.stat().st_size // 1024} KiB")


def quantize(path: Path) -> None:
    """Shrink an embedded copy to a palette the Dock cannot tell from it."""
    pngquant = shutil.which("pngquant")
    if pngquant is None:
        print(f"{path.relative_to(ROOT)} left at full colour: pngquant is not installed")
        return
    subprocess.run(
        [pngquant, "--quality", "70-95", "--speed", "1", "--strip", "--force", "--output", str(path), str(path)],
        check=True,
    )
    print(f"{path.relative_to(ROOT)} {path.stat().st_size // 1024} KiB quantized")


def alternates(sources: Path) -> None:
    """Write every choice the Settings picker offers."""
    for name, source in SOURCES.items():
        master = tile(Image.open(sources / source))
        write(master, MASTERS / f"{name}.png")
        embedded = ICONS / f"app-icon-{name}.png"
        write(master.resize((EMBEDDED, EMBEDDED), Image.LANCZOS), embedded)
        quantize(embedded)
    shipped = Image.open(ICONS / "spaceport-icon.png").convert("RGBA")
    default = ICONS / "app-icon-default.png"
    write(shipped.resize((EMBEDDED, EMBEDDED), Image.LANCZOS), default)
    quantize(default)


def deepened(picture: Image.Image) -> Image.Image:
    """The icon drawn for the Home Screen's Dark appearance.

    iOS darkens an icon's field and leaves its subject at its own lightness.
    Each pixel is scaled by how dark it already was, so the field deepens
    toward black and the artwork on top of it barely moves.
    """
    table = [
        round(255 * (1 - TOWARD_BLACK * (1 - value / 255) ** 2)) for value in range(256)
    ]
    shade = picture.convert("L").point(table)
    return Image.merge(
        "RGB", [ImageChops.multiply(band, shade) for band in picture.split()]
    )


def monochrome(picture: Image.Image) -> Image.Image:
    """The icon drawn for the Home Screen's Tinted appearance.

    iOS tints a monochrome icon in the colour the user picked, so the artwork
    keeps its own lightness and loses its hues.
    """
    lightness = picture.convert("L")
    return Image.merge("RGB", (lightness, lightness, lightness))


def mobile_styles() -> None:
    """Write the appearances the mobile app icon set names."""
    source = Image.open(MOBILE / "Spaceport.png").convert("RGB")
    write(deepened(source), MOBILE / "Spaceport-dark.png")
    write(monochrome(source), MOBILE / "Spaceport-tinted.png")


def main(argv: list[str]) -> int:
    if argv == ["--mobile"]:
        mobile_styles()
        return 0
    if len(argv) != 1:
        sys.exit(__doc__)
    alternates(Path(argv[0]))
    mobile_styles()
    return 0


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1:]))
