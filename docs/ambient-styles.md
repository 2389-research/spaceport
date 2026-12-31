# Ambient sidebar styles

The sidebar can paint an optional scene behind its rows: an instrument turning
in an empty room, an invented specimen under a scan plane, or a small garden
living in the space under the rows. The scenes are decoration, with a few
that read the fleet: the beacon, which lights when any agent is blocked, the
garden, which lives a creature for every agent, the weather, which lays one node
per counted agent on a fixed lattice, and the Night Shift's ten and the Nearfield's
ten studies, whose figures are drawn from the fleet's census.
Each reads the daemon's snapshot — a status and the row it stands for, never a
name — so a supervisor can see from across the room what the house is doing.
Nothing in the layer reads a workspace name, a device, a measurement or terminal
content.

Product requirements for the ambient work — the three new handoff families, the gap rule, the locked ambient lane and the ornaments preference — are in [`docs/spaceport/notes/ambient-effects-prd.md`](spaceport/notes/ambient-effects-prd.md).

It is off unless asked for. Seventy-seven styles are the `Ambient` enum in
`crates/spaceport-settings/src/sidebar_style.rs`, listed by `Ambient::ALL` in
the same file: off, the fleet's three scenes, then the handoffs' seventy-three
studies in order.

```text
crates/spaceport-settings/src/sidebar_style.rs   the enum, its spellings and its messages
crates/spaceport-settings/src/ambient_colours.rs the ambient_colour_studies list and the one colours rule
crates/spaceport-sidebar/src/ambient.rs          the layer: loop, inks, floor, the painter
crates/spaceport-sidebar/src/ambient/study.rs    which scene a style asks for: a study, the beacon, the garden or the weather
crates/spaceport-sidebar/src/ambient/beacon.rs   the beacon: a lamp lit only while an agent is blocked, and the lighthouse under it
crates/spaceport-sidebar/src/ambient/fleet.rs    what a scene may read about the fleet; the fleet weather's lattice and frame
crates/spaceport-sidebar/src/ambient/garden.rs   the garden: one creature for each agent
crates/spaceport-sidebar/src/ambient/garden/    the planted bed and its creatures, and the playfield that takes the pointer
crates/spaceport-sidebar/src/ambient/stage.rs    the gap a study is laid out in; the loop arithmetic
crates/spaceport-sidebar/src/ambient/occupancy.rs what the sidebar's parts report as occupied
crates/spaceport-sidebar/src/ambient/palette.rs  the two hues each study was drawn in, dark and light
crates/spaceport-sidebar/src/ambient/alien/      the ten Alien Instruments studies
crates/spaceport-sidebar/src/ambient/exo/        the sixteen Exo Array studies
crates/spaceport-sidebar/src/ambient/duty_cycle/ the seven Duty Cycle studies
crates/spaceport-sidebar/src/ambient/far_reach/   the twenty Far Reach studies
crates/spaceport-sidebar/src/ambient/night_shift/ the ten Night Shift studies
crates/spaceport-sidebar/src/ambient/nearfield/  the ten Nearfield studies
crates/spaceport-sidebar/src/ambient/draw.rs     the ordered draws a study makes
crates/spaceport-sidebar/src/ambient/space.rs    the camera, light and solids a study in 3D is built from
scripts/ambient-review/                          builds the live review page: each style beside the shipped one
crates/spaceport-gpui/src/sidebar/view/ambient.rs  the view that paints the scene behind the rows
crates/spaceport-gpui/src/sidebar/render/frame.rs  the sidebar frame; opens the occupancy measurement
```

## What the layer is

The layer is an element painted behind the sidebar's rows, in the space the
rows, headings, the search field, the split edge and the footers leave. It is
painted by its own child view beside the cached rows
(`crates/spaceport-gpui/src/sidebar/view/ambient.rs`), so every row reads over
it and a 60 fps ambient tick repaints the scene without rebuilding the sidebar
rows. `crates/spaceport-sidebar/src/ambient.rs` builds the layer; the view
mounts it absolute over the panel, under the rows.

- It is absolute over the whole panel, and the panel clips its overflow. A
  study's shapes go into a second box as tall as the gap the rows leave, and
  that box clips them too.
- It makes no accessibility nodes, and it takes no pointer events except over
  the gap box the frame is cut to: the garden's playfield reads the pointer
  there, and where a frame draws a figure that box is also the ambient
  gallery's click target, watched on the window in the capture phase with no
  hitbox of its own. The fleet weather is the one other style that takes the
  pointer, and only a press: the whole panel's own box, in the capture phase
  as well, flares the nodes near where it landed and settles over a loop
  second, with no hover and no hitbox, and it takes no ripple under reduced
  motion or while a menu or gallery owns the press. Flashover, Xenotype and the
  garden can also be thrown there (below). Everything the pointer
  does over a row is the row's, as it is with the style off.
- A style that draws nothing adds no element at all: `off` paints exactly what
  the sidebar painted before the layer existed.

The gap is measured, not inferred. Each part of the sidebar reports the bounds
it was laid out at, and the layer draws against what the frame before
reported. A pinned host, a search field in place of a heading and a footer
that appears move the gap without changing any row count.

## Opening the gallery from the gap

