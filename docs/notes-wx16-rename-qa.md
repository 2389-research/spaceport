# wx16 — the post-rename QA pass on user-visible strings

Crew task wx16 (backlog B4, un-iceboxed once the Spaceport rename shipped).
Base revision `a59d0f14d1` (origin/main), branch `pr/wx16-rename-qa`.

Three questions, in the order the task asks them: does any string the user
reads still carry a name from before the rename, does any of them bypass
`spaceport-i18n`, and do labels and messages agree with each other. Two lanes
are somebody else's this cycle — `crates/spaceport-settings-window`,
`crates/spaceport-menu`, and the app-side files they own — so findings there
are reported by `file:line` and not touched.

The headline: the rename itself is done. Every shipped surface that names the
product names it Spaceport, every `Sheprd` still on screen is an upstream
project or an installed program whose name is a compatibility promise, and the
one brand word left over is not a name at all — it is the noun **"the GUI"**,
still used for this app in ten messages and one toast.

## Where the user actually reads these strings

- **The Fluent catalog**, `crates/spaceport-i18n/locales/en-US/*.ftl`, reached
  by `fl!`/`i18n::message` and, for errors, by `Localize::localize()`. Every
  window, menu, page, popover, dialog, tooltip, notice and localized error is
  one of these.
- **Text that is English by decision** (`docs/i18n.md`, "Scope"): `spaceport
  --help` and command output (`crates/spaceport-gpui/src/cli/`,
  `src/control/`), `--json` keys, logs, and `docs/cli.md`.
- **Text the app installs into other tools**: `skills/spaceport/SKILL.md`.
- **Platform text**: `scripts/release/installer/en-US.isl`,
  `scripts/release/spaceport.desktop`, `assets/macos/Info.plist`.
- **Literals still waiting for a message** (`docs/i18n.md`, "What is left").

## 1. Names from before the rename

### 1.1 "the GUI": the one real leftover

The app that became Spaceport wrote its settings to `config-gpui.toml` and
called its own shortcuts "GUI shortcuts". The current files are
`spaceport/config.toml`, managed, with `config.local.toml` beside it
(`crates/spaceport-client/src/settings_files.rs:3-7`); `config-gpui.toml`
survives only as the *legacy personal* name a migration moves away from
(`settings_files.rs:54`). The noun "GUI" as a name for the app or its config did
not follow. It is still on screen:

| Message | Where the user sees it |
| --- | --- |
| `app-load-config-failed = Load GUI config: { $error }` (`app.ftl:3`) | the start-up notice |
| `daemon-warning-peer-user = … then reconnect the GUI.` (`daemon-warning.ftl:7`) | the local-socket warning card |
| `daemon-warning-socket-permissions` `[yes]` / `*[no]` (`daemon-warning.ftl:11-15`) | the same card |
| `daemon-warning-directory-permissions` `[yes]` / `*[no]` (`daemon-warning.ftl:16-20`) | the same card |
| `menu-chrome-reload-gui-config = reload GUI config` (`menu-chrome.ftl:12`) | the in-window menu bar |
| `menu-settings-load-failed = Load GUI config: { $error }` (`menu-settings.ftl:3`) | the Keyboard Shortcuts page |
| `menu-settings-shadowed = Used by a Herdr or GUI shortcut` (`menu-settings.ftl:23`) | a custom command's refusal |
| `palette-badge-command = GUI action` (`palette.ftl:13`) | the command palette's badge |
| `settings-theme-follow-description = … instead of a GUI choice.` (`settings.ftl:95`) | Settings > Theme |
| `window-device-themes-save-failed = Save GUI config: { $error }` (`window-device-themes.ftl:4`) | a device theme's save failure |

And once outside the catalog, as a toast the window shows itself:

- `crates/spaceport-gpui/src/preferences.rs:71` —
  `format!("Save GUI config: {error}")` goes to `notices.show(Cause::Configuration, …)`
  when a window preference fails to save. Its own test pins the text at
  `preferences.rs:388`.

"GUI" is also, correctly, *not* translated where it names the CLI surface it
already names: `settings.ftl:181` ("Terminal is for other clients only") and
`settings.ftl:194` ("its terminal client reads too") describe *other* client
programs against Herdr, and stay.

