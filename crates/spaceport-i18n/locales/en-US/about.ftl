# The About box, worded as a demoscene NFO file: every row is one line of a
# release file, its field name padded out to the same width with stops.
# Project names arrive as placeables and stay verbatim, as do the copyright
# holders' names, the license and the addresses. The addresses are placeables
# too, so Fluent isolates them and a row reads right in either direction.

# $version is the app's version, such as "0.42.0".
about-version = version...: { $version }
about-publisher = group.....: { $name } by { $publisher }
# $url is the address of this project's source.
about-repository = code......: { $url }
about-modifications = (c).......: { $name } modifications { $copyright } { $publisher }
about-original-copyright = original..: { $name } work { $copyright } { $author }.
# $url is the address of the repository's third-party notice.
about-notices = notices...: { $url }
about-license = license...: { $license }
about-summary = info......: Native workspace for terminals and AI agents, powered by Herdr and herdr-core.
# The project names are kept verbatim in every locale.
about-upstream-credits = credits...: Built on work by the { $sheprd } and { $herdr } teams.
about-unaffiliated = note......: An independent fork, not affiliated with or endorsed by the { $herdr } or { $sheprd } teams.
# A team's home page: $name stays verbatim and $url is its address.
about-upstream-team = www.......: { $name } { $url }
# A worktree build's branch and pull request: $branch and $number are its own.
about-branch = branch....: { $branch }
about-pull-request = pr........: #{ $number }
# The greeting that rides the sine wave across the top of the About box's
# stage, as a demo scene announces itself. $publisher and $name stay verbatim.
about-marquee = { $publisher } presents { $name }
about-ok = [ OK ]
# The greeting an NFO file signs off with: the tools this release file stands
# on, then the catch-all every one of them closes on. The three names stay
# verbatim, and a language keeps its own way of listing them.
about-greets = greetz....: { $gpui }, { $rust }, { $alacritty }, and all the rest.

## The transport under the 1.0 layout's stage. Every control that can act says
## what it will do; the Music toggle says it cannot, because sound arrives
## separately and a button that cannot play would be a button that lies.

# $slot and $total are the scene's number and how many there are, $scene is a
# scene's name kept verbatim, and $bpm is the tempo of its score.
about-transport-scene = { $slot } / { $total }  { $scene } · { $bpm }
# The same without the tempo: the first thing a narrow row drops.
about-transport-scene-short = { $slot } / { $total }  { $scene }
# The slot alone, where even the scene's name does not fit the row.
about-transport-slot = { $slot } / { $total }
# $bpm is a tempo in beats a minute.
about-tempo = { $bpm } BPM
about-transport-previous = Previous scene
about-transport-next = Next scene
about-transport-pause = Pause motion
about-transport-resume = Resume motion
about-transport-options = Display options
about-transport-options-close = Close display options
about-transport-expand = Expand the stage
about-transport-return = Return to the document
about-transport-music-off = Music off, unavailable
about-transport-music-on = Music on, unavailable
# The numbered scene menu the picker opens over the artwork.
about-picker = Scenes

## The display options, anchored over the artwork: what the stage draws and how
## it draws it, each a control that says what pressing it does. The captions are
## the NFO's own field names, padded out the way the document's are.

# $slot is the scene's number and $scene its name, kept verbatim.
about-options-scene = Scene { $slot } · { $scene }
about-options-palette = palette...:
about-options-style = style.....:
about-options-lettering = lettering.:
about-options-preview = preview...:
about-options-lettering-hide = Hide the lettering
about-options-lettering-show = Show the lettering
about-palette-full-color = Full color
about-palette-mono = Mono
about-palette-tint = Tint
about-style-vector = Vector
about-style-pixel = Pixel
# The local preview of the drawing on a light or a dark panel.
about-ground-dark = Dark panel
about-ground-light = Light panel

## Copying the version: the row says what happened in the space it already
## takes, so nothing on the panel moves.

# $version is the app's version, such as "0.42.0".
about-copy-version = Copy version { $version }
about-version-copied = version...: { $version } (copied)
about-version-copy-failed = version...: { $version } (select it to copy)
