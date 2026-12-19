# About Music

The ten four-channel `M.K.` tracker modules the About box's scenes carry, one
each, unmodified from the About kit's `reference/music/`. Display number `01`
plays `10.mod`, so the file names are the kit's and not the picker's: read
`crates/spaceport-gpui/src/about/scenes.json` for which scene plays which file,
and `crates/spaceport-gpui/src/about/render/score.json` for each one's loop
length and the periods its score strip draws.

They are original compositions the kit generates with its own `compose.py`;
running that script rewrites all ten, so treat these as supplied assets rather
than something to edit by hand. `crates/spaceport-sound/src/tracker.rs` decodes
them for the About box, and its tests hold every module to these bytes.