Proposed wording, in the app's own settled words (`docs/i18n.md`;
`notes-error-jargon.md` says this app is **Spaceport** or **this app**):

| Message ID | Before | After |
| --- | --- | --- |
| `app-load-config-failed` | Load GUI config: { $error } | Load settings: { $error } |
| `daemon-warning-peer-user` | … then reconnect the GUI. | … then reconnect Spaceport. |
| `daemon-warning-socket-permissions` (`[yes]`, `*[no]`) | … then reconnect the GUI. | … then reconnect Spaceport. |
| `daemon-warning-directory-permissions` (`[yes]`, `*[no]`) | … then reconnect the GUI. | … then reconnect Spaceport. |
| `menu-chrome-reload-gui-config` | reload GUI config | reload settings |
| `menu-settings-load-failed` | Load GUI config: { $error } | Load settings: { $error } |
| `menu-settings-shadowed` | Used by a Herdr or GUI shortcut | Used by a Herdr or Spaceport shortcut |
| `palette-badge-command` | GUI action | Spaceport action |
| `settings-theme-follow-description` | … instead of a GUI choice. | … instead of a choice made in Spaceport. |
| `window-device-themes-save-failed` | Save GUI config: { $error } | Save settings: { $error } |

`menu-settings-shadowed` then reads exactly as the command line already words
the same refusal — `crates/spaceport-gpui/src/control/client/settings/text.rs`
says `used by a Herdr or Spaceport shortcut`. Message IDs stay as they are: per
`docs/i18n.md` an ID is a stable identifier, not English.

`daemon-warning.ftl:3-4`'s comment ("… 'the GUI' is this app") states the old
name as the rule and moves with them.

The toast at `preferences.rs:71` should become
`fl!("app-load-config-failed", error = error.localize())`-style once the
message above reads "settings" — it is the same failure the two catalog
messages already word, and the only reason it is still a literal is that the
module has no message yet.

### 1.2 Checked and correct: every other `Sheprd` on screen

These are *not* leftovers. Each is a proper name the rename must not touch, and
each already has a guard in the tree:

| String | Why it stays |
| --- | --- |
| `SHEPRD_NAME = "Sheprd"` (`about.rs:24`) in `about-upstream-credits` / `about-unaffiliated` | the upstream project whose work this fork builds on; `about/tests/en_xa.rs:24` asserts both upstream names reach the box |
| `UPSTREAM_REPOSITORY`, `WEBSITE = "https://herdr.dev/"` (`about.rs:22-23`) | the two upstream teams' own addresses |
| `sheprd-acp` in `--help`, `docs/cli.md`, errors | the installed program's name. Guarded by `spaceport-acp/tests/branding.rs:21`, `agent_skill/tests/branding.rs:6`, `window/tests/report_issue.rs:70`, `settings/src/tests/generated_guidance.rs:16`, `client/src/localize/tests/version_guidance.rs:32`, `chat/tests/start_branding.rs:49`, `menu/version_mismatch_tests/version_guidance.rs:24` |
| `CFBundleIconFile = Sheprd.icns`, `CFBundleIconName = Sheprd` (`assets/macos/Info.plist:14-15`) | frozen artwork names: the compiled catalog key, the installed filename and the plist must agree or macOS 26 falls back to the soft flattened icon (`assets/icons/README.md`, `docs/spaceport/evidence/c5-install-isolation.md:110`, `scripts/release/tests/test_app_name.py:60-72`) |
| `Sheprd.app` / `Herdr.app` in `REMOTE_PROGRAM_DIRS` (`chat.rs:166-170`) | older supported bundle names a remote `sheprd-acp` may still live in; `Spaceport.app` is searched first |
| `herdr-ui` Markdown fence (`chat-core/src/prepared.rs:477`, `skills/spaceport/SKILL.md`) | the fence language agents already write; renaming it would stop existing agent cards rendering |

`crates/spaceport-gpui/README.md`, `design/sheprd-website/`, and `site/` still
say Sheprd throughout. They are historical references and a parked static site,
not shipped text, and are out of scope here.

## 2. Strings that bypass `spaceport-i18n`

