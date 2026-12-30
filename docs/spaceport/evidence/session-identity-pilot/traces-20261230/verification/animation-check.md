# Animation check for the focused Working badge

One-off check with the same launch recipe as the trace (`--conditions` run
used effects off, a focused window, a Working stub `pi` agent and the busy
transcript). Two root screenshots 0.5 s apart were cropped inside each badge's
art zone (not the terminal behind it) and compared with
`magick compare -metric AE`:

| Condition | Crop box (80x100, 70x70 or 40x40) | Pixel difference (AE) | Result |
| --- | --- | ---: | --- |
| Callsign | mark box | 0 | static |
| Orrery | orrery art zone | 48.10 | moving (globe/satellite moved) |
| Sprite | creature art zone | 1220.87 | moving (creature animation) |

The `*-0.0s.png` and `*-0.5s.png` images here are those crops. This confirms the
Working focused agent's Orrery and Sprite art actually animates while Callsign
stays, so the trace measured animated treatments rather than static badges.
It does not observe the governor `Level`.
