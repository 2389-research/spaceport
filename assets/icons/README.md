# Spaceport icons

## Canonical nebula saucer

The selected source is [`ufo-nebula.png`](../../design/spaceport-icon/ufo-nebula.png).
It is a sculpted silver/ivory 🛸 saucer with a teal canopy over violet and cyan nebula clouds.
OpenAI imagegen replaced the earlier rocket while retaining its nebula tile. The exact prompts are
in [the design notes](../../design/spaceport-icon/README.md). Twemoji provenance
and its CC BY 4.0 license remain in [NOTICE](../../NOTICE) and
[LICENSE-twemoji](LICENSE-twemoji).

`spaceport-avatar.svg` and every platform SVG are generated, self-contained
envelopes embedding the exact approved PNG. The generator removes the master
image's measured transparent padding before applying platform margins and masks.
Do not edit these SVGs or derived raster exports by hand.

Asset filenames use Spaceport. The compiled catalog key `Sheprd` and the
installed bundle filename `Contents/Resources/Sheprd.icns` stay frozen so
`CFBundleIconFile`, `CFBundleIconName` and the installer select the same
artwork.

`spaceport-avatar.png` is the generated 1024×1024 avatar; it has not been uploaded.
This is the full-bleed square export. For a circular profile image, use the inset
Linux artwork below so the crop retains the saucer's full silhouette.
To regenerate only this square export:

```sh
rsvg-convert -w 1024 -h 1024 assets/icons/spaceport-avatar.svg \
  -o assets/icons/spaceport-avatar.png
```

## Platform artwork

| macOS / About | Linux |
| --- | --- |
| <img src="spaceport-icon.png" width="128" height="128" alt="Spaceport saucer on a nebula tile"> | <img src="spaceport-linux.svg" width="128" height="128" alt="Spaceport saucer on a nebula circle"> |

| Output | Use |
| --- | --- |
| `spaceport-icon.{svg,png}` | Rounded desktop tile and About image |
| `spaceport-icon-badge.{svg,png}` | README tile with a notification badge |
| `spaceport-icon-square.{svg,png}` | Full-bleed square artwork |
| `spaceport-linux{,-worktree}.svg` | Circular Linux desktop icons |
| `Spaceport{,-worktree}.icns` | Multi-resolution macOS icons |
| `Spaceport{,-worktree}.car` | macOS 26+ Icon Composer catalogs |
| `Spaceport{,-worktree}.ico` | Windows executable / installer icons |
| `spaceport-worktree-1024.png`, `spaceport-square-worktree-1024.png` | Development About / square exports |
| `app-icon-*.png` | Alternate app icons: the Settings picker's previews, and macOS's Dock icon |
| `windows/wizard{-small,}-*.png` | Inno Setup page artwork |

Worktree builds add a berry rim (`#df4b62`) to distinguish development builds.
The approved image bytes and colors stay the same in both variants.

## Alternate app icons

Settings > General offers six app icons: the shipped saucer and five
alternates. `app-icon-default.png` is a 512px export of `spaceport-icon.png`;
the other five are the checked-in 512px copies of the 1024px masters under
[`design/spaceport-icon/alternates`](../../design/spaceport-icon/alternates).
Each is embedded in `spaceport-icons`, which serves the Settings picker's cards,
and macOS decodes the same bytes into its Dock icon. The default choice hands
the Dock back to the bundle's compiled catalog, so its representation is the
shipped artwork again.
Linux and Windows take their icon from the desktop entry and the executable, so
a choice there changes nothing visible until those inputs catch up.

Every alternate was drawn by the built-in image tool on an opaque white field.
The generator clears that field, places the tile as the macOS template does
(824px inside a 1024px canvas), writes the master, and quantizes the 512px copy
the app embeds. Run it from the repository root:

```sh
python3 scripts/generate-app-icons.py PATH_TO_GENERATED_SOURCES
```

It needs Pillow and `pngquant`. `PATH_TO_GENERATED_SOURCES` holds the files the
script's `SOURCES` table names; the generated originals are not checked in.
The same script writes the Home Screen icon's Dark and Tinted appearances, and
`--mobile` writes those two alone.

### System icon styles

macOS 26 draws the Dock icon in the style *System Settings → Appearance → Icon
& widget style* names — Regular, Dark, Tinted, or Clear — and records it in the
global defaults under `AppleIconAppearanceTheme`, with the tint in
`AppleAccentColor`. The system styles the shipped choice from the bundle's
compiled catalog and needs nothing from the app; the app sets no image at all
there, so switching back to the default choice restores that catalog's rendering
at once.

An alternate reaches the Dock as one flat image, so `crates/spaceport-gpui/src/app_icon`
recolours it for the recorded style and accent: Tinted and Clear draw one
silhouette in the accent over the style's plate, and the dark tone deepens the
artwork onto it. The image is drawn again when that style or accent changes, so
the Dock follows the setting without a relaunch.

`mobile/apple/Assets.xcassets/AppIcon.appiconset` names three appearances for
iOS 18 and later: `Spaceport.png` for the default style, `Spaceport-dark.png`,
and the monochrome `Spaceport-tinted.png` iOS tints in the user's colour.

### Regeneration

Install `librsvg` (`brew install librsvg`) and Xcode 26 or newer on macOS,
then run `just icons`. Assets are checked in; ordinary builds need no renderer.
The individual steps, in order, are:

```sh
python3 scripts/generate-linux-icons.py
python3 scripts/generate-windows-icons.py
python3 scripts/generate-installer-images.py
swift scripts/generate-icons.swift
swift scripts/check-icons.swift
just check-artwork
```

The Python SVG generator derives the avatar and rounded, circular, square and
badge artwork from the approved PNG. The Swift generator renders each native
resolution and packages the macOS files.
Social sources and exports are generated by `python3 assets/branding/generate.py`.