`python3 scripts/check-i18n.py` passes: 2075 messages in 112 files are valid and
used, and no `// i18n: migrated` module holds an English literal. The gaps are
all in modules not marked migrated yet, which the script cannot see. Re-checked
against `docs/i18n.md`'s "What is left", these are still literals, in this
lane's crates, and each reaches the user:

| Literal | Where | Shown as |
| --- | --- | --- |
| `"Show {name}"` | `crates/spaceport-gpui/src/jump_list.rs:44` | a Windows jump-list task title |
| `"The pane is already in that tab."`, `"A zoomed tab cannot give or take panes. Unzoom it and try again."`, `"Herdr left the pane where it was."` | `crates/spaceport-gpui/src/pane_move.rs:130-132` | a refused pane move |
| `"Forwarding port {remote_port} to 127.0.0.1:{local_port}"`, `"Port {remote_port} forward ended: {reason}"` | `crates/spaceport-gpui/src/port_forward.rs:141,145` | port forward toasts |
| `"Save GUI config: {error}"` | `crates/spaceport-gpui/src/preferences.rs:71` | a save-failure toast (§1.1) |

Each needs a new message before it can move, so each is reported rather than
fixed: this cycle may not add to the catalog. Proposed homes, following the
`file:line`-per-feature rule (`docs/i18n.md`, "Adding a message"):

| New ID | English |
| --- | --- |
| `jump-list-device = Show { $device }` (new file `jump-list.ftl`) | Windows jump-list row |
| `pane-move-same-tab = The pane is already in that tab.` | `pane-move.ftl` |
| `pane-move-zoomed = A zoomed tab cannot give or take panes. Unzoom it and try again.` | `pane-move.ftl` |
| `pane-move-refused = Herdr left the pane where it was.` | `pane-move.ftl` |
| `port-forward-started = Forwarding port { $remote } to 127.0.0.1:{ $local }` | `port-forward.ftl` |
| `port-forward-ended = Port { $port } forward ended: { $reason }` | `port-forward.ftl` |

The one literal on `docs/i18n.md`'s list that should *not* become a message is
the caffeine assertion's reason, `"{} keeps the {target} awake"`
(`crates/spaceport-gpui/src/caffeine.rs:375-379`). It is handed to the OS
keep-awake API — `keepawake::Builder::reason` — and is therefore read back in
`systemd-inhibit --list` or `pmset -g assertions`, not in the app's own window.
It already names the product correctly (`crate::constants::WINDOW_TITLE`);
translating it would put a language-dependent string into a power-management
listing. Worth a `// i18n: data` marker and a line in `docs/i18n.md`'s "What is
left", rather than a message.

The remaining entries in `docs/i18n.md`'s list live in the two lanes this pass
does not edit — "Follow Herdr" and the theme search placeholder in
`crates/spaceport-settings-window`, and the daemon error fallback in
`crates/spaceport-gpui/src/menu.rs` (§4).

One more shape worth naming, though it is a log artifact rather than something
on screen: `crates/spaceport-client/src/compat.rs:45-58` builds the closing
sentence in Rust — `format!(" (version {version})")`, `format!("update
{APP_NAME}")` or `"run `herdr update` and reconnect"` — and
`Error::EndpointGeneration` and `Error::BridgeIncompatible` splice it into their
`#[error]` `Display` (`client/src/error.rs:107,168-169`). The *localized*
text is already right: the two messages take `{ $fix }` and select on
`[app]`/`[daemon]` (`error-client.ftl:13,17,37`), fed by `fix()` in
`client/src/localize/root.rs:23-28`. The fragments exist because
`assert_localized` holds each English `Display` byte-equal to its message, so
the `Display` has to reproduce both branches by concatenation. It works today
and says nothing wrong; it is worth a selector-shaped `Display` only if a third
branch ever appears, since the two spellings must stay in step by hand.

## 3. Labels and messages that disagree with each other

### 3.1 One noun per thing: `Herdr server` still means the daemon

`notes-error-jargon.md` settled "the daemon" and listed `version-mismatch.ftl`
and `status-bar.ftl` as deliberately left for whoever settled the word in the
whole window. That is this pass, and the word is settled — so these are the
eleven values still saying "server" for it:

