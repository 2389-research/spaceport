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

## The transport under the 1.0 layout's stage. Until the renderer lands the
## stage shows one still, so the controls that would move, redraw or sound it
## announce the state they are stuck in instead of an action they cannot take.
## Every one of them keeps its name for the day slice 2 turns it on.

# $slot and $total are numbers, and $scene is a scene's name, kept verbatim.
about-transport-still = { $slot } / { $total }  { $scene }, still
about-transport-previous-still = Previous scene, still
about-transport-next-still = Next scene, still
about-transport-pause-still = Motion, still
about-transport-resume-still = Motion, played
about-transport-options = Display options
about-transport-options-close = Close display options
about-transport-expand = Expand the stage
about-transport-return = Return to the document
about-transport-music-off = Music off, unavailable
about-transport-music-on = Music on, unavailable

## The display options, anchored over the artwork. They name what the still is
## rather than offering a change it cannot take.

# $slot is the scene's number, $scene its name, $seconds the instant captured.
about-options-still = Scene { $slot } · { $scene } at { $seconds } s, still
about-options-palette = palette...: { $palette }
about-options-style = style.....: { $style }
about-options-lettering = lettering.: { $lettering }
about-options-lettering-on = on
about-options-lettering-off = off
about-palette-full-color = Full color
about-palette-mono = Mono
about-palette-tint = Tint
about-style-vector = Vector
about-style-pixel = Pixel

## Copying the version: the row says what happened in the space it already
## takes, so nothing on the panel moves.

# $version is the app's version, such as "0.42.0".
about-copy-version = Copy version { $version }
about-version-copied = version...: { $version } (copied)
about-version-copy-failed = version...: { $version } (select it to copy)
