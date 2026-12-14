# Spaceport icon exploration

## Alternate app icons (#575)

Issue #575 asked for swappable alternate app icons in Settings. Five were drawn
by the built-in image tool on an opaque white field, in the shipped icon's own
style: a rounded square tile with a transparent margin.

| File under `alternates/` | Settings name | Subject |
| --- | --- | --- |
| `green-alien.png` | Green Alien | A close-up green head under a green glow, on a starfield |
| `ufo-saucer.png` | UFO Saucer | A silver saucer above a green beam, between the stars |
| `holiday-winter.png` | Winter Holiday | The rocket in a Santa hat, among snowflakes |
| `holiday-halloween.png` | Halloween | A lit pumpkin in space, a ringed planet near it |
| `astro-cat.png` | Astro-Cat | A black cat in a space helmet, against a neon grid |

`scripts/generate-app-icons.py` cleared each white field to transparency,
placed the tile as the macOS template does, wrote the 1024px master here, and
wrote the 512px copy the app embeds. The generated originals are not checked
in; the masters are, so the embedded copies can be re-derived without them.
The shipped saucer stays the default and keeps its bundled `.icns`.

## Selected nebula saucer

Doctor Biz requested 🛸 instead of the rocket on November 13, 2026.
D68 records that choice. `ufo-nebula.png` is the selected shared master.
The earlier rocket remains a historical reference.

The built-in imagegen tool edited `rocket-nebula.png` after visual inspection.
It replaced the rocket and flame with a silver/ivory disc and teal canopy.
The nebula, orbital accent, rounded tile and transparent outer margins remain.
The result is a 1254×1254 RGBA PNG, inspected before platform regeneration.
Its SHA-256 is `3d2d85e4fe2ff9520a53301181b9c4290a3ec3be9d20de38a5e8110131abce4c`.

The generator embeds these exact bytes in each platform SVG.
Normal and development variants retain their existing masks and margins.
App, installer, catalog and social exports use the same master.
This artwork change does not establish a signed build or public release.

### Saucer edit prompt

Edit target: the referenced Spaceport macOS app icon. Replace the rocket and its engine flame with one bold sculpted flying saucer inspired by the immediately recognizable 🛸 emoji silhouette. Preserve the existing dark violet, indigo and muted cyan nebula tile background, subtle orbital arc and tiny cyan orbital dot, premium tactile 3D style, front-facing square canvas and rounded tile, and transparent outer margins. Saucer: wide satin-aluminum and ivory ceramic disc, a large deep teal glass canopy dome, a clean dark lower lip, a few broad cyan rim lights, one restrained warm coral accent. View the saucer from slightly above and at a small playful tilt so the elliptical disc and domed canopy are unmistakable. Make it large and readable at 32px Dock size, occupying about 70 percent of the tile width. No rocket, fins or flame; no game controller or Apple Games motif. Avoid tiny greebles, alien characters, text, labels, planets, extra spacecraft, starbursts and busy light beams. Keep the saucer's highlights and contact shadow consistent with the original upper-left studio light. Preserve the dark nebula as a secondary lower-contrast surface. One finished app icon, no mockup or presentation board. Maintain real alpha transparency outside the tile. Prefer matching the reference canvas dimensions and outer tile placement.

## Historical rocket exploration

Doctor Biz asked for a much cooler icon after reviewing the flat emoji tile.
`rocket-dimensional.png` is the resulting design preview: a sculpted ivory
rocket, red fins, warm engine plume and cyan accents on a graphite tile.

Generated with the built-in image generation tool, using the initial flat
rocket icon as the edit target. The PNG is 1254×1254 with
an alpha channel. The output was inspected visually; no native app was built
or tested with this earlier variant. D63 selected the later nebula variant below.

## Nebula background variant

`rocket-nebula.png` adds violet, indigo and cyan cloud wisps inside the tile,
following Doctor Biz's request for a more nebula-like background. Generated
with the built-in image generation tool from `rocket-dimensional.png`, then
inspected visually. The rocket remains prominent and the outer margins retain
an alpha channel. Doctor Biz approved this variant with “ship it.” It was
the source under D63 before the D68 saucer; the earlier dimensional image
remains a design reference. Source selection does not establish a new signed
application build or public release.

### Nebula edit prompt

Use case: precise-object-edit. Edit target: referenced Spaceport rocket app icon. Change ONLY the background INSIDE the rounded-square icon tile to be a bit more nebula-like. Preserve the existing rocket exactly: same ivory ceramic body, red nose and fins, satin metal bands, large cyan-highlighted dark porthole, amber/coral engine flame, position, scale, shape, lighting and sharpness. Preserve the rounded-square tile silhouette, bevel, front-facing framing, transparent outer margins, and the subtle orbital arc and little cyan orbital dot. Replace the plain dark graphite tile surface with a tasteful deep-space nebula: soft wisps of violet, indigo and muted cyan interstellar gas, with a restrained touch of magenta, layered smoky depth and just a few very tiny distant stars. Keep the nebula dark, subtle and lower-contrast than the rocket; it should feel like luminous cosmic clouds embedded under the tile surface, not a busy photographic wallpaper. Rocket remains the unmistakable main subject, clean and highly readable at Dock size. No changes to the spacecraft or flame. No text, no letters, no added objects, no planets, no large starbursts. Preserve actual alpha transparency OUTSIDE the tile. Produce one finished square app icon.

## Original generation prompt

Use case: logo-brand / stylized-concept. Edit target: the referenced Spaceport app icon. Redesign it into a much cooler, distinctive, beautifully crafted macOS app icon, retaining the immediately readable playful 🚀 rocket-emoji idea and the diagonal lower-left to upper-right launch. Produce ONE finished square icon, no presentation board. A chunky sculpted ivory ceramic and satin-aluminum rocket with a vermilion red nose and swept red fins, one large dark circular porthole with a crisp cyan reflected highlight. Rich but restrained 3D depth, precise bevels, broad confident shapes, tactile enamel surfaces, elegant modern space-program industrial design. Strong warm amber-to-coral engine plume as a single bold graphic shape, giving thrust and attitude. Rocket fills roughly 72 percent of a dark midnight graphite rounded-square tile. A subtle oversized orbital arc etched into the tile behind the rocket adds a distinctive spaceport/navigation motif, with one small cyan accent, very low contrast so the rocket dominates. Dramatic upper-left studio key light, controlled edge highlights, deep contact shadow, convincing physical depth without photorealistic clutter. The rocket must look excellent and instantly legible as a 32px Dock icon; bold silhouette, generous separation, no tiny mechanical details. Preserve a perfectly square front-facing icon tile, no perspective tilt to the tile itself. Center the rounded tile on the canvas with transparent outer margins matching the reference approximately 10 percent per edge. Real transparent alpha outside the tile. No words, no letters, no numbers, no labels, no stars, no galaxy wallpaper, no UI, no generic neon glow, no extra objects, no watermark. Overall feeling: an iconic little spacecraft you want to click, premium and adventurous.