| Message | Before | After |
| --- | --- | --- |
| `version-mismatch-daemon-old` (`[local]`, `*[host]`) | The Herdr server on this device / on { $host } … | The Herdr daemon on this device / on { $host } … |
| `version-mismatch-daemon-silent` (`[local]`, `*[host]`) | The Herdr server … did not answer this app's handshake | The Herdr daemon … did not answer |
| `version-mismatch-client-old` (`[local]`, `*[host]`) | The Herdr server … is newer than this app supports | The Herdr daemon … is newer |
| `version-mismatch-client-old-unknown` (`[local]`, `*[host]`) | The Herdr server … is newer than this app supports | The Herdr daemon … is newer |
| `status-bar-starting-daemon` (`status-bar.ftl:7`) | Starting Herdr server... | Starting the Herdr daemon… |
| `host-menu-server-keybindings` (`host-menu.ftl:7`) | Use server keybindings | Use the daemon's keybindings |
| `devices-wsl-intro` (`devices-wsl.ftl:11`) | … and its server started if it is installed | … and its daemon started if it is installed |

`crates/spaceport-live/src/state.rs:44` carries the `Display` that
`assert_localized` holds equal to `status-bar-starting-daemon`, so it moves in
the same change (it is an English `Display` for logs and is marked
`// i18n: data` because of the equality test, not because it is data).

### 3.2 The app is not "a client"

Three values still call Spaceport a client, which `notes-error-jargon.md`
settled as "this app / Spaceport":

| Message | Before | After |
| --- | --- | --- |
| `menu-settings-unsupported` (`menu-settings.ftl:28`) | Not supported by this client | Not supported by this app |
| `error-unsupported-command` (`error.ftl:77`) | This command action is not supported by this client. | … by this app. |
| `error-chat-rejection-unsupported` (`error-chat.ftl:82`) | this chat program is older than this client; … | … older than this app; … |

### 3.3 "Herdr 2", "Herdr Core" and "herdr-core" are one runtime with three names

- `commands.ftl:40-41` — "New Herdr 2 Terminal", "Mirror Herdr 2 Pane"
- `core-terminals.ftl:4,6,8,21` — "Herdr 2 terminals", "Connecting to
  herdr-core…", "herdr-core is unavailable: { $reason }", the sidebar's "Herdr 2"
- `settings.ftl:170` — "New terminals use Herdr 2"
- `settings-general.ftl:13` — "Enable Herdr Core", and
  `add-device.ftl:15`, `core-feature.ftl:2`, `status-bar.ftl:12-13` — "Herdr
  Core is disabled", "Herdr Core connected", "Herdr Core not connected"

The prose convention in `AGENTS.md` is *herdr-core (`hc`, Herdr 2)*: the program
is `herdr-core`, the product is Herdr 2. "Herdr Core" is neither spelling and
appears five times. Settle it as **Herdr 2** for the product in labels and
headings, and keep `herdr-core` where it names the binary or a file. Of the five,
`settings-general-herdr-core` is a **settings-window lane** value (§4); the other
four are this lane's and are reported, not edited, with the rest of the catalog.

### 3.4 Ellipses: `…` or `...`

51 catalog values use `…`; 33 use ASCII `...`. Both look fine alone, and the
mix shows inside single surfaces:

- the saved device's menu says `Rename…`, `Forward port…`, `Terminal theme…`
  and then `Search themes...` (`host-menu.ftl:4,8,9,44`);
- its rename reads `Renaming…` (`host-menu.ftl:25`) while the pane's and the
  tab's read `Renaming...` (`pane-menu.ftl:27`, `tab-menu.ftl:20`);
- the menu bar says `Close Pane...` and `Close Tab...` (`menus.ftl:18-19`)
  while the command catalog says `Move Pane…` (`commands.ftl:37`).

`…` is the majority and the typographically correct one (and `en-XA`/`en-XB`
do not care either way). The ASCII values to change, all of them, are:

`core-terminals-connecting`, `host-menu-theme-search`, `integrations-working`,
`log-window-working`, `log-window-export`, `log-window-choose-destination`,
`log-window-preparing-clipboard`, `menu-settings-search`,
`menus-close-pane`, `menus-close-tab`, `palette-placeholder`,
`palette-loading-projects`, `palette-opening-project`, `pane-menu-renaming`,
`settings-fonts-loading`, `settings-fonts-search-placeholder`,
`settings-integrations-search-placeholder`, `settings-theme-search-placeholder`,
`settings-theme-count-discovering` (both branches),
`settings-theme-thumbnail-loading`,
`settings-loading`, `settings-finishing`, `status-bar-connecting`,
`status-bar-starting-daemon`, `tab-menu-renaming`, `theme-picker-search`,
`theme-picker-saving`, `theme-picker-loading`, `window-input-copying`,
`window-input-copy-finishing`, `window-input-copy-cancelling`,
`worktree-popover-note`.

`about.ftl` uses runs of dots as NFO field padding (`version...:`), which is
typography, not an ellipsis, and stays.

### 3.5 Menu rows: Title Case or sentence case

The menu bar, the pane menu, the tab menu and the command catalog are Title
Case (`Close Pane`, `Split Right`, `Move Pane…`). The saved device's menu is
sentence case for the same kinds of rows:

- `host-menu.ftl:5-10` — `Mute notifications`, `Forward port…`, `Terminal
  theme…`, `Remove device…`

and the same action is spelled both ways: `tab-menu-mute = Mute Notifications`
(`tab-menu.ftl:8`) against `host-menu-mute = Mute notifications`
(`host-menu.ftl:5`). Title Case for menu rows, sentence case for page titles,
descriptions and status lines, is what the rest of the catalog already does;
the saved device's menu is the one verbal surface that ignores it.
`device-tags.ftl:3-4,8` (`Move to…`, `Also tagged…`, `New group…`) is fine — one
capitalized word is both styles.

## 4. Findings in the two lanes this pass does not edit

Reported by `file:line`, unchanged:

**`crates/spaceport-settings-window` and its app-side files**

- The theme the UI calls "Follow Herdr" is also the value stored in
  `config.theme`: `crates/spaceport-settings/src/theme.rs:16` is
  `FOLLOW_HERDR: &str = "Follow Herdr"` marked `// i18n: data`, and
  `theme.rs:75-79,147` compare against it. So the row can never be translated
  without a config migration — which is right, and worth knowing before someone
  reads `settings-theme-follow-herdr` (`settings-theme.ftl:15`) and translates
  it as if the text were the app's own. `settings-theme-follow = Follow Herdr's
  theme` (`settings.ftl:94`) is the description's name for the same choice, and
  the two differ only by a possessive.
- `crates/spaceport-settings-window/src/ui.rs:40` maps `Source::Spaceport` to
  `settings-source-herdr-ui`, an ID whose value is already `Spaceport`. The ID is
  fine (IDs are stable); flagging it only because the next reader will wonder.
- `settings-general-herdr-core = Enable Herdr Core`
  (`crates/spaceport-i18n/locales/en-US/settings-general.ftl:13`) — §3.3.
- `settings-general-herdr-core-description = Adds Core terminals and groups.
  Requires restart.` (`settings-general.ftl:14`) — "Requires restart." is the
  only place in the catalog that says it that way; everywhere else names the app
  and the action ("Restart Spaceport to apply this change.",
  `settings-general-herdr-core-restart`, line 15 of the same file).
- The theme search placeholder and the muted-notifications badge tooltip are
  the two remaining entries on `docs/i18n.md`'s "What is left" list that belong
  to this lane; this pass did not open those files to confirm where each
  literal sits.

**`crates/spaceport-menu` and its app-side files**

- `crates/spaceport-gpui/src/menu/settings.rs:521-532` `reach_note` and
  `crates/spaceport-i18n/locales/en-US/menu-settings.ftl:23-28` word the six
  shortcut refusals differently from the command line's own six
  (`crates/spaceport-gpui/src/control/client/settings/text.rs:22-33`):

  | Reason | Keyboard Shortcuts page | `spaceport keybinds list` |
  | --- | --- | --- |
  | shadowed | Used by a Herdr or GUI shortcut | used by a Herdr or Spaceport shortcut |
  | taken | Used by an earlier command | an earlier custom command has the same keys |
  | needs modifier | Needs a modifier key | a key without a modifier would swallow typing |
  | no prefix | No usable prefix key | no prefix key is configured |
  | over limit | Beyond the { $limit }-shortcut limit | past the shortcuts one command may have |
  | unsupported | Not supported by this client | keys this app cannot type |

  One surface should win. The command line's are longer and say what the user
  can do; the page's fit under a keycap. Either is defensible — what is not is
  two spellings of one refusal, one of which still says "GUI" and "client".
- The daemon error fallback in `crates/spaceport-gpui/src/menu.rs`
  (`docs/i18n.md`, "What is left").

## 5. Fixed in this change

Only text that is English by decision, so no catalog file moves this cycle:

| File | Before | After |
| --- | --- | --- |
| `crates/spaceport-gpui/src/control/client/settings/text.rs:30` | `"keys this client cannot type"` | `"keys this app cannot type"` |
| `crates/spaceport-gpui/src/cli/control/settings.rs:121` | `Herdr's custom commands this client cannot reach; exits 1 if any.` | `… this app cannot reach; exits 1 if any.` |
| `docs/cli.md:10` | `what only this client knows or draws` | `what only this app knows or draws` |
| `docs/cli.md:112` | `Read this client’s idle estimate … when the client has no usable age` | `Read this app’s idle estimate … when the app has no usable age` |
| `docs/cli.md:120` | `the legacy endpoint catalog` | `the legacy host catalog` (the settled word is *host*; `notes-error-jargon.md`) |

