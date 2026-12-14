# What each design role means on screen

An agent needs your input. On an iPhone you may see “Needs you”; on Android you may see “Waiting for you”. Both describe `agent.attention`. The name tells us what the person needs to know, not what color to paint a dot.

The [catalog](https://artifacts.folk-fujita.ts.net/p/spaceport-widget-catalog/) and [platform comparison](vibes.md#design-roles) show which controls use these roles. This guide explains who chooses each value and what to do when it is missing. It describes source at [033e1e30a](https://github.com/2389-research/spaceport/tree/033e1e30af83111dc8ff1b8b3619b68ccc8963dc), not results from devices.

## Who decides how a role looks?

Each client owns its rendering. Desktop uses the loaded [theme](../crates/spaceport-settings/src/theme.rs) and [sidebar settings](../crates/spaceport-sidebar/src/agents.rs). iPhone and iPad use SwiftUI, UIKit and [SessionChrome](../mobile/apple/Sources/AgentRail.swift). Android uses native views and [PhoneUi](../mobile/android/app/src/main/java/ai/spaceport/mobile/PhoneUi.kt). The [mobile controller](../mobile/rust/src/projection.rs) passes on status, not colors. Don't add these role names to the protocol or a user's config.

| Role | What to check | How the owning client chooses the value and handles exceptions |
|---|---|---|
| `text.primary` | The title stays readable when you select its row. | Desktop uses `Theme.foreground` or `text_on` for a filled background. Apple uses the primary label color or an explicit light/dark pair. Android uses `PhoneUi.ink` on its dark background. |
| `text.secondary` | A path below a session name is quieter than the name but still readable. | Desktop uses `subtext()` or `muted`; high contrast raises muted text contrast. Apple uses `.secondary`. Android uses `PhoneUi.muted`; check it against both panel and page backgrounds. |
| `surface.raised` | You can tell where the sidebar ends and the terminal begins. | Desktop uses the sidebar override or `Theme.surface`. Apple uses the system's secondary background. Android uses `PhoneUi.panel` over `bg`, even in light mode. |
| `action.accent` | A selected option looks different from a request for attention. | Desktop uses `Theme.primary()`. The Windows system accent is optional; otherwise use the theme accent. Apple uses `accentColor`, Android `PhoneUi.accent`. If colors coincide, check the words and control state. |
| `agent.attention` | Identify which agent needs you without seeing the dot. | The client maps `blocked` as described below. Never infer a request from an unknown status. |
| `agent.working` | With animations off, can you distinguish a running agent from an idle one? | Desktop uses `status_indicator`, Apple `PaneActivity.working.color`, Android the working color in `PhoneUi.row`. Check the static mark and wording separately; do not infer activity from motion. |
| `type.body` | Enlarge a session name. Its last line should not cover the next row. | Desktop uses `FontConfig` and fallback fonts. Apple uses system text styles for labels; the terminal has its own size setting. Android uses scaled text sizes. Test fixed-size key labels separately. |
| `spacing.control` | Press the label and then the track. Only a whole-row switch should respond to both. | Desktop control builders set the hit area. Apple controls use native padding. Android uses `dp` for spacing, not font scale. If text grows beyond the minimum size, check wrapping before reducing the hit area. |
| `icon.agent` | An agent without artwork still has a readable name. | Desktop `AgentIcon::from_identity` falls back to `Generic`. Apple `AgentBadge` and Android `agentBrand` callers can show initials. Check the containing row's accessible name, not just the decorative image. |
| `motion.feedback` | A person who misses the animation can still tell what changed. | Desktop uses `spaceport-motion`. Apple checks reduced motion for the attention pulse. Android status dots can be static. In every case, check the final state without movement. |

## Follow a blocked agent from the daemon to the screen

1. The daemon reports `blocked`. This tells us the agent needs attention. It does **not** give permission to approve anything.
2. Desktop displays a status mark and, when `state_text` is enabled, a localized label or the integration's own words. Apple uses the accent mark and the title “Needs you” on the activity label. Android's `PhoneUi.row` uses the accent dot and adds “Waiting for you” to the description when the brand name is present.
3. Remove the brand name. Android now depends on the detail text supplied by the caller. With the display hidden, ask a screen-reader user to identify the agent and its state. Record what they hear. A missing label is a finding only if reproduced.

## When a mapping is missing

Don't guess that an unrecognized or absent state means idle. Desktop can show the small unknown dot without a status word. On Apple, `PaneActivity` can return no activity. On Android, a non-null unrecognized status falls through to a muted dot; a branded row can still include the supplied status text. A missing value and a reported `unknown` are distinct inputs. Check that the agent remains identifiable, stale observations do not appear live and no action runs automatically.

If a client has no equivalent for a new role, mark that entry **unmapped** in the comparison. Name the affected control, its owner and what the user sees instead. Do not present an intended fallback as implemented. Use [the shared cases](https://github.com/2389-research/spaceport/issues/638) to test the change before claiming support.

## Record platform exceptions

For example: **`action.accent` · Windows · desktop settings owner.** The [system accent lookup](../crates/spaceport-settings/src/accent.rs) uses Windows APIs. Other desktop platforms retain the theme accent. To verify, compare the same selected control with a chosen theme accent and with the system preference. Record the OS, build and result. Use the same format for other exceptions: role, platform, owner, difference, reason, fallback and evidence.

## Keep terminal colors separate

Changing a button color must not recolor command output. Desktop keeps terminal cells in `Theme.palette`; `Theme::ink` is for the surrounding interface. Apple uses [TerminalAppearance](../mobile/apple/Sources/TerminalAppearance.swift) for the terminal. Android keeps its terminal palette in [TerminalLayout.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalLayout.kt). Test with a synthetic color sample, never a personal transcript.

## What remains unverified

Screen readers, text scaling, reduced motion and appearance changes need native checks on [desktop](https://github.com/2389-research/spaceport/issues/639), [iPhone and iPad](https://github.com/2389-research/spaceport/issues/640) and [Android](https://github.com/2389-research/spaceport/issues/641). Record results independently in [the evidence catalog](https://github.com/2389-research/spaceport/issues/643).
