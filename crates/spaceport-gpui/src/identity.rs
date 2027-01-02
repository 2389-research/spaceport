// ABOUTME: The session identity's model: owner keys, labels, states, requests, the two sizes and the art.
// ABOUTME: Holds GPUI types only in `sign`, `paint`, `waybill` and `sprite`, which draw what the model already decided.
//!
//! The session identity of PRD Draft 2.0 (§04, §05, §09, §10–§12, §15, §26) as
//! logic and Callsign's painter: no preference, no window and no motion. Each
//! module does one job, and every later slice reads them instead of recomputing
//! them.
//!
//! - [`hash`] turns an owner's scope and opaque ID into the owner hash `H`,
//!   and into the detail seed `D` for one treatment. The tuple
//!   `["sp-id-v1",scope,id,salt]` is encoded exactly as `JSON.stringify`
//!   writes it, so every client hashes the same bytes.
//! - [`permutation`] turns a treatment number into the five-element
//!   permutation `P`, and from an accepted dye index `R` into the renderer
//!   inputs `F`, `C`, `E` and `D`.
//! - [`allocator`] gives one owner one accepted slot for its lifetime: the
//!   probe from `H`, the saved record and the occupancy of every slot now
//!   held. 20 owners take 20 distinct forms; after that a form may repeat,
//!   and a full workspace keeps its text and its fallback art.
//! - [`owner`] turns a pane on either backend into one typed owner key: Herdr 1
//!   reads its agent record and Core reads its own terminal address, and the
//!   two key types never convert into one another.
//! - [`label`] is ID-01's precedence for the label a reader sees, read from the
//!   records the sidebar paints, and [`collision`] is ID-02's base-32 suffix
//!   telling two alike labels apart, allocated for the window lifetime.
//! - [`state`] is ID-03's one decision: given the presented frame's proof, the
//!   requested and committed owners, the connection and the corner's other
//!   claimants, which of the five states the corner is in, the one thing it
//!   paints and whether that may animate.
//! - [`request`] is ID-04's local generation: when it advances, and the
//!   predicate that discards a lookup, an art completion or a pointer release
//!   that comes back for a window that has moved on.
//! - [`display`] composes one identity at each of the two sizes VS-02 asks for,
//!   so a density change repaints the same resolved facts, and [`measure`] fits
//!   a list to the room a pane leaves by measuring its text, giving back the
//!   plate, the box the mark is clipped to and the hit geometry in one result.
//! - [`fit`] is LY-01's ladder over the rungs [`measure`] can place, LY-02's
//!   restore window and LY-03's yield to whatever surface holds the corner: a
//!   value over the room, the corner and the clock that answers which rung the
//!   window draws.
//! - [`gesture`] is what a reader does to that rung without a keystroke
//!   reaching the pane: the click that folds it, Peek's hold, Hide, the timed
//!   reveal, the fold IN-02 keeps across session changes and the tooltip's
//!   dwell. A value over the pointer and the caller's clock, holding no
//!   preference.
//! - [`signs`] is §26's table of the 24 published sign paths, indexed directly by
//!   `sign`, and [`outline`] reads one into contours and fits its 32-unit view
//!   box into the mark's box without stretching. Data and plain geometry: no
//!   file is read, because the painter runs on the UI thread.
//! - [`sign`] builds the path those contours draw for GPUI, filled by the
//!   even-odd rule that keeps a hole a hole, and caches it per window, sign and
//!   box inside [`cache`]'s ceilings.
//! - [`cache`] is MT-02's artwork memory: 8 MiB for one window and 32 MiB for
//!   the process, counting the CPU buffer and the GPU allocation of what is
//!   held, least recently used out.
//! - [`handoff`] is MT-01's density travel: the plate between the tab and the
//!   full shape over 195 ms out and 155 ms back on `(0.16, 1, 0.3, 1)`, whose
//!   copy swaps once at 48 ms so no frame shows two identities or none. A value
//!   over the measurement and the caller's instant.
//! - [`degrade`] is MT-02's order under load: the trail behind the moving edge,
//!   then the cadence it asks for, then the decorative motion, and last the
//!   session's material for the theme's own opaque surface — while the plate,
//!   its words and the pointer's press stay exactly where they were.
//! - [`palette`] is §15's colour: the 20 session dyes, Callsign's ground and its
//!   two inks, and the colour modes that re-derive them from the design's own
//!   tonal values, so a session never differs by hue alone.
//! - [`paint`] draws that plate, box and list as Callsign builds it: the washed
//!   plate, the sign in the dye on its opaque stock, the folded tab's bare
//!   silhouette and the shared text path. It holds GPUI types with [`sign`] and
//!   decides nothing — every colour, size and form was decided before it was
//!   called — and it moves nothing: the reveal, the fold handoff and the working
//!   bars are later slices'.
//! - [`waybill`] is treatment 02's drawing (PRD §27): a 376 × 103 px ticket
//!   with an 88 px stub carrying the two-digit ordinal above a 62 × 15 px
//!   barcode, and a 20 px die cut in the folded tab. Its marks are frozen:
//!   every glyph and bar comes from the owner's hash and the renderer inputs.
//!   [`display::Style`] selects it for treatment 02, and Callsign for every
//!   other treatment this build does not draw.
//! - [`orrery`] is treatment 03's drawing (PRD §28): a 381 × 118 px dark sky
//!   with a ringed globe and its folded tab's orb.
//! - [`sprite`] is treatment 04's drawing (PRD §29): a 368 × 103 px stepped
//!   dark chassis with a mirrored 21-cell creature on the physical left,
//!   5 × 7 bitmap project lettering (native shaping for a whole unsupported
//!   run) and a monospaced host line. It bobs by one cell and blinks for
//!   180 ms every 3.8 s while the agent works, and freezes with eyes open
//!   otherwise.
//! - [`silk`] is treatment 05's drawing (PRD §30): a 405 × 118 px frosted
//!   plate with a ribbon of cubic curves and the folded tab's sine strokes.
//! - [`pennant`] is treatment 06's drawing (PRD §31): a 340 × 89 px plate with
//!   a notched left edge and a flag cloth of dye and pale ink in a 111 × 108
//!   field.
//! - [`punchcard`] is treatment 07's drawing (PRD §32): a 380 × 104 px warm
//!   stock card with a ruled title area, host code and a 45 × 3 hole matrix.
//! - [`relief`] is treatment 08's drawing (PRD §33): a 400 × 116 px dark
//!   plate with a nested-contour map and its survey ring.
//! - [`departures`] is treatment 09's drawing (PRD §34): a 379 × 92 px dark
//!   board with split-flap project cells, the host on its lower rail, an arrow
//!   in its housing and six lamps at two steps a second.
//! - [`twopass`] is treatment 34's drawing (PRD §59, Atlas `volumeArt`
//!   `ix = 18`): a 375 × 106 px two-ink plate with a solid dyed disc, a 517-dot
//!   graduated halftone, knockout stripes swinging ±6 units at 0.84 rad/s, and
//!   the folded tab's two offset discs and paper lines.
//! - [`waterfall`] is treatment 10's drawing (PRD §35): a 372 × 112 px dark
//!   spectrum plate with 122 frequency columns in a reserved lower strip, five
//!   meter marks beside the heading and a white playhead that sweeps them in
//!   four seconds.
//! - [`exlibris`] is treatment 11's drawing (PRD §36): a 344 × 100 px bookplate
//!   with a double hairline frame, a seal of 32 overlapping ellipses at (55, 54)
//!   and a central rosette knocked out of the dyed disc; its engraving is
//!   still.
//! - [`gridline`] is treatment 12's drawing (PRD §37): a 367 × 92 px racing
//!   plate with its leading edge cut 7%, a slanted number panel sheared by
//!   −0.23, `F`'s livery strokes and vertical bars, a `1 + C`-track racing
//!   stripe and a folded grid sheared by −0.19; its livery is fixed.
//! - [`truss`] is treatment 13's drawing (PRD §38): a 383 × 116 px exploded
//!   axonometric of four isometric plates around x = 68 with back rims,
//!   vertical hatching, `C`'s dyed top face reversed in the ground and a
//!   breathing pitch of at most 1.9 units around 20; its folded tab stacks
//!   four diamonds with the selected one filled.
//! - [`rosewindow`] is treatment 14's drawing (PRD §39): a 370 × 111 px
//!   stained-glass plate with a 56 px rounded nose, a 50-unit rosette at
//!   (57, 54) of `F`'s sectors split into lead-lined facets whose brightness
//!   fades at 0.7 rad/s, the leadwork spokes and `C`'s boss, and the folded
//!   tab's 26 px rosette at rest.
//! - [`cassette`] is treatment 15's drawing (PRD §40): a 386 × 114 px tape
//!   plate with a paper label of two dyed stripes, a dark recessed window of
//!   two reels turning at 0.88 rad/s and nine lamps, and the folded tab's
//!   single reel at rest.
//! - [`primary`] is treatment 16's drawing (PRD §41): a 362 × 104 px plate with
//!   a 96 × 88 framed study at the left, four quadrants of stock, dye and
//!   contrasting ink, the five forms (`F`) with their four cuts (`C`), the
//!   little rule turning at 0.84 rad/s on the lower disc, and the folded tab's
//!   heavy baseline with its square bites.
//! - [`international`] is treatment 17's drawing (PRD §42): a 336 × 96 px
//!   square Swiss-typographic plate with the host oversized at the left, the
//!   project under it, a full-height 90 px dye block on the right carrying the
//!   reversed ordinal and `F`'s × `1 + C` rule matrix, a short registration bar
//!   with a narrow knockout moving through it at 12 px/s, and the folded tab's
//!   25 × 22 matrix at rest.
//! - [`broadside`] is treatment 18's drawing (PRD §43): a 390 × 108 px
//!   Constructivist plate following the Atlas `volumeArt` `ix = 2` branch, with
//!   a 52 px dyed disc, an ink slab, a dye band, a −0.172 radian ink title box
//!   holding the host, 1 + F shards rotated by F's angle and 0.73C, a caption
//!   with the code, a moving paper wedge and the folded tab's shards in a
//!   20-unit square.
//! - [`confetti`] is treatment 19's drawing (PRD §44, Atlas `volumeArt`
//!   `ix = 3`): a 366 × 105 px Memphis plate with a yellow 70-unit dot rail,
//!   a tilted paper label over the field, a bobbing motif with `C`'s backing,
//!   six slanted lines and a zigzag and cropped companion disc at the far end,
//!   and the folded tab's 28-unit mini `confetti(14, 14, 11)`.
//! - [`afterimage`] is treatment 20's drawing (PRD §45): a 379 × 108 px
//!   op-art plate with a warped checker field under a 240 × 84 opaque pill
//!   nameplate, the oversized host above the project and ordinal line, and the
//!   folded tab's rotated `F + 2` checker.
//! - [`interchange`] is treatment 21's drawing (PRD §46, Atlas `volumeArt`
//!   `ix = 5`): a 399 × 101 px plate with a 28-unit `stopIcon(43, 40, 28)` and
//!   its `F` arrow ahead of the 41 px host, a separate ordinal at the far end,
//!   an edge-to-edge route with six ringed stops and a marker travelling it at
//!   50 units a second, and the folded tab's mini `stopIcon(14, 14, 13)`.
//! - [`float`] is treatment 31's drawing (PRD §56, Atlas `volumeArt`
//!   `ix = 15`): a 346 × 92 px Aqua glass plate with a 40-unit lens and its
//!   vertical gradients, `C`'s clear, dark, light or heavy dark rim, a rotating
//!   specular ellipse, `F`'s one-to-five dimples and five rising bubbles, and
//!   the folded tab's mini lens with a single centred or radius-6 dimple
//!   arrangement.
//! - [`flyback`] is treatment 22's drawing (PRD §47): a 370 × 116 px
//!   mechanical chronograph with a metallic 55-unit bezel centred at (60, 58),
//!   60 ticks, `1 + F` subdials on radius 25 from noon, the fixed hand at
//!   `0.67 + C·π/2` and a sweep hand turning at 0.77 rad/s, and the folded
//!   tab's 12-unit rim at rest.
//! - [`contactsheet`] is treatment 23's drawing (PRD §48): a 387 × 109 px 35 mm
//!   film plate with two sprocket-hole rows, a 121 × 70 picture aperture of
//!   sky, sun, three terrain bands, `1 + F` trees and 680 fixed grain
//!   particles, a 26-unit glint sweeping the aperture at 41 units a second, and
//!   the folded tab's mountain, sun and `C` knockout bands.
//!
//! - [`phaseportrait`] is treatment 25's drawing (PRD §50): a 386 × 108 px
//!   analog oscilloscope with a 119 × 94 scope, a ten-by-eight graticule and
//!   crossed axes, a 401-point phase curve of `F`'s frequency pair shaped by
//!   `C`'s amplitudes and phase, a bright point with a fading tail moving at
//!   0.91 rad/s, and the folded tab's 121-point curve.
//! - [`herbarium`] is treatment 26's drawing (PRD §51): a 374 × 114 px
//!   botanical cyanotype on its dark `#063a8a` stock with 1150 fixed
//!   speckles, a fan of `F`'s `[1, 2, 3, 5, 4]` stems turned by `C` and
//!   carrying their leaf pairs, a fine foreground sprig swaying 0.06 radians
//!   at 1.25 rad/s, and the folded tab's stems converged at (14, 27).
//! - [`breakwater`] is treatment 27's drawing (PRD §52, Atlas `volumeArt`
//!   `ix = 11`): a 392 × 116 px Japanese woodblock plate with a dyed sun at
//!   `(263 + 22F, 34 + 4F)`, six crests in the deep ink with four paper arcs
//!   each, a two-row foreground sea sliding at 0.9 rad/s, and the folded tab's
//!   sun and `1 + C` sine lines.
//! - [`bower`] is treatment 28's drawing (PRD §53, Atlas `volumeArt`
//!   `ix = 12`): a 393 × 116 px Arts and Crafts plate with a 60-tile botanical
//!   field, a paper label of solid ground behind the centred project and host
//!   lines with a double gold border, two medallions whose blossoms swing, and
//!   the folded tab's mini flower of `3 + F` outer discs and `C`'s centre.
//! - [`goldseam`] is treatment 29's drawing (PRD §54, Atlas `volumeArt`
//!   `ix = 13`): a 368 × 104 px kintsugi plate clipped by `.folio.t28`, 63
//!   glaze speckles and `F + 2` main repairs with three stray boundary seams
//!   of the dyed gold, a glint of radius 15 along the long diagonal, and the
//!   folded tab's `F + 2` cracks.
//! - [`fairisle`] is treatment 30's drawing (D3.30, Atlas `volumeArt`
//!   `ix = 14`): a 374 × 108 px knitted plate with a 62 × 18 stitch field, a
//!   bright stitch walking its top band at 8 columns a second, and the folded
//!   tab's mini star.
//! - [`cutpaste`] is treatment 32's drawing (PRD §57, Atlas `volumeArt`
//!   `ix = 16`): a 390 × 108 px torn-zine plate with the `.folio.t31` clip-path,
//!   2400 grain boxes and a tilted accent band of 1820 halftone dots, the host
//!   cut onto rotated paper slips from `D`'s Park-Miller stream, a paper project
//!   strip, an ink burst of `F`'s points and `C`'s inner radius carrying the
//!   ordinal, a flexing underline, and the folded tab's turned ink square with a
//!   paper burst reversed out of it.
//! - [`palace`] is treatment 33's drawing (D3.33, Atlas `volumeArt`
//!   `ix = 17`): a 390 × 117 px stepped marquee plate with `1 + C` frames, two
//!   five-bar fans, the centred host above the project and ordinal line and a
//!   chase of 29 bulbs at eight steps a second, and the folded tab's mini fan
//!   with `C` dark crossbands and its inset accent outline.
//! - [`rasterrush`] is treatment 35's drawing (D3.35, Atlas `volumeArt`
//!   `ix = 19`): a 404 × 117 px demoscene plate with a dyed sunset, a striped
//!   47-unit sun, 55 seeded stars, a paper ridge, a perspective grid below
//!   y = 83, a chrome host sheared by −0.19 and its scrolling lines and glint,
//!   and the folded tab's striped 13-unit sun.
//! - [`windowshade`] is treatment 36's drawing (D3.36, Atlas `vintageArt`
//!   `i = 0`): a 342 × 102 px Mac OS 9 platinum window with six paired title
//!   rules interrupted by the centred project, two 15-unit title squares and
//!   the trailing shade bar, a raised sheet holding the desktop icon, the
//!   oversized host, the ordinal and the folder panel, and a 5 × 5 activity
//!   light that blinks at 4 rad/s; its folded tab is a rolled-up title strip
//!   with a leading icon, a centred title capped at 107 units and a trailing
//!   shade square.
//! - [`networkneighbor`] is treatment 37's drawing (D3.37, Atlas `vintageArt`
//!   `i = 1`): a 359 × 108 px Windows 95 plate with a raised gray frame, a
//!   solid deep-dye title bar carrying the primary icon over its light well
//!   and the project in white, the three window controls, a connection diagram
//!   of the primary and `(F + 2) mod 5` companion desktop objects, the host and
//!   ordinal lines, a 21-segment activity channel with a travelling highlight
//!   and a travelling data block; its folded tab is a rolled-up strip with the
//!   primary icon over its 22-unit light well, the key from x = 28 and a
//!   reserved right bevel.
//! - [`workbench`] is treatment 38's drawing (D3.38, Atlas `vintageArt`
//!   `i = 2`): a 378 × 106 px AmigaOS 1.3 blue drawer with a thick two-tone
//!   white frame, pale title rail, left gadget well, two depth gadgets and a
//!   right-hand vertical scroller, the primary desktop object at 2.4×, the
//!   double-height host, the small UNIT line and an eight-segment busy wheel
//!   turning at 2 rad/s; its folded tab is the white mini strip with a leading
//!   26 px object box, a dark title column and the paired trailing gadget.
//! - [`tracker`] is treatment 39's drawing (D4.39, Atlas `vintageArt` `i = 3`):
//!   a 326 × 100 px BeOS plate whose asymmetric dyed tab carries the host, a
//!   beveled depth square and a stepped depth gadget above a wider recessed
//!   document holding the desktop icon, the project and the ordinal, with three
//!   corner rules and a 4 × 13 three-bar activity meter that steps at 4 rad/s;
//!   its folded tab is the dyed strip with a 23 × 26 object well, the mini icon
//!   and the trailing depth gadget.
//! - [`pinstripe`] is treatment 40's drawing (D3.40, Atlas `vintageArt`
//!   `i = 4`): a 370 × 113 px Mac OS X 10.0 pinstriped sheet with a three-stop
//!   title ramp and its white rules, three glass lamps, a polished glass tab
//!   button, a centred 186-unit project, the session's glass beads at (45, 65)
//!   in `C`'s housing and `F`'s arrangement, the oversized host and ordinal and
//!   a barber pole scrolling at 19 units a second; its folded tab is a silent
//!   strip with the same beads at 1.24 and a title capped at 119 units.
//! - [`professional`] is treatment 41's drawing (PRD §66, Atlas `vintageArt`
//!   `i = 5`): a 373 × 111 px Windows 2000 plate with a warm gray chassis, a
//!   graduated title rail holding the primary machine in its icon well, the
//!   title line and three window controls, a white document with a navy nav
//!   strip, the oversized host, three separator rules, the primary and
//!   secondary machines and eight signal bars that vary at 2 rad/s, a
//!   three-part status rail and a corner grip; its folded tab is a rolled-up
//!   strip with an icon well, a centred title capped at 111 units and one
//!   control bevel.
//! - [`workplace`] is treatment 42's drawing (D4.42, Atlas `vintageArt`
//!   `i = 6`): a 370 × 118 px OS/2 Warp 3 notebook with a violet title bar and
//!   system button, a sunken notebook page carrying the host and ordinal, three
//!   labelled side index tabs, a binding of punched holes and rings, a desktop
//!   icon selected by `C` and `F` and a violet pointer that bobs at 2 rad/s;
//!   its folded tab is the shared strip with the raised system button, a mini
//!   icon, a right title button and the compact line capped at 115 units.
//! - [`photon`] is treatment 43's drawing (D4.43, Atlas `vintageArt` `i = 7`):
//!   a 374 × 106 px QNX Neutrino console with a three-stop gradient header, a
//!   recessed host field, three round title controls and a shade bar, a
//!   nine-cell World View Workplace map wired by `E = F + 5C`, eight
//!   independent activity bars, and the folded tab's 20 px wired grid and
//!   shared line.
//! - [`inspector`] is treatment 44's drawing (Atlas `vintageArt` `i = 8`): a
//!   345 × 98 px NeXTSTEP inspector with a black panel, an 80 × 80 application
//!   tile carrying the desktop icon, a close box, a grey right recess, a white
//!   host plate, a 6 × 3 yellow status light stepping along the tile's base,
//!   the centred project, oversized host and fitted ordinal; its folded tab is
//!   a 25 × 26 tile bevel with a close box and a title column capped at 123
//!   units.
//! - [`ready`] is treatment 46's drawing (PRD §71, Atlas `vintageArt` `i = 10`):
//!   a 355 × 110 px Commodore 64 BASIC plate with a light surround, a dark
//!   screen, a centred title inside asterisks, the 8 × 8 PET glyph from the
//!   Atlas figures or ROM rows, the oversized host, the `TAB ` line, the `READY.`
//!   prompt and its blinking block cursor; its folded tab is the 26 px pet box
//!   and the shared line over the dark inset strip.
//! - [`borderload`] is treatment 47's drawing (PRD §72, Atlas `vintageArt`
//!   `i = 11`): a 366 × 104 px ZX Spectrum plate with a black loading border of
//!   shifted scanlines, white display paper, a black project header, a diagonal
//!   four-band rainbow corner, the 8 × 8 PET glyph at `(F + 3) mod 5`, the
//!   oversized host and the `TAB ` line; its folded tab is the reverse-polarity
//!   pet, the reserved rainbow corner and the shared line over the black strip.
//! - [`greendesk`] is treatment 48's drawing (PRD §73, Atlas `vintageArt`
//!   `i = 12`): a 361 × 108 px Atari ST GEM file window offset over its desktop
//!   dye, with a title hatch, a pale clearing, two square gadgets, the centred
//!   pixel title, a rule, a divider and stippled scroll track with its pale
//!   thumb, the bank-1 desktop object at 2.25×, the oversized host, the `DISK `
//!   line and a stepping drive light; its folded tab is the white strip with
//!   the object box at 0.8×, the clearing, the trailing gadget and the shared
//!   line.
//! - [`filer`] is treatment 49's drawing (PRD §74, Atlas `vintageArt`
//!   `i = 13`): a 377 × 103 px RISC OS 3 stone window whose field carries `D`'s
//!   stipple, with a warm bevel title bar, four bevel buttons, an `ADFS::` path
//!   header, a deeply recessed white directory holding the bank-2 desktop
//!   object, the project and the `#n` tag, and a scroll column whose thumb
//!   rides its track; its folded tab is the stone strip with the 23 px object
//!   bevel at 0.91×, the trailing depth bevel and the shared line.
//! - [`onebit`] is treatment 50's drawing (PRD §75, Atlas `vintageArt`
//!   `i = 14`): a 327 × 96 px Macintosh System 1 white plate over its dotted
//!   three-unit shadow, with a 2 px black outline, a title hatch interrupted by
//!   the centred pixel project, the bank-0 desktop object at 2.38× in its
//!   two-value case, the host, the `#n` tag, arrows and a stepped watch hand;
//!   its folded tab is the dotted strip with the 23 px title well at 0.84× and
//!   the shared line.
//!
//! Nothing here reads a clock, a title, a palette or a list position to decide
//! anything: `H`, `D` and `P` come from the scope, the ID, the salt and the
//! treatment alone, and the painter only draws what it is handed. The hash is a
//! visual seed and grants no authority over a session, and neither a state nor a
//! generation does: only a presented frame proves which pane the corner may
//! name.