`family_help.txt` is regenerated with `python3 scripts/help-snapshot.py --write`
because `control/client/tests/family_help.rs` compares it byte for byte, and
`control/client/settings/tests.rs` now asserts that no shortcut refusal reason
calls the app a client.

## 6. Deliberately left

- **Every catalog value in §1.1, §3 and the missing messages in §2.** This
  cycle does not edit `crates/spaceport-i18n/locales/`; the tables above are the
  change to make, mechanically, in one follow-up whose only risk is translated
  length. `en-XA` grows about 40%, and "Spaceport" is longer than "GUI" in six
  of the ten §1.1 values — the daemon warning card and the palette badge are the
  two to look at in `en-XA` before shipping.
- **`sheprd-acp`, `Sheprd`, `Sheprd.icns`, `herdr-ui`.** §1.2: each is a
  proper name, a compatibility promise, or an agent-facing fence.
- **`herdr update`, `herdr`, `herdr-core`, `checkout`, `branch`, `workspace`,
  `pane`, `tab`, `host`, `device`, `SSH`, `PATH`, `HOME`, `XDG_*`** and every
  config key: the user's own words or names they type.
- **`docs/cli.md:333`, "as the daemon client does".** It describes the daemon's
  own client library to a reader debugging the Windows pipe, not this app.
- **`skills/spaceport/SKILL.md`.** Its `description` reads "Use Spaceport client
  commands for …", which is the CLI-as-a-client sense and is what an agent sees
  before loading the skill; changing the frontmatter on a terminology pass would
  change how agents find it for no clarity gained. Its body already says
  "Spaceport's own features" where the distinction from `herdr` matters.
- **`crates/spaceport-gpui/README.md`, `site/`, `design/sheprd-website/`.** An
  explicitly historical upstream reference and a parked site; not shipped text.
- **No new message IDs, and no ID renames.** Per `docs/i18n.md` an ID is a
  stable identifier; `menu-page-about-herdr-ui`,
  `settings-source-herdr-ui` and `menu-settings-unsupported` keep their names
  while their values are what §1.1 and §3.2 change.

## 7. How this was checked

- `grep -rn 'Sheprd\|sheprd'` over `crates/`, `assets/`, `scripts/`, `skills/`,
  `docs/cli.md`, and every English `.ftl`, then each hit read against the guard
  that owns it (§1.2).
- Every English string literal outside a `// i18n: migrated` module, found by
  running `scripts/check-i18n.py`'s own `literals`/`shown_english` scanners over
  the app crates with test modules excluded, so the search uses the same
  definition of "reads as English" the CI check does.
- The catalog read for one noun per thing against `notes-error-jargon.md`'s
  table, and for ellipsis and capitalisation by counting `…` and `...` per
  `.ftl` file and reading the hits.
- `python3 scripts/check-i18n.py` (2075 messages, 112 files, all valid and
  used) and `python3 scripts/help-snapshot.py --check`.