A click on the empty gap opens the same ambient gallery the `ambient_style`
command opens, beside the sidebar. The reviewed mockup is at
[spaceport-ambient-gap-click](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-gap-click/)
(card #1251).

- The target is the `sidebar-ambient-gap` box the layer already boxes from the
  measured occupancy, so it exists only while `ambient_layer_shown()` is true
  and the frame draws a figure in a gap. With the scene off, a collapsed or
  hidden column, the rail, or rows that fill the panel (no gap box, or nothing
  above the floor), a click opens nothing and the pointer stays an arrow.
- The listeners are the window's own, registered in the capture phase over
  that box and never stopping an event, so the layer still claims no hitbox
  and adds no accessibility node for any style. A row's click stays the row's.
- A click is a press and a release within 6 pixels, both inside the gap, and
  for the garden neither on a creature. A drag opens nothing. A press while a
  menu or gallery is open belongs to its overlay, so clicking the gap while
  the gallery is open dismisses it instead of reopening it.
- The pointer affordance is the pointing hand, offered to the window cursor
  during the gap's paint only while the pointer is inside the gap box and no
  overlay owns the click. A hover the box recorded is cleared when the box
  leaves or the scene unmounts, so a box that returns waits for a new move
  before it offers the hand. Because it is not a hitbox or a role, the
  accessibility tree is unchanged for every style.
- With the garden on, an empty-gap click still ripples the garden and also
  opens the gallery; a click on a creature opens only its row.

## Throwing a scene

Drag on the empty gap to throw Flashover, Xenotype or the garden. The reviewed
mockup is at
[spaceport-ambient-fidget](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-fidget/).

- Flashover and Xenotype turn on their own axis. Flashover is heavy and takes a few
  shoves; Xenotype is light. Flicks add up, and a press catches a turning figure.
- Loose parts lag behind the body and swing past it when it stops. A drag above or
  below the middle also tips the axis. A fast turn throws sparks. The air holds the
  speed to a little over two turns a second.
- A drag in the garden blows wind. Grass bends and springs back, leaves lift and
  land, and creatures brace. Fallen leaves lie on this garden before any wind; they
  are ornaments, and previews leave them out.
- A turning figure rocks to rest at its usual place. A scene at rest runs no
  simulation. The motion never speeds up the scene's own loop.
- A drag of more than 6 pixels opens nothing, even if it comes back to where it
  began. A press that catches a turning figure opens nothing either. A plain click
  still opens the gallery, or the row of the creature under it.
- Under reduced motion Flashover and Xenotype follow the hand and go back when it
  lets go. The garden's air stays still.
- The motion belongs to one window's view. Nothing stores it, and a change of style
  drops it. There is no keyboard equivalent, because it changes nothing but the
  decoration.

The simulation is in `crates/spaceport-sidebar/src/ambient/momentum.rs`, with the
turning figures in `momentum/body.rs` and the garden's air in `momentum/air.rs`. It
runs 240 steps a second on the app's motion clock, so QA > Slow Animations slows it.

## The 77 styles

Off, the fleet's three scenes, then the seventy-three studies the handoffs ported.
The spelling is what the config file takes, and the groups are the eight the
picker groups them by.

### Off

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Off | `off` | Nothing. The default. |

### Fleet

Scenes that read the fleet's own state rather than the handoff's instruments.
The beacon answers one question — is anything blocked — the garden is the fleet
as a place: one creature per agent, in the status its row announces — and the
weather is the fleet as a sky: one weather system per counted agent on a fixed lattice,
in the ink its row's dot is drawn in.

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Beacon | `beacon` | A lighthouse on a rock in a night sea while any agent is blocked, its lamp and its two turning beams in the blocked status ink and nothing else in it. A gap under 72 px shows the lamp alone. Nothing at all is drawn while no agent is blocked. |
| Garden | `garden` | A planted bed that runs back to a fence, with one creature for each agent: working ones run about and kick up dust, idle ones doze under a drifting z, blocked ones stand and wave a paw over a ring that swells, and done ones sit dim beside a sprout. A breeze crosses it once a loop. Hovering a creature rings it; clicking one opens its row. |
| Fleet Weather | `weather` | A country in relief with one weather system for each counted agent: working ones are cyclones, blocked ones thunderheads that strike the ground, idle ones fair clouds and done ones suns gone down. Storms press hollows into the ground and cyclones lift it. A fleet past the 24 slots folds its extra agents into the light of the slots their state holds. |

The fleet these scenes read comes from `SpaceportWindow::ambient_fleet`
(`crates/spaceport-gpui/src/sidebar/order.rs`): each connected host's agents,
one host after another, each in its daemon's own order, with the status the
rows paint their dots from and the row a click opens. It is the fleet's and not
the list's — the
search box and the tag filters hide rows without hiding the state behind them —
and a host with no live connection has a stale snapshot, so its agents leave the
scene until it answers again. The scene reads it on its own tick, so a status
change lights the lamp or turns a creature without rebuilding a row. A name, a
title, a workspace label or any terminal text never reaches it
(`crates/spaceport-sidebar/src/ambient/fleet.rs`), so no scene can draw a word
the rows do not.

### The ambient lane

A scene draws in the largest gap the rows leave. To give it a height of its own, drag
the line above the device footer. The scene then keeps that height at the foot of the
sidebar, and Workspaces and Agents share the rest. The height is from 56 to 400 pixels,
and less in a short window. Double-click the line to go back to the gap.

A click on the line changes nothing. While the style is `off`, the lane takes no space
and has no line to drag. Its height is kept for the next style.

### What the scenes react to

Garden, Weather, and every Alien Instruments, Exo Array, Duty Cycle, Far Reach, Night
Shift and Nearfield style also react to the world about the agents. The
`Surroundings` a fleet carries hold two signals, which
`crates/spaceport-gpui/src/sidebar/surroundings.rs` reads from the window:

- **Machine load** is the busiest watched machine, from 0 to 1. Processor use
  counts from 25% and is full at 95%. Memory counts from 80% and is full at 98%.
  On macOS a memory warning is half and critical is full. If `show_host_load` is
  off, the load is 0. A scene takes 2.5 seconds to follow a new reading.
- **An agent's last change of state** names the state before it and its age. A
  change is marked for four seconds. An agent that was met in its state, or that
  changed while the connection was down, has no change to mark.

| Style | A change of state | A long stay | Machine load |
| --- | --- | --- | --- |
| Garden | The creature jumps, the bed bends away, and petals go up over finished work | Idle creatures sink into the grass from two minutes to three hours, finished work blooms from one to thirty minutes, and a blocked creature calls again after two minutes | Wind, and leaves on it |
| Weather | Rings go out from the system the change added, if the map has room for it | None | A gale: more streams of wind, leaves on them, and a heavier swell in the ground |
| Caldera | A fountain for finished work, and a ring of the blocked ink down the mountain | None | The lake boils, then throws rocks and draws lightning |
| Xenotype | None | None | The wings flutter, the tendrils thrash, and arcs strike the wings |
| Phase Lock | None | None | The vault shudders in its mounts, light streams off the core, and arcs jump between the rotors |
| Flux Stack | None | None | The core burns through the whole loop, the decks rattle, and both ends vent |
| Hypercage | None | None | The corners strain at their struts, light races down every one, and the stone strikes at the walls of its room |
| Fold Engine | None | None | Waves run down the well, light spirals into it, and arcs strike up at the sheet |
| Intercept | None | None | Small stones fall on the world in a shower, more of them the busier it is, and each rings the ground it hits |
| Mind Map | None | None | Thoughts follow one another out to the folds without a rest, and light jumps between the halves |
| Rosetta | None | None | The beams will not line up, light races along them, and arcs jump the gaps between |
| Sideband | None | None | Both carriers pick up noise, the spectrum fills between its lines, and the gate sheds sparks |
| Strata | None | None | The ground quakes, fire shows in its seams, and sparks are thrown up through the city |
| Wayfinder | None | None | The needle shakes, craft fill the sky, fire runs along the coasts, and arcs strike from the card to the land |
| Vigil | None | None | The eye goes bloodshot with light, its pupil trembles, its gaze darts, and sparks swarm round it |
| Occultation | None | None | A solar storm: the corona and its loops of fire leap, and rings of aurora light the world's poles |
| Parallax | None | None | The gates rattle, rings run down the hall without a rest, and light streams past the viewer |
| Facsimile | None | None | The slabs slip out of true, scan lines race up the face, and the heads strike at it |
| Splice | None | None | The molecule whips from side to side, is read end to end without a stop, and its bases tear loose |
| Colony | None | None | Waves run out through the cells one after another, spores are thrown up, and the queen strikes at them |
| Peristalsis | None | None | Spasms run down the bore, the cords fire without a stop, and light streams through it |
| Switchyard | None | None | The table rattles, the meters swing to the top, and light pours along the tracks |
| Lexicon | None | None | The drums chatter, letters lift off them, and the gate throws sparks |
| Cymatics | None | None | The note is never let go: every lobe stands out further, and the drop spits beads |
| Vector Hive | None | None | Cells open all over the comb by themselves, and the swarm flies round it |
| Shipwright | None | None | The craft shudders, its engines never go out, and its seams weld and spark |
| Flux Bridge | None | None | The magnets shake, the field ripples, and the bridge of light stands through the whole loop |
| Knot Lab | None | None | Lumps are pumped round the cable, its crossings stay hot, and it leaks sparks |
| Cleavage | None | None | Cracks of light cross every face, the stone trembles, and splinters fly off it |
| Branchia | None | None | The blades snatch at the water between breaths, blood is driven down them beat after beat, and bubbles stream off |
| Detent | None | None | The door is hammered from behind, its bolts rattle, and light bursts through its seams |
| Caduceus | None | None | The whole culture boils, not only where the heater stands, and bubbles stream up the tube |
| Sounding | None | None | A storm breaks over the valley: the water heaves, rain drives into it, and lightning finds it |
| Selvage | None | None | The wind is in the lines: every stay sounds, and torn threads blow round the bank |
| Umbra | None | None | The lamp burns white, light streams down the bench, and the shade and its shadow shudder |
| Assay | None | None | Every side of the crystal flashes in its turn, the fan burns longer, and splinters of light fly off |
| Far Reach, Night Shift, Nearfield | Rings go out from the agent's mark, three for a blocked one, and started or finished work throws sparks | None | None |

These families draw a mark for each agent they count, so `ambient/herald.rs`
draws the change on the mark it added. A new style there needs no code of its
own if it draws its marks with `badge` or `token`. Caldera does this as well.
Changes are kept apart by the state they came to, so work that finishes never
hides an agent that blocks. The latest three of each state are marked.

A figure that opens several bays shares the fleet between them. Decide how much
detail it draws from the whole panel's agents, not one bay's.
`ambient/tests/crowds.rs` holds crowds of each size and state to the shape budget.

Beacon alone reacts to neither. It says whether an agent is blocked and nothing
else. For the same reason load brings Weather no lightning: a bolt there means a
blocked agent.

Load changes how far things go and how bright they are. It never changes the
speed, because every scene is a fixed loop and a new speed would make it jump.
No other status ink may be brighter than the blocked one. Under reduced motion
no change is marked, and the held frame is drawn again when the load changes.
`ambient/tests/reactive.rs` pins these rules and the shape budget.

The lamp is one small mark in the gap between the rows, at the top of the
lighthouse where there is room for one: a three-pixel core held at the layer's
full strength, and a glow around it that breathes four times a loop. It is laid out in panel pixels, so it keeps that size however wide the
sidebar is, and a gap too short for it paints nothing at all — not even the
floor — so a blocked agent never leaves the panel tinted with no mark to explain
it. With nothing blocked the layer paints nothing either, and the panel reads
exactly as it does with the style off. The blocked ink is the theme's own status
colour for a blocked agent (`spaceport_sidebar::agents::status_style`), never a
literal of the scene's. A reduced-motion hold keeps the loop's first frame, which
is the glow at its brightest, so a blocked agent still reads blocked with motion
off.

The garden lays a creature out on a lattice of cells two holds wide, so no two
bodies merge and no two holds overlap however full the gap is. The cell a
creature asks for is hashed from the pane it stands for, so the same fleet
always lies out the same way, an agent keeps its place while other agents come
and go, and nothing here needs a clock or a random stream: the frame is a pure
function of the panel, the loop's seconds, the fleet and the pointer. Each
creature is drawn in the status ink its row's dot is drawn in
(`spaceport_sidebar::agents::status_style`), including an agent whose state the
daemon has not named, and the ring under the pointer is the theme's own ink.
Every state keeps its shape at every instant — the dust of a working creature,
the z of a dozing one, the paw and ring of a blocked one and the dimness of a
done one are drawn whether the loop moves or is held — so a reduced-motion hold
still reads as the fleet's own display, with a finished agent resting dimmer
than a dozing one. The bed is drawn in perspective from the panel back: a spot
lower in the gap stands nearer, and every creature is still drawn exactly where
the lattice puts it. It stands taller than its spot, and jumps, so the pointer is
read against the body and head the frame drew. Where two overlap the front one
answers, and where none is drawn the spot does. Past 32 agents, or past what the gap has cells for, the
garden shows each host's creatures in turn so no host fills the gap alone, and
no blocked agent is left out for one that is not.

The one action is a click on a creature: it opens that agent's row, which is the
visit the row's own click makes, so the garden is a pointer shortcut onto an
action the list already has rather than a new surface. A click is a press and a
release on the same creature, so a drag that began in the gap is nobody's. Both
are read against the frame the press landed on, since a creature can jump away
while the button is down. The
gap has no hitbox of its own: the hover ring marks the creature under the
pointer, drawn at two fifths of the layer's ceiling, and the pointing hand
over the gap box is the ambient gallery's affordance (above). A click on empty
gap ripples where it landed and opens the gallery too; a click on a creature
opens only its row. Nothing is sent to a session, no block is cleared, and no
key reaches the garden: the terminal keeps the keyboard.

The weather is the fleet counted rather than listed: the scene's input is
`FleetCounts` — `working`, `blocked`, `idle`, `done` and the state the daemon has
not named — built by the scene's caller from the same fleet reading the beacon
and the garden take (`crates/spaceport-sidebar/src/ambient/fleet.rs`), so the
frame reads counts and never an agent. It lays a fixed lattice of six columns by
four rows — 24 slots — across the gap and fills it in the census's own priority
order: blocked agents first, so a blocked agent always has a slot however large
the fleet is, then working, idle, done and the unnamed state. Slots fill by a
stride of seven through the twenty-four, coprime with the count, so a part-full
fleet opens across every row rather than stacking at the top of the gap. Each
system is drawn in the status ink its row's dot is drawn in, and distance never
dims it. A working agent is a cyclone with its foot on the ground. A blocked one
is a thunderhead whose bolt flares three times a loop, over the ring its strike
sends out. An idle one is a fair cloud drifting on a slow circle. A done one is a
small sun gone down, dimmer than an idle cloud at every instant. An agent whose
state the daemon has not named is a bank of fog. The ground is relief that the
fleet shapes: a storm presses a hollow into it and a cyclone draws it up. A fleet
past the lattice fills every slot and folds the agents left out into the light
of the slots their state holds, so the draw count is the lattice's own whatever
the size of the house. Empty slots draw no weather, and a fleet with no agent in
it draws the floor alone. A press anywhere on the panel sends one ripple
through the field: the systems within 56 px of where it landed have their light
lifted by up to 0.35 of the ceiling, and the flare settles to none over 1.2 loop
seconds, so QA > Slow Animations stretches the decay with the loop. A press
outside the panel and a ripple past its decay draw the weather as it stands;
only a press starts one. The wind and the rain are the ornaments
`ambient_ornaments` drops. The figure is drawn in
`crates/spaceport-sidebar/src/ambient/fleet/weather.rs`. The flat design it
replaced is at
[spaceport-ambient-fleet-weather](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-fleet-weather/)
(card #1246).

### Alien Instruments

Ten invented information displays, from the Alien Instruments handoff.

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Phase Lock | `lock` | A vault in depth: three solid rotors tumble inside one another as gimbals until each is caught in line, bolts slide through their gaps, a shutter seals the core, and the lock fires along its axis. |
| Xenotype | `xenotype` | A living specimen turns in a scanner and beats its four wings. The scan plane cuts it as it passes: the halves draw apart, the section lies open with the organs in it, and glowing slices trail behind. |
| Fold Engine | `fold` | A flat star chart folds into a closed solid so a route's two ends meet, a probe steps across, and it opens again. |
| Rosetta | `rosetta` | Ten tumbling beams line up three times a loop, from the viewer's side only, as three different ideographs. |
| Intercept | `intercept` | A burning body falls toward a turning world, and three darts climb to meet it where it bursts. |
| Flux Stack | `flux` | Six decks drop round a suspended core, line up into one window it burns through, then spring open. |
| Sideband | `sideband` | Two carrier pipes wound round one line swell where they are in step, and each swell raises the spectrum below. |
| Hypercage | `hypercage` | A cage turning in four dimensions carries a stone's room from the smallest inside to the whole outside and back. |
| Mind Map | `mind` | A thought climbs the stem of a glass brain, forks to the cortex, breaks over the folds and goes home as the halves part and close. |
| Strata | `strata` | A survey reads a block of ground with a city on top, then its layers draw apart and a drill finds a buried stone. |

### Exo Array

Sixteen instruments in four groups of four, from the Exo Array handoff.

| Group | Style | Config spelling | What it draws |
| --- | --- | --- | --- |
| Optics | Wayfinder | `wayfinder` | A globe with raised land sits in a compass ring while the needle hunts out three bearings, and a route lands on each waypoint. |
| Optics | Vigil | `vigil` | An armoured mechanical eye follows a spark, its pupil narrows between calipers, and its plated lids snap shut on it. |
| Optics | Occultation | `occultation` | A ringed world orbits its star as the camera sinks into the orbit, until a total eclipse points its shadow at the viewer. |
| Optics | Parallax | `parallax` | A winding hall of square gates falls into line, and a cube runs down it past the viewer. |
| Xenobiology | Facsimile | `facsimile` | Two climbing heads build a face slab by slab; it opens its eyes, looks and blinks, then slides apart. |
| Xenobiology | Splice | `splice` | Jaws read down a double helix and cut it, and a new turn swings in and is welded home. |
| Xenobiology | Colony | `colony` | A dish of living columns surrounds a queen who swells and divides, sending a wave out to the rim. |
| Xenobiology | Peristalsis | `peristalsis` | A look down a gullet as a lump drops past and the folds clench behind it and drive it down. |
| Signals | Switchyard | `switchyard` | Packets run onto a turntable that lifts, half-turns and sends them out to the opposite bank. |
| Signals | Lexicon | `lexicon` | Three glyph drums are caught in turn, and their glyphs stand up as solid letters for a sheet of light to read. |
| Signals | Cymatics | `cymatics` | A drop held between two horns rings into lobes, then a star that throws off five beads and takes them back. |
| Signals | Vector Hive | `hive` | Two calls cross a curved comb, and darts leave where they meet, circle behind it and dive into the opposite cells. |
| Engineering | Shipwright | `shipwright` | A survey craft's parts slide home one by one, then it lights its engines and rolls over. |
| Engineering | Flux Bridge | `bridge` | Two magnets hold a barrel of field and turning charges until a bridge of light strikes between them. |
| Engineering | Knot Lab | `knot` | A jointed trefoil cable swells until its crossings press together, then springs loose. |
| Engineering | Cleavage | `cleavage` | A plane of light reads a crystal, strikes, and opens it like a geode with its seed rising. |

### Duty Cycle

Seven decorative studies of crews on watch, from the Duty Cycle handoff. Each
shows no agent. It reads only the machine load that comes with the fleet. The handoff's three watch-count
instruments — Dunnage, Muster and Brood — belong to the Night Shift, which
supersedes them, so the seven keep the handoff's indices and spans and the
three slots stay empty.

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Branchia | `branchia` | A gill graft on a bowed arch: two ranks of thin blades part and close in a wave, and blood runs out along each blade and home again. |
| Detent | `detent` | An airlock door seen off its axis: the bolts draw, three thick shoes slide behind the housing, and a lit tunnel shows until they come home. |
| Caduceus | `caduceus` | Two solid strands turn in a leaning glass tube, and a heater ring that travels its length swells them apart and parts the rungs. |
| Sounding | `sounding` | A sonar bell is towed over a drowned valley, its fan lighting one line of the bed at a time, and poles hold each depth until it passes again. |
| Selvage | `selvage` | Straight stays strung between two hoops wind down to a waist and open again while a shuttle rides round them with its thread. |
| Umbra | `umbra` | A lamp shines past a swinging shade onto a far screen, where the shadow and its fringes slide until a bright point shows in the middle of the dark. |
| Assay | `assay` | A beam breaks inside a turning salt crystal, and its fan sweeps a ring of receivers that rise to meet it. |

### Far Reach

Twenty census-driven studies of the places a fleet works in, from the Far
Reach handoff: five Habitats, five Workshop, five Commons and five Exterior
scenes. Unlike the instrument studies above, every one of them is drawn from
the fleet — how many agents stand in each state, never which agent or which
pane — so an empty fleet draws the floor and nothing else, and the same census
at the same instant always draws the same room. A counted agent is a mark in
each scene — a jelly's rim light, a satellite's watch, a stake in the snow, a
bird on the wire — carrying its row's own status ink and a structural keyline,
so a single-ink panel still tells a blocked agent from a working one by shape.
The picker previews them with a small synthetic mixed fleet, the way the
handoff's own review does; a live sidebar draws the connected hosts' census.

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Pelagia | `pelagia` | Lantern jellies climb a brine tank on closing bells, their tentacles a stroke behind; each agent is a light on a rim. |
| Tempest | `tempest` | A storm comes round the limb of a ringed giant, towers out of the cloud and throws lightning; each agent is a satellite on watch. |
| Snowpack | `snowpack` | A cut slice of mountain cracks, lets its slab slide off the edge and snows itself full again; each agent is a stake in the snow. |
| Roost | `roost` | A flock leaves its wires on a gust, wheels round a utility pole and lands again; each agent is a bird. |
| Fenlight | `fenlight` | A heron stalks and strikes in a mirror-flat marsh; each agent is a firefly. |
| Hotwork | `hotwork` | A jointed robot arm welds two seams of a turning hull; each agent is a part on the rack. |
| Brocade | `brocade` | A loom weaves patterned cloth, twelve picks a loop; each agent is a bobbin. |
| Grist | `grist` | A great hourglass runs out and is thrown end over end; each agent is a measuring cup. |
| Rinse | `rinse` | Jars ride a double chain past spray jets and through a glass bath; each jar is an agent. |
| Resonance | `resonance` | A coil pulls magnetic fluid into a crown of spikes, then drops it in rings; the agents stand on the rim. |
| Carillon | `carillon` | A great bell swings in an open timber tower above tiers of small bells; each agent is a small bell's clapper. |
| Stacks | `stacks` | A library of solid shelves round a reading lectern; each agent is a mark on a book. |
| Bunting | `bunting` | One gust comes up a narrow street, lifts lines of signal flags and fills a carp streamer until it swims; each agent is a flag. |
| Stillwater | `stillwater` | A drop falls into a drowned cistern, and its rings lift every floating lamp; each agent is a lamp. |
| Concourse | `concourse` | Twin escalators zigzag up a deep hall round a glass lift; each agent is a passenger, and blocked ones wait at shut gates. |
| Regatta | `regatta` | Small boats race over a faceted sea behind a foiling yacht that rounds a mark and throws its sails across; each agent is a boat, and a blocked one has capsized. |
| Buoyancy | `buoyancy` | A gondola under a cluster of gas bags climbs through cloud, bounding when the burner fires; each agent is a bag, and a blocked one hangs low with an iron weight. |
| Seine | `seine` | Seen from under water, a round net is drawn shut on a school of fish, hauled up and let go; each agent is a fish, and a blocked one is caught in the mesh. |
| Auger | `auger` | A great screw bores down through cut-open ground and breaks into a crystal pocket; each agent rides a cage on a cable, and a blocked one hangs askew. |
| Pennon | `pennon` | A jointed sky dragon chases a burning pearl, bites it and lights up from head to tail; each agent is a pennon on its back, and a blocked one has torn loose. |

### Night Shift

Ten fleet studies of a world working through its night, from the Night Shift
handoff. Every one draws its figure from the fleet's census rather than from
the loop alone: a mark stands for each agent the daemon reports, in the ink
that agent's own row draws its dot in, and the study's structure comes up as
the fleet takes up work, so a fleet with no agent in it draws the floor alone.
The family supersedes the Duty Cycle's three watch-count instruments, which
keep their config spellings: `dunnage`, `muster` and `brood` name the Night
Shift's studies here, and the Duty Cycle's own three slots stay empty. The
picker draws each of them against the same small synthetic fleet the garden
poses, because a still of an empty fleet would be the floor alone.

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Rainfall | `rainfall` | A rainy city block seen from the air, with a lit apartment for each agent and one lightning strike a loop. |
| Nightline | `nightline` | Cable cars cross a deep shaft toward you, with the agents in their windows. |
| Shoal | `shoal` | Rays wheel round a column of water and close ranks as something huge passes below. |
| Dunnage | `dunnage` | A crane lifts, turns and resets one crate on a canal barge that carries a crate for each agent. |
| Landfall | `landfall` | A lighthouse sweeps two beams over a night anchorage with a sailing tender for each agent. |
| Muster | `muster` | A roll call runs down a relay carrier's star decks, and each arm's pods rise to answer. |
| Brood | `brood` | A nurse lamp circles a bowl of comb, and the egg cups rise to its warmth. |
| Dispatch | `dispatch` | A stamp rides down a pleated fanfold manifest and seals each fold. |
| Orchard | `orchard` | A gust bends a lantern-hung tree on a floating island and carries off its petals. |
| Galley | `galley` | Ladles stir stockpots of dumplings and lift once to taste. |

### Nearfield

Ten machines aboard a ship that works the room's agents into its own figure,
from the Nearfield handoff. Every one reads the fleet's census and nothing else
about it — how many agents stand in each state, never which agent or which pane
— and the census is a station on the machine: a valve on a ring, a pin
that feels for a dent, a chit on a tape. Each mark carries the ink its
row's own dot draws and a structural keyline as well, so a single-ink panel
still tells a blocked agent from a working one by shape, and a fleet with no
agent in it draws the floor alone. How hard the fleet works raises the glow a
faint structural mark is drawn at and quickens each figure's sway, and a working
or finished agent opens the family's one reveal, a four-second action each study
places at its own second of the loop. What drifts
round a machine — dust, stars, smoke — is tagged `atmosphere`, and everything else
a study draws is tagged `figure`.
The picker draws each of them against the same small synthetic fleet the garden
poses, because a still of an empty fleet would be the floor alone.

| Style | Config spelling | What it draws |
| --- | --- | --- |
| Keel | `keel` | The fleet flies a winding gorge in formation behind a lead ship that leans into each bend and threads every gate, one escort for each agent. |
| Sounder | `sounder` | Seen from under the ice, a pod turns a blade of sound across a floe hung with spires, and one ping makes them all answer; each agent is a lamp on the rim. |
| Cantor | `cantor` | Two crossed bars carry a pen through a glass case, and it leaves a ribbon of light that folds over itself; each agent is a stud on the front of the case. |
| Flashover | `flashover` | Arcs climb between two leaning insulator towers and tear off the top, then both crowns flash over to the ring round them; each agent is a terminal on a tower. |
| Transfer | `transfer` | Two glass tanks refuel each other through a coiled boom, and the liquid slops as the flow turns; each agent is a valve on the ring between them. |
| Chit | `chit` | A loop of punched tape with half a turn in it runs round two reels and through a press; each agent's chit rides it once round. |
| Pinion | `pinion` | Two banks of pins ride a twisted hull as it rolls; a working agent's pin sparks on it and a blocked one is held short. |
| Caldera | `caldera` | You look down into a crater whose lake of fire holds a creature that rears up and breathes fire; the agents are beacons on its banks and rim. |
| Cascade | `cascade` | Letters tumble down a stair of mailboxes from lid to lid, and a blocked agent's box is barred shut. |
| Ward | `ward` | Two wheels cut a steel key, the jaws turn it over and a blank follows it in; a blocked agent's tooth is clamped and left whole. |

## What a fleet scene reads

The Far Reach, the Night Shift and the Nearfield are drawn from one reading of
the fleet, the census in `crates/spaceport-sidebar/src/ambient/census.rs`: how
many agents stand in each state, never which agent or which pane. The five
states are counted in one order — blocked, working, idle, done, and one the
daemon has not named — and the marks a scene lays out follow it, so a blocked
agent is placed before a working one however the fleet happens to list them. A
scene lists at most forty marks; past that the marks saturate in that order
while the load still reads the whole fleet, so a room this full does not read as
busier than it is. The load is mostly the share of the fleet working and partly
the working count against a dozen busy agents, the handoff's own peak, and it
sets the glow a faint structural mark is drawn at and the sway a figure crosses
between its slow and its fast harmonics. A status mark is exempt from both: it
says what a row's dot says. Nothing here reads a name, a title, a pane or
terminal text, so a fleet whose agents were renamed draws the same frame, and an
empty fleet counts nothing at all, so its room is the floor alone.

## Scene colours: the theme's, or the study's own

Each scene is drawn in two inks. Which two is the `[sidebar] ambient_colours`
setting, `"theme"` (the default) or `"own"`, together with the additive
`[sidebar] ambient_colour_studies` list; the **Scene colours** row under Ambient
in Settings → Sidebar sets the global, and each study's gallery tile toggles
whether that study is in the list.

- **`theme`** is what every Spaceport before this setting drew: the theme's
  primary accent for the figure and its muted colour for the marks that frame
  it. Every scene shares that one pair, so the layer reads as the panel's own
  light.
- **`own`** gives each of the seventy-three studies the two hues the handoff
  authored for it. The handoff picked four values per study — a dark panel's
  and a light panel's variant of each of its two inks — and they are ported
  unchanged in `crates/spaceport-sidebar/src/ambient/palette.rs`. A study is a
  duotone: cyan over amber, coral over cream, not a rainbow.
- **`ambient_colour_studies`** lists study spellings, e.g.
  `["strata", "ward"]`, that always draw their own pair whichever way
  `ambient_colours` is set. The two combine as a union: a style draws its own
  pair if `style ∈ ambient_colour_studies || ambient_colours == "own"` (one
  decision point, `SidebarStyle::ambient_colours_for`). So under
  `ambient_colours = "theme"` and `ambient_colour_studies = ["strata"]`, Strata
  draws its own palette while Fold draws the theme ink in the same gallery
  frame; under `ambient_colours = "own"` every study is its own whatever the
  list holds.

The side is the panel's, not the desktop's: the layer compares the sidebar's
own background (`theme.sidebar_background()`) with the two backgrounds the
handoff drew its variants on — `#1c1c22` for the dark side, `#e6e8ee` for the
light one — and takes the nearer. A light theme on a dark desktop therefore
gets the light side, which is the one it was drawn for.

A user theme's panel can sit far from both of those backgrounds, and neither
side's inks were picked for it. An authored ink that would fall short of 3:1
against such a panel — the WCAG minimum for meaningful graphics — is lifted in
OKLCH lightness, keeping its hue and moving only as far as it must to reach
3:1 (`contrast::ink`; the standard setting's 3:1, whatever the contrast setting
asks of the chrome's own marks). A panel the handoff drew on, and every bundled
theme's, is left exactly as authored, so all 292 values the handoffs wrote are
drawn as written on every bundled theme; a panel a side's ink falls short on
takes the rescue, whichever side it is nearer.

The styles with no study keep the theme's inks whichever way the setting is
set: `off` draws nothing at all, and the beacon, the garden and the weather keep
the status inks the rows draw an agent's dot in, because their figures are the
fleet's state rather than an instrument the handoff drew. Naming one of them in
`ambient_colour_studies` is accepted and stays inert for the same reason: the
settings crate keeps every ambient spelling and does not mirror the study table
(`crates/spaceport-sidebar/src/ambient/study.rs`), so the layer alone decides
what a study is.

Every ink is composited at the same 0.6 alpha ceiling either way, so the rows
over the scene keep the contrast they had. Measured across the bundled themes,
the worst an authored ink composites to over its own sidebar panel is 2.33:1
(Material), and every theme passes 2:1. The rescue reaches only an ink the
panel would otherwise leave unreadable, so a bundled theme is drawn exactly as
the handoff wrote it.

## The parts of a frame

Every shape a study draws belongs to a group of the frame, and the group is a
`Part` (`crates/spaceport-sidebar/src/ambient/draw.rs`). A study tags a run of
its shapes once with `G::part(Part::EdgeCues, |g| …)` rather than each one;
scopes nest, and a shape drawn outside one is the figure. There are eleven
names: two every frame keeps, and nine a config can drop.

| Part | What it draws |
| --- | --- |
| `floor` | The glow over the whole panel that every frame opens with. |
| `figure` | What the frame is about: the study's own shapes and, in the two census families, the marks that stand for agents. |
| `edge-cues` | The scale of bars down both edges of the panel. |
| `backlight` | The rings and vanes behind the figure. |
| `edge-rows` | The glyph run, the bar run and the rule at each end of the panel. |
| `bus` | The branches that carry the figure's marks toward each edge. |
| `channels` | The channel above and the one below the figure, and the rails along a tall gap. |
| `margins` | The indexed runs a generous gap earns out in the margins. |
| `atmosphere` | The haze a study lays over its own room: the Far Reach's dust, the Night Shift's star field. |
| `plate` | The bed a study sits its figure on, where it draws one: a horizon, a skyline, a moon, a deck, the ground a tree stands in. |
| `hud` | The readout a study overlays on its figure, where it draws one: hatching, ticks, rules, a tally, a seal. |

The Rust enum spells these `Part::Floor`, `Part::Figure`, `Part::EdgeCues` and
so on. Floor and figure are the two `Part::shows` keeps whatever the config
says; the other nine are `Part::ORNAMENTALS`, in the order above. The
vocabulary is closed: a study that needs a new group adds a `Part` variant and,
if a config may drop it, a place in `Part::ORNAMENTALS`, rather than naming its
own kind of shape.

Which names a frame carries is the study's. The preamble Alien Instruments and
Exo Array draw before their figure tags `edge-cues`, `backlight`, `edge-rows`,
`bus`, `channels` and `margins`; the Duty Cycle's shared margin rule tags
`margins`; the Far Reach tags `atmosphere` for its dust and the Night Shift for
its stars; and both census families tag the scenery drawn round a figure
`plate` and the measure laid over it `hud`
(`crates/spaceport-sidebar/src/ambient/readouts.rs`, `…/exo/readouts.rs`,
`…/duty_cycle/margins.rs` and the census families' own modules). Where the
handoff names its own dressing — a skyline, a hatch, a tally, a seal — the
port names the group the dressing belongs to and not the dressing itself: the
vocabulary is the enum's, and every draw carries one.

`[sidebar] ambient_ornaments = "none"` drops the nine ornamentals and keeps the
floor and the figure. The filter is the last step before the painter cuts the
frame to its clip (`Frame::retain_parts`), so a dropped shape never reaches the
canvas, and `all` returns before it looks at the list, so today's frame stays
byte-for-byte the one the study drew. Not every study draws every part: one
with no furniture, such as Brocade, reads the same either way.
**Frames and readouts**, the row under Ambient in Settings → Sidebar, lists
the two as **All** and **None**; the config spells them `all`, the default,
and `none`, so `spaceport config set sidebar.ambient_ornaments none` is the
same write from the command line (`docs/cli.md`). The gallery's thumbnails are
composed under the setting in force, and so are the ambient picker's own tiles.

The handoff's own review keeps the same tags: its `core.js` calls
`part(name, draw)` around a group, records the range on the draw list, and
`paint.js` drops those ranges when its **Ornaments** chip is off. The port owns
that contract in Rust rather than in a package's free-form names — `G::part`
tags each draw as it is pushed, and the parity dump carries draws and not
parts. The mockups below carry the
choice as that one **Ornaments** chip, pressed for `all` and unpressed for
`none`, on the fleet-wide review and on each of the Duty Cycle, Far Reach and
Night Shift pages.

## How to pick one

**Settings → Sidebar → Ambient.** The row shows the style in force; clicking
it opens a searchable gallery over all seventy-seven styles, grouped Off, Fleet,
Alien Instruments, Exo Array (with the four Exo families), Duty Cycle, Far
Reach, Night Shift and Nearfield, the style in force checked; typing filters by
name, section or family, the arrow keys step the tiles, Enter picks, Space
presses the colour disc of the study the keys are on, and Escape closes
(`crates/spaceport-settings-window/src/pages/sidebar/ambient.rs`). Every
thumbnail is painted in the inks in force — the theme's pair, or its own pair
for a study listed in `ambient_colour_studies` or whenever Scene colours is
**Its own** — so the gallery shows the colours a style would be drawn in before
it is picked. Each study's tile (73 of them) carries a small 16 px disc at the
top-left of its preview that lists or unlists that study in
`ambient_colour_studies`; its accessible name is "<style> · its own colours"
and it is pressed while the study is listed. The disc answers the pointer, a
screen reader's activation, and the gallery's Space key on its own tile alike,
and the three run the same toggle — which, while Scene colours is **Its own**,
is no toggle at all, as the disabled discs are. The disc is a sibling of the
tile's list option, so pressing it never picks the style, and the styles with
no study — Off, Beacon, Garden and Weather — have no disc, and leave Space to
the field, which types it. The Space answer belongs to the gallery once it
holds the keyboard: while the field still does, a Space keeps typing the
query, whatever tile the query's first match names. **Scene colours**, the row
under it, keeps its two segments, Theme and Its own, and is the default for
every study the list does not name. While Scene colours is **Its own**, every
disc is shown checked and disabled and the gallery notes that the global setting
owns the answer. The reviewed mockup is
[spaceport-ambient-per-study-colour](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-per-study-colour/).

**The Ambient Style command.** The catalog's `ambient_style` row — the
palette's *Ambient Style*, a shortcut bound under `[keybindings] ambient_style`
(none by default), or `spaceport run ambient_style` — opens the same gallery as
an undimmed popover just past the sidebar's edge, so the scene being changed
stays in view. With the sidebar collapsed away entirely
(`ui.sidebar_collapsed_mode = "hidden"`), opening the gallery brings the
sidebar back, the way its own toggle does, so the scene it previews is on
screen; it stays shown once the gallery closes. Zen mode's chrome is not the
gallery's to bring back, so there it opens at the window's start edge. Moving
through the tiles with the arrow keys, or resting the pointer on one, draws
that style on the live sidebar at once; Enter or a click keeps it by writing
`[sidebar] ambient` and, only when a disc changed the list,
`ambient_colour_studies` after it (two serial preference writes, not one
transaction: a failure on the second leaves the style applied and the list as
the file had it). A disc toggles the previewed list without writing, and the
Space key on the tile the keys are on toggles it the same way; a tile with no
study leaves Space to the field. Escape, a
click outside the popover, or its close button puts back the style and the list
that were in force when it opened and writes nothing, as closing the Settings
gallery does.

**The Cycle Ambient Style command.** The catalog's `cycle_ambient_style` row —
the palette's *Cycle Ambient Style*, a shortcut bound under
`[keybindings] cycle_ambient_style` (none by default), or
`spaceport run cycle_ambient_style` — steps the sidebar to the next style in
the list above, wrapping from the last back to off, so repeated calls walk the
whole set without opening the gallery. It reads the style in force from the
window it runs in and keeps the next one through the write a pick takes, so it
touches `[sidebar] ambient` and nothing else. Like every command, it runs
only when no menu page holds the window: the palette and prefix chords close
the gallery before dispatching, while a bound shortcut or `spaceport run` does
nothing while it is open.

**The config file.** Set the style under `[sidebar]`:

```toml
[sidebar]
ambient = "strata"
ambient_colours = "own"                     # "theme" (the default) or "own"
ambient_colour_studies = ["strata", "ward"] # studies that always draw their own
ambient_ornaments = "none"                  # "all" (the default) or "none"
```

The file is the managed `<config root>/spaceport/config.toml`, with your
overrides in `config.local.toml` beside it; `spaceport config path` prints
both. Leave the key out, or set it to `off`, for the plain sidebar. A running
Spaceport picks the change up as it watches those files, and
`spaceport config reload` rereads them at once. To write the same value into
the overrides file instead, run `spaceport config set sidebar.ambient strata`.

Values are the lowercase spellings in the tables above, and nothing else. A
value the loader does not know stops the file from loading: `"Lock"`,
`"Phase Lock"`, `"sparkle"` and `""` are all refused
(`crates/spaceport-settings/src/tests/ambient.rs`), and `spaceport config check`
reports the file. `ambient_colours` takes `"theme"` or `"own"` and refuses
anything else, `"art"` and `"Own"` included; leave it out and the scene draws
the theme's inks, exactly as it did before the key existed.

`ambient_colour_studies` is a TOML array of the same lowercase spellings. A
spelling the loader does not know fails the file with the study it named
(`Error::AmbientColours(ambient_colours::Error::InvalidAmbientColourStudies)`),
and a value that is not a list of names is refused too. A spelling written
twice is listed once, at its first place; a style with no study is accepted and
inert; an empty list removes the key and never lands in the file, so an
untouched file reloads unchanged.

`ambient_ornaments` takes `"all"` or `"none"` and refuses anything else;
**The parts of a frame** above says which shapes each one drops. Each of the three
handoff families also names each study's own dressing in a per-study manifest:
the Duty Cycle's seven tag the instruments they draw about their figures
(`crates/spaceport-sidebar/src/ambient/duty_cycle/tests/ornaments.rs`), the Far
Reach's twenty the beds, rules and hatches their scenes set a figure in
(`crates/spaceport-sidebar/src/ambient/far_reach/tests/ornaments.rs`), and the
Night Shift's ten the scenery and measure they lay over one
(`crates/spaceport-sidebar/src/ambient/night_shift/tests/ornaments.rs`), so
`"none"` takes those away as well.

## How it renders

A frame is a pure function of the panel's size, the occupied bands and the
loop's seconds. The geometry never reads the clock, the theme or the window,
so a test can pin the shapes rather than the pixels.

- One loop is 12 s (`LOOP`, `crates/spaceport-sidebar/src/ambient.rs:37`), and
  every time term in a scene is a whole number of turns in it, so the loop
  repeats without a seam.
- The garden's frame takes the fleet and the pointer over the playfield, both
  passed in by the layer. The weather takes the fleet as `FleetCounts`, one
  count per state, and a press on the panel as a `Ripple` (place in panel
  pixels, loop second) — the only scene beside those a hand can throw that takes the pointer, and only a
  press: no hover, no hitbox. A Night Shift study takes the fleet too, and
  never the pointer. None reads a clock, so two frames of one fleet at one
  instant are the same frame.
- A frame's phase is the loop's seconds rounded to a step of 1e-8 s and wrapped
  in the loop's 1.2e9 steps (`crates/spaceport-sidebar/src/ambient/stage.rs`),
  so the same instant always gives the same geometry, however the clock reached
  it, and the loop has no seam at its end.
- The layer asks for at most 60 frames a second (`AMBIENT_MAX_FPS`,
  `crates/spaceport-motion/src/lib.rs:43`). The About box's own scene is the
  one that stays at 30 (`crates/spaceport-gpui/src/about/scene.rs:36`). Frames
  come from the app's motion clock, so QA > Slow Animations slows the scene
  tenfold like every other motion, and reduced motion stops it, holding the
  first frame.
- Every study starts with the floor: one wash at 0.05 opacity in the theme's
  accent over the whole panel, so no part of the panel is left flat
  (`FLOOR`, `crates/spaceport-sidebar/src/ambient.rs:47`).
- Everything after the floor is clipped to the gap: the largest run between
  the merged occupied bands, each side held 12 px clear of them, and a run
  within 2 px of the one held so far goes to the later one, so a split that
  lands in one place does not flicker between two
  (`crates/spaceport-sidebar/src/ambient/stage.rs:15`). Nothing of a study is
  drawn over a heading or a row.
- A gap of 56 px or less shows the floor alone. Between 56 and 169 px the
  figure fades with the room it has. A gap at least 1.52 times the panel's
  width tall draws the figure with space round it; a shorter one draws it close
  to its width.
- The studies are composed for a 232 px wide panel (`BASE_WIDTH`,
  `crates/spaceport-sidebar/src/ambient/stage.rs`) and drawn across the width
  the sidebar is set to, so a wider sidebar fills its own space rather than
  leaving the study narrow in the middle of it. Down the panel the figure takes
  that width's scale or the room's, whichever is smaller, so a short gap
  stretches the figure across without letting it overrun the gap; a stroke
  keeps the vertical scale, so its lines stay as fine as the gap allows.
  Widening the sidebar past 232 px leaves the composition's own margin as the
  only whitespace across the panel, and a 332 px sidebar with a short gap draws
  about 92% of its width rather than 46%.
- A study draws an ordered list of quads, strokes and fills, so the cost is the
  bounded number of shapes each style's own budget test caps.
- Every ink comes from the theme — the primary accent and the muted ink — or,
  from the study's own authored pair when the study is listed in
  `ambient_colour_studies` or `ambient_colours = "own"`. The status inks the
  rows draw agents in are the theme's either way, for every scene: the blocked
  beacon's lamp, the garden's creatures and the weather's nodes, and the census
  marks of the fleet-reactive studies all carry their row's own status ink. No
  single shape shows more than 0.6 alpha, and a broad field stays well under
  that, so the rows over the scene keep their contrast.
- Every study is drawn at the control's neutral 0.5, the setting its reference
  frames use. The review app's gesture knobs are not part of Spaceport.
- While a style is on, the ambient view repaints a frame per tick; the cached
  sidebar rows are not rebuilt. The scene's own cost is its geometry and path
  build, measured per frame in `crates/spaceport-sidebar/tests/ambient_cost.rs`
  (mean 0.52 ms over every style at 232x780; the slowest are Fenlight at
  1.06 ms and Stillwater at 1.04 ms). The harness walks every style with a mixed
  fleet of twelve, the garden's with a pointer over a creature.

## Sources, mockups and tests

The scenes are ports of six handoff packages, **Alien Instruments** (ten
studies), **Exo Array** (sixteen, in four groups), **Duty Cycle** (ten, of which
seven are decorative studies and three are the Night Shift's), **Far Reach**
(twenty, in four departments), **Night Shift** (ten fleet studies) and
**Nearfield** (ten machines, each worked by the fleet's census). Each package
ships a README with the port rules, `counts.json` with the peak quads, paths and
path vertices per study, `check.cjs` regenerating the numeric fixtures, and
packs of briefs, videos and reduced-motion stills. Its swatches and DOM rows are
illustrative, not native captures.

Mockups:

- [Alien Instruments](https://artifacts.folk-fujita.ts.net/p/spaceport-alien-instruments/)
- [Exo Array](https://artifacts.folk-fujita.ts.net/p/spaceport-exo-array/)
- [Duty Cycle](https://artifacts.folk-fujita.ts.net/p/spaceport-duty-cycle/)
- [Duty Cycle contract](https://artifacts.folk-fujita.ts.net/p/spaceport-duty-cycle-contract/)
- [Far Reach](https://artifacts.folk-fujita.ts.net/p/spaceport-far-reach/)
- [Far Reach contract](https://artifacts.folk-fujita.ts.net/p/spaceport-far-reach-contract/)
- [Night Shift](https://artifacts.folk-fujita.ts.net/p/spaceport-night-shift/)
- [Night Shift contract](https://artifacts.folk-fujita.ts.net/p/spaceport-night-shift-contract/)
- [The ambient picker](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-picker/)
- [The per-study colours](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-per-study-colour/) (slice 3 of the full-colour gallery work, #1253)
- [The fleet garden](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-fleet-garden/)
- [The fleet weather](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-fleet-weather/) (the reviewed #1235 design, with the shipped #1246 addendum above it)
- [The ornaments review](https://artifacts.folk-fujita.ts.net/p/spaceport-fleet-effects/)

What the checks cover:

- `cargo test -p spaceport-sidebar --lib` covers the stage and gap
  arithmetic, the floor and clipping of every study, the 12 s seam, the same
  arguments giving the same frame, and each style's draws and points against a
  budget of its own (for example
  `ambient::alien::lock::tests::a_frame_keeps_to_the_layers_budget`). Every
  budget sits inside the layer's: 3,000 draws in a panel under 400 px wide and
  6,000 in a wider one. The fleet families also follow each agent's mark through
  the loop and hold it inside the gap, with as many as forty agents.
  It also pins the ported colours: every study's four values against the
  handoff's own table, the side the panel's light picks, that every style
  draws the theme's inks under the default setting, and that the rescue moves
  an authored ink only on a panel far from both reference sides — all 292
  values stay as written on every bundled theme, a mid-grey panel lifts the
  inks that fall short of 3:1 there while keeping their hue, and a panel on
  either reference side is untouched
  (`ambient::palette::tests`, `ambient::tests::every_style_draws_the_theme_s_inks_by_default`).
  The beacon's own tests (`ambient::beacon::tests`) pin its four promises: a
  clear fleet draws the frame an off layer makes, any blocked agent lights the
  lamp inside the gap, the frame a reduced-motion hold keeps is the full mark, and the
  count only asks whether anything is blocked.
- `cargo test -p spaceport-sidebar --lib ambient::fleet` pins the fleet reading
  and the fleet weather: the counts read the states and nothing else, the same
  arguments give the same frame and the twelve-second loop closes, the floor is
  first, no agent's weather is drawn outside the gap, nothing passes the ambient
  ceiling, only the wind and the rain are ornaments, an empty fleet or a quiet
  panel keeps the floor alone, every state lays its nodes in its own ink and
  keeps its shape through the loop with a finished node dimmer than a dozing
  one, the lattice caps its nodes at 24 with blocked first and folds the rest
  into light, a part-full fleet spreads over every row, and every frame stays
  under the review app's draw ceiling across phases, occupancies and fleets
  from empty to sixty-four agents.
- `cargo test -p spaceport-sidebar --lib ambient::garden` pins the garden: the
  same fleet at the same instant is the same frame, a fleet that changed draws
  another, an agent keeps its place while others come and go, a creature lives
  where its pane places it, no two creatures share a cell, a fleet past the cap
  shows every host and a gap with few cells only what it has room for, forty
  agents stay inside the draw ceilings, the loop closes without a seam, a held
  frame tells the four states apart with a finished creature below a dozing one,
  no creature is drawn over a row, and the pointer marks only the creature it is
  on.
- `cargo test -p spaceport-settings --lib` parses all seventy-seven spellings,
  checks the default is `off`, and refuses malformed values; it does the same
  for `ambient_colours`'s and `ambient_ornaments`'s two spellings each, checks
  a listed study draws its own pair while an unlisted one draws the theme's
  under both global settings, refuses an unknown study spelling, collapses
  duplicates, keeps a non-study spelling inert, and round-trips the list
  through a save and reload (`crates/spaceport-settings/src/tests/ambient.rs`);
  a draft that changes only one of those keys writes only that key
  (`crates/spaceport-settings/src/tests/sidebar_draft.rs`).
- `cargo test -p spaceport-sidebar --lib ambient::tests::ornaments` pins the
  parts: every style's frame opens with the floor and carries a figure, `all`
  keeps every frame exactly as the study drew it, `none` drops every ornamental
  in every style, and a thumbnail is composed under the setting in force.
- `cargo test -p spaceport-gpui --bin spaceport -- sidebar::` covers the scene:
  it exists only while a style is on, a study draws only in the gap the rows
  leave, it adds no accessibility node, an ambient tick repaints the scene and
  not the sidebar rows (`a_scene_frame_repaints_the_scene_and_not_the_sidebar_rows`),
  and both lists report the rows they paint (`the_lists_report_the_rows_they_paint`).
  The garden's own window tests (`sidebar::tests::ambient_garden`) pin what the
  pointer may do and what a held frame still knows. A press and a release on one
  creature open its row; a press in the gap that lets go on a creature opens
  nothing; a click on a row still selects the row's workspace; a click on empty
  gap opens nothing. A hover under a held frame draws the scene and not the
  rows, and a fleet that loses a creature under a held frame drops it, so a
  click where it was opens nothing. Two snapshots that differ only in their
  words are one frame.
- `cargo test -p spaceport-settings-window --lib` covers the picker's groups,
  filter and keys, and the inks a thumbnail is painted in under either setting;
  the window-level tests open it, filter, pick and close.

### Styles redesigned in 3D

Doctor Biz decided on 2026-12-27 that the 3D version of a style is its design.
All seventy-six styles are redesigned in 3D, on the camera and solids in
`crates/spaceport-sidebar/src/ambient/space.rs`. Do not hold one to the flat
geometry its handoff package describes.

- The [3D review page](https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-3d/)
  runs each style live beside the version it replaced. Build it with
  `scripts/ambient-review/build.sh`.
- The mockups above show the flat designs.
- The handoff packages still describe the flat designs. Their fixtures need
  regenerating from the 3D versions before parity means anything again.
- A style that reads the fleet keeps what it says about the agents.

### Golden parity with the handoff's comparator

**Every style this covers has since been redesigned in 3D, so a run against the
original packages now fails by design.** Use it only with a package whose
`core.js` and fixtures were rewritten to match the 3D version. The rest of this
section describes how the comparison works.

The Duty Cycle, Far Reach, Night Shift and Nearfield ports are checked against
the handoff's own geometry rather than against a translation of it.
`ambient::tests::parity` writes, for every fixture input a package ships, one
`{input, draws}` line of what this port draws there, and the package's own
`compare.cjs` compares that dump frame by frame: exact command order, primitive
types, ink roles, fill flags and vertex counts, coordinates and widths to
0.001 px, and alpha to 0.00001. One recipe runs all four:

```sh
just ambient-parity /path/to/handoff-root
```

The root holds the packages under their own names — `Duty-Cycle/`, `Far-Reach/`,
`Night-Shift/` and `Nearfield/`, each with `core.js`, `compare.cjs` and
`fixtures/` — and defaults to `$SPACEPORT_AMBIENT_HANDOFF`, then `/tmp/handoffs`.
The script copies each package to a temporary directory so the comparator reads
its own `core.js` and fixtures, runs the dump, and pipes it back through the
package's `compare.cjs`; it never edits a package and never reaches the network.

- **Node is optional.** The handoff's comparator is the only reason Node is
  needed at all, and CI has no handoff package, so a run without Node, or without
  a package, prints what is missing and exits 0. The geometry the port promises by
  itself is the in-tree suite.
- **Duty Cycle's three watch-count studies** — Dunnage, Muster and Brood — are
  the designs the Night Shift supersedes, and the port implements the Night
  Shift's. The Duty Cycle run therefore covers the seven studies the port owns,
  672 of its 1,536 fixtures. The 864 it leaves are the same 288 inputs per study
  the Night Shift package draws, and the Night Shift run covers them. Far Reach
  runs all 5,760 of its fixtures and the Night Shift all 2,880.
- **Nearfield ships its fixtures and comparator with the pack.** The earlier
  three arrived as archives, so their `fixtures/` and `compare.cjs` were unpacked
  out of them before a run; the Nearfield handoff is a directory that already
  holds `core.js`, `compare.cjs` and `fixtures/` beside each other, one
  `fixtures/<config>.json` of 288 inputs per study. Point the root at that
  directory's parent and it runs unchanged: all 2,880 of its fixtures — 288 for
  each of the ten studies — are matched exactly once, with none left over.
- **Regenerating the fixtures** is the handoff's own operation, not this
  repository's: in a package, `node check.cjs --write` rewrites that package's
  `fixtures/*.json` and `counts.json` after an intentional change to its
  `core.js`, and `node check.cjs` checks them unchanged. A regenerated package is
  a new handoff revision: re-run `just ambient-parity` against it and read the
  first frame the comparator names. Nearfield also ships `timing.json`,
  `moments.cjs` and `seeds.cjs` for its own timing, reveal and motion checks.

### Frame cost against the handoff's budget

`tests/ambient_cost` measures every style's geometry and path build, and
`what_each_new_study_costs_against_the_handoffs_budget` prints a row for each of
the thirty-seven new studies — seven Duty Cycle, twenty Far Reach, ten Night
Shift — the slowest of each family, and the slowest overall:

```sh
cargo test --release --locked -p spaceport-sidebar --test ambient_cost \
  what_each_new_study_costs_against_the_handoffs_budget -- --ignored --nocapture
```

The Nearfield's ten have their own row-per-study measurement beside it,
`what_a_frame_of_each_nearfield_study_costs`, taken per study as the family
landed; Chit is the family's slowest at 0.84 ms mean at 232 x 780.

The budget is the handoff's own, about 2 ms a frame at 232 x 780, which at the
ambient rate is a little over a tenth of one core. The measurement asserts
nothing about time — a busy machine must not fail a build — so the report is what
is read. On an otherwise quiet run on 2026-12-28 the slowest of the thirty-seven
was `Stillwater`, at 1.07 ms, which leaves 0.93 ms of the 2 ms budget.
A study that comes near it is one to cache its fixed geometry for before tuning
anything else.

The Nearfield's own rows come from
`what_a_frame_of_each_nearfield_study_costs`, which prints one row per study and
panel with the handoff's `timing.json` number for that study beside it:

```sh
cargo test --release --locked -p spaceport-sidebar --test ambient_cost \
  what_a_frame_of_each_nearfield_study_costs -- --ignored --nocapture
```

The pack's numbers are Node's at 232 x 780 over 1,440 samples a study, so they
are the shape of the cost rather than a ratio to hold the port to. Eight of the
ten spend more than its 0.2 ms geometry target, and its slowest study is Keel —
0.928 ms mean with a 2.536 ms p95, the longest tail in the family. The run's
last line names the slowest study of the port's own walk, so the two can be read
together.

The fleet weather's own rows come from `what_a_frame_of_the_fleet_weather_costs`,
one row per fleet the lattice was capped for at 232 x 780, with the draws one
frame made beside the time:

```sh
cargo test --release --locked -p spaceport-sidebar --test ambient_cost \
  what_a_frame_of_the_fleet_weather_costs -- --ignored --nocapture
```

On the machine that built the 3D version, the empty house drew its floor alone
(0.0001 ms). One agent of every state took 0.12 ms and 815 draws, and the mixed
twelve 0.20 ms and 1,097. A full lattice took 0.39 ms and 1,439, and a fleet of
sixty-four 0.48 ms and 1,515. The budget is 2 ms and 3,000 draws.

## Current caveats

- The gap comes from the frame before, so a resize shows one frame at the old
  gap before it settles.
- The ignoring release benchmark `tests/ambient_cost.rs` measures shape
  generation plus path building, not rasterisation: a native frame-time profile
  on a real 40-workspace sidebar is still to be taken (a debug fixture measures
  the ambient tick at 2.36 ms mean against 7.1–8.6 ms for a sidebar rebuild).
  Stroking paths costs far more than the geometry (fills are much cheaper).
- Native light and dark captures are still to be taken, along with native text
  contrast, focus behavior, screen-reader output and hit testing. The handoff's
  browser run only proves the web study. The fleet weather (#1246) landed
  without native before/after captures: the build machine has no GUI session,
  so its evidence is the published mockup and the Rust frame tests.