// The identity layer lands before a window holds it: each piece says which
// slice reads it, so an allowance outlives only the wait it was written for.
// The fit ladder (#1375) reads slots, labels, suffixes, states and the painter
// from the window now, so the modules that are wholly read here have no
// allowance; the ones that keep one name the item a later slice still owns.
/// Treatment 20's afterimage: the warped checker field, its pill nameplate and
/// the folded tab's rotated checker (#1948).
pub(crate) mod afterimage;
#[allow(
    dead_code,
    reason = "2026-12-21: B3 allocates the focused pane's slot; saving, restoring and retiring the map is the session store's (#1372)"
)]
pub(crate) mod allocator;
/// Treatment 27's breakwater: the dyed sun, six paper-arc crests, sliding
/// foreground sea and folded sun with sine lines (#1991).
pub(crate) mod breakwater;

/// Treatment 47's Border Load: the loading border's shifted scanlines, the
/// display paper, the rainbow corner, the PET glyph, the pixel lettering and
/// the folded strip (#2075).
pub(crate) mod borderload;
/// Treatment 28's bower: the 60-tile botanical field, the paper label, its
/// double gold border, the two swinging medallions and the folded flower
/// (#1992).
pub(crate) mod bower;
/// Treatment 18's broadside: the dyed disc, the cross diagonal wedges, the
/// shard group and the folded shards (#1946).
pub(crate) mod broadside;
/// MT-02's ceilings on the artwork cache: one window, then the process.
pub(crate) mod cache;
/// Treatment 15's cassette: the tape plate, its label stripes, the recessed
/// window of two reels and the folded tab's single reel (#1847).
pub(crate) mod cassette;
pub(crate) mod collision;
/// Treatment 19's confetti: the Atlas volume-art branch's field, yellow dot
/// rail, tilted paper label, bobbing motif, four backings, six slanted lines,
/// zigzag and cropped companion disc (#1947).
pub(crate) mod confetti;
/// Treatment 23's contact sheet: the 35 mm film plate, its aperture, sun,
/// terrain, trees, grain, glint and folded tab (#1951).
pub(crate) mod contactsheet;
/// Treatment 32's cut & paste: the torn `.folio.t31` plate, its grain, band,
/// dot screen, host slips, project strip, burst, flexing underline and folded
/// square with its reversed burst (#1996).
pub(crate) mod cutpaste;
/// MT-02's degradation order and the load it answers, read by the window that
/// draws the corner (#1379).
pub(crate) mod degrade;
/// Treatment 09's departures: the split-flap board, its arrow housing and the
/// six lamps (#1841).
pub(crate) mod departures;
pub(crate) mod display;
pub mod error;
/// Treatment 11's ex libris: the bookplate, its double hairline frame and the
/// engraved seal (#1843).
pub(crate) mod exlibris;
/// Treatment 30's Fair Isle: the 62 × 18 stitch field, the bright travelling
/// stitch and the folded star (#1994).
pub(crate) mod fairisle;
/// Treatment 49's Filer: the RISC OS 3 stone window with its stipple, warm
/// bevel bar, path header, white directory, bank-2 desktop object, tag and
/// scrolling thumb, and the folded strip (#2079).
pub(crate) mod filer;
/// LY-01's ladder, LY-02's restore window and LY-03's yield, read by the window
/// that draws the corner (#1375).
pub(crate) mod fit;
/// Treatment 31's float: the 346 × 92 Aqua glass plate, its 40-unit lens,
/// gradient field, specular ellipse, dimples, rising bubbles and folded mini
/// lens (#1995).
pub(crate) mod float;
/// Treatment 22's flyback chronograph: the metallic bezel, ticks, subdials,
/// fixed and sweep hands and the folded rim (#1950).
pub(crate) mod flyback;
/// B4's gestures over the corner: the click that folds it, Peek, Hide, the
/// timed reveal and the tooltip's dwell (#1376).
pub(crate) mod gesture;
/// Treatment 29's gold seam: the clipped kintsugi plate, its 63 glaze
/// speckles, the repair network, the diagonal glint and the folded tab's
/// cracks (#1993).
pub(crate) mod goldseam;
/// Treatment 48's Green Desk: the Atari ST file window over its desktop dye,
/// the hatch, gadgets, stippled track, desktop object, pixel lettering, drive
/// light and folded strip (#2077).
pub(crate) mod greendesk;
/// Treatment 12's gridline: the slanted number panel, livery, racing stripe
/// and folded grid (#1844).
pub(crate) mod gridline;
/// MT-01's density handoff between the expanded plate and the folded tab
/// (#1379).
pub(crate) mod handoff;
#[allow(
    dead_code,
    reason = "2026-12-21: B3 hashes the owners it allocates; the detail seed is read by the treatment permutation (#1374)"
)]
pub(crate) mod hash;
/// Treatment 26's herbarium: the 1150 speckles, the fan of fronds, the swaying
/// sprig and the folded tab's stems (#1990).
pub(crate) mod herbarium;
/// Treatment 44's Inspector: the 345 × 98 black panel, application tile,
/// desktop icon, close box, recess, white host plate, status light and folded
/// tile strip (#2027).
pub(crate) mod inspector;
/// Treatment 21's interchange: the station sign, the six-stop route, its marker
/// and the folded tab's sign alone (#1949).
pub(crate) mod interchange;
/// Treatment 17's international: the oversized host, the full-height dye block
/// carrying the ordinal and rules matrix, the registration bar with its moving
/// knockout and the folded tab's matrix (#1945).
pub(crate) mod international;
pub(crate) mod label;
#[allow(
    dead_code,
    reason = "2026-12-21: B3 asks for one rung at a time; `place` is the one-step answer the measure proofs drive"
)]
pub(crate) mod measure;
/// Treatment 03's orrery: the dark sky, the ringed globe, the moons and the
/// satellite (#1381).
/// Treatment 37's Network Neighbor: the raised frame, deep-dye title bar,
/// connection diagram, segmented channel and folded strip (#2020).
pub(crate) mod networkneighbor;
/// Treatment 50's One Bit: the Macintosh System 1 white plate over its dotted
/// shadow, the title hatch and pixel project, the bank-0 object, host, tag,
/// watch and folded strip (#2081).
pub(crate) mod onebit;
pub(crate) mod orrery;
#[allow(
    dead_code,
    reason = "2026-12-21: B2 fits a sign's contours to the mark's box; the segment accessor is read by the mark proofs"
)]
pub(crate) mod outline;
#[allow(
    dead_code,
    reason = "2026-12-21: B3 keys a Herdr 1 pane; the Core key waits for the Core group to mount a badge"
)]
pub(crate) mod owner;
pub(crate) mod paint;
/// Treatment 33's palace: the stepped marquee plate, its frames, fans, chasing
/// bulbs and folded fan with crossbands (#1997).
pub(crate) mod palace;
pub(crate) mod palette;
pub(crate) mod patchbay;
/// Treatment 06's pennant: the flag cloth, its seam and second-ink strip and
/// the folded tab's 26 px flag (#1838).
pub(crate) mod pennant;
#[allow(
    dead_code,
    reason = "2026-12-21: no window reads a treatment's permutation yet; the 75 sheets are proofed by the treatment tests (#1374)"
)]
pub(crate) mod permutation;
/// Treatment 25's phase portrait: the scope, graticule, phase curve and moving
/// point, and the folded tab's curve (#1953).
pub(crate) mod phaseportrait;
/// Treatment 43's Photon: the gradient QNX console, recessed host field,
/// nine-cell Workplace map, controls, activity bars and folded wired grid
/// (#2026).
pub(crate) mod photon;
/// Treatment 40's Pinstripe: the pinstriped sheet, the title ramp, the glass
/// lamps, the bead housing and arrangements, and the moving barber pole
/// (#2023).
pub(crate) mod pinstripe;
/// The Atlas inkfont pixel face and the PET glyph tables shared by Ready and
/// Border Load (#2058, #2075).
pub(crate) mod pixfont;
pub(crate) mod primary;
/// Treatment 41's Professional: the warm gray chassis, graduated title rail,
/// primary machine, separator rules, signal bars and three-part status rail
/// (#2024).
pub(crate) mod professional;
/// Treatment 07's punchcard: the punch table, the D-filled matrix, the read
/// head and the folded tab's four leading columns (#1839).
pub(crate) mod punchcard;
/// Treatment 35's Raster Rush: the dyed sunset, striped sun, seeded star field,
/// ridge, perspective grid, sheared chrome host and folded sun (#1999).
pub(crate) mod rasterrush;
/// Treatment 46's Ready: the Commodore 64 BASIC screen, PET glyph, pixel
/// lettering, blinking block cursor and folded strip (#2058).
pub(crate) mod ready;
/// Treatment 08's relief: the nested-contour map, its fade and the survey
/// ring (#1840).
pub(crate) mod relief;
#[allow(
    dead_code,
    reason = "2026-12-21: no window fences a late identity answer yet; the request generation lands with the lookup it fences (#1372)"
)]
pub(crate) mod request;
/// Treatment 14's rose window: the stained-glass rosette, its sectors,
/// facets, leadwork spokes and boss, and the folded rosette (#1846).
pub(crate) mod rosewindow;
pub(crate) mod sign;
#[allow(
    dead_code,
    reason = "2026-12-21: B2 indexes the 24 signs a slot assigns; the atlas names are read by the QA-20 artwork proofs"
)]
pub(crate) mod signs;
/// Treatment 05's silk: the frosted plate, the ribbon of cubic curves and the
/// folded tab's sine strokes (#1383).
pub(crate) mod silk;
/// Treatment 04's pixel companion: its stepped chassis, cell tables and bitmap
/// project lettering (#1382).
pub(crate) mod sprite;
#[allow(
    dead_code,
    reason = "2026-12-21: B3 draws a bound identity; ID-03's neutral, disconnected and unknown tabs need words the app has not added yet"
)]
pub(crate) mod state;
#[cfg(test)]
mod tests;
/// MT-02's governor diagnostic: the rung changes and frame costs a native trace
/// reads, bounded and off unless that build asks for them (#1850).
pub(crate) mod trace;
/// Treatment 39's Tracker: the asymmetric dyed tab, its depth squares, the
/// recessed document, desktop icon and three-bar activity meter (#2022).
pub(crate) mod tracker;
/// Treatment 13's truss: the four isometric plates, their hatching and the
/// folded stacked diamonds (#1845).
pub(crate) mod truss;
/// Treatment 34's Two Pass: the dyed disc, the graduated halftone, the moving
/// knockout stripes and the folded ink discs (#1998).
pub(crate) mod twopass;
/// Treatment 10's waterfall: the spectrum plate, its 122 frequency columns,
/// the five meter marks and the playhead (#1842).
pub(crate) mod waterfall;
/// Treatment 02's ticket: its geometry, die-cut atlas, deterministic barcode
/// and painted body (#1380).
pub(crate) mod waybill;
/// Treatment 36's WindowShade: the striped platinum window, title controls,
/// raised sheet, desktop icon, folder panel and blinking activity light
/// (#2019).
pub(crate) mod windowshade;
/// Treatment 38's Workbench: the AmigaOS 1.3 drawer, frame, rail, gadgets,
/// scroller, primary object, host, UNIT line and busy wheel (#2021).
pub(crate) mod workbench;
/// Treatment 42's Workplace: the OS/2 Warp 3 notebook page, its violet title
/// bar, index tabs, binding and desktop icon, and the folded tab's raised
/// system button (#2025).
pub(crate) mod workplace;