### macOS sizing and catalogs

The flattened `.icns` follows Apple's macOS Sequoia production template:

| Canvas (px) | Tile (px) | Margin per side (px) |
| --- | --- | --- |
| 16 | 14 | 1 |
| 32 | 28 | 2 |
| 64 | 52 | 6 |
| 128 | 104 | 12 |
| 256 | 206 | 25 |
| 512 | 412 | 50 |
| 1024 | 824 | 100 |

Both variants have 1x and Retina 2x representations for logical sizes 16, 32,
128, 256, and 512. The embedded 1024px About image has the same 100px margin.
`check-icons.swift` checks every representation after extracting the `.icns`.

On macOS 26+, bundles ship the selected `.car` as `Contents/Resources/Assets.car`,
under icon name `Sheprd` for both variants. Icon Composer uses the canonical
full-bleed saucer PNG as a raster layer, with glass, specular effects,
translucency, and shadows disabled. macOS supplies the outer mask. The bundle's
display name is Spaceport and executable is `spaceport`; development builds and
signed previews retain their separate Spaceport bundle identities.

### Linux and Windows

The Linux circle is 896px across, with a 64px transparent margin on the 1024px
canvas. The artwork is inset within that circle to keep the saucer clear
of the crop. Packaging selects the normal or worktree SVG; the `.desktop` entry and
installed icon lookup name must agree. Desktops may cache or theme the icon.
`just icons-linux` needs only Python's standard library.

The Windows `.ico` contains PNG entries at 16, 20, 24, 32, 40, 48, 64, and
256px, each rendered from the rounded tile. `just icons-windows`
regenerates these and the installer images. It needs Python and `rsvg-convert`
(use WSL on Windows). The installer image generator also supports `resvg`.

## Interface and service marks

`plus.svg`, `close.svg`, `pencil.svg`, `trash.svg`, `chevron-up.svg`,
`chevron-down.svg`, `git-branch.svg`, `sessions.svg`, `file.svg`,
`zoom.svg`, the `window-*.svg` controls, `pull-request.svg`,
`user.svg`, `cpu.svg`, and `brain.svg` are original
interface artwork.
GPUI renders these as masks tinted by the current theme.

`error.svg` and `pass.svg` are unchanged Codicons from Microsoft's
vscode-codicons, under CC BY 4.0; `LICENSE-codicons` has the source revision,
license, and trademark notice.

## Sidebar agent marks

Each `agent-<label>.svg` is named after the external Herdr daemon's canonical
`agent_label` identifier, not an editable display label. The `agent_icons!`
table in `crates/spaceport-icons/src/icons.rs` maps them; unknown, empty, and missing
identities use `agent-generic.svg`.

| Label | Source |
| --- | --- |
| `pi` | Lobe Icons `pi.svg` (Pi Agent, pi.dev) |
| `claude` | Lobe Icons `claude.svg` |
| `codex` | Lobe Icons `openai.svg` |
| `gemini` | Lobe Icons `gemini.svg` |
| `cursor` | Lobe Icons `cursor.svg` |
| `devin` | Lobe Icons `devin.svg` |
| `agy` | Lobe Icons `antigravity.svg` |
| `cline` | Lobe Icons `cline.svg` |
| `mastracode` | Lobe Icons `mastra.svg` |
| `opencode` | Lobe Icons `opencode.svg` |
| `copilot` | Lobe Icons `githubcopilot.svg` |
| `kimi` | Lobe Icons `kimi.svg` |
| `kiro` | Lobe Icons `kiro.svg` |
| `amp` | Lobe Icons `amp.svg` |
| `grok` | Lobe Icons `grok.svg` |
| `hermes` | Lobe Icons `hermesagent.svg` |
| `kilo` | Lobe Icons `kilocode.svg` |
| `qodercli` | Lobe Icons `qoder.svg` |
| `qwen` | Lobe Icons `qwen.svg` |
| `muse` | Lobe Icons `meta.svg` (Meta's mark; Muse Code has no redistributable mark) |
| `omp`, `droid`, `letta`, `maki` | Original lettermarks (O, D, L, M) |
| generic | Original terminal artwork |

Lobe Icons marks are MIT licensed; attribution and the full license are in
[NOTICE](../../NOTICE), shipped with releases. Their SVG wrappers were reduced
to 24px `currentColor` masks and titles removed; paths are unchanged. The original
lettermarks and generic terminal glyph use this project’s Apache-2.0 license.

The desktop sidebar uses full-color product marks where available. The files
in `brand/` for Antigravity, Codex, Devin, Gemini, Kimi, Kiro, Meta, and Qoder
come from the corresponding `*-color.svg` in [Lobe Icons](https://github.com/lobehub/lobe-icons/tree/05260484d9f4de68f90cc87a634ae68fa4043efd/packages/static-svg/icons).
Kimi and Qoder keep their colored detail over the theme’s monochrome mark.
Amp, Claude, Cline, Kilo Code, and Qwen use their brand colors on the existing masks.

The sidebar also uses the [oh-my-pi favicon](https://github.com/can1357/oh-my-pi/blob/eded751bee10cedac1df7ace6616b8d2cf121a8a/packages/collab-web/public/favicon.svg),
the [Maki favicon](https://github.com/tontinton/maki/blob/57b0a869aefc5afb81a9642cbdf33831b209f410/site/favicon-32x32.png),
and the existing Factory mark in `providers/factory.svg` for Droid.
Letta retains its original lettermark in [Letta Code’s accent color](https://github.com/letta-ai/letta-code/blob/4d5928b1d0c80790cca0de1a57745c7268ea157c/src/cli/components/colors.ts).
Monochrome marks and unknown agents follow the row’s ink.
