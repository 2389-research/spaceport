# Decided changes

Doctor Biz decided the spec's 96 open questions on 2026-12-02.
This plan groups the resulting work into branches, each with its own PR.

## Where things live

- `decisions.tsv` is the Git copy of the decisions page, https://artifacts.folk-fujita.ts.net/p/spaceport-behavior-decisions/.
- `decided-targets.jsonl` gives each changing row its target behavior and its package.
- `apply_decisions.py DATE` writes both into `behavior-spec.csv`.
  Each decided row's `open_questions` starts with `Decided 2026-12-02:`.
  Each targeted row's `expected_behavior` ends with `Decided target (2026-12-02, not built yet): ...`.
- The CSV stays canonical. When a change lands, replace the target note with the built behavior.
  Clear the row's `defects` entry at the same time.
  Then move the row to Verified once its regression test passes.

## Counts

| Decision | Rows |
| --- | --- |
| Change code | 67 |
| Change docs or spec text | 8 |
| Keep as is | 12 |
| Verify or add a test | 2 |
| Defer to a native check | 1 |
| Resolved before the decisions | 6 |

The 11 Verified rows whose code must change went back to Spec'd: CLI-032, CLI-060, CMD-009, CONN-044, CONN-070, CONN-089, NAV-020, SET-005, SYS-049, SYS-056, TERM-067.

## Packages

Build each package test-first on its own branch from current `origin/main`.
Each regression test must fail before the fix.
Update the user docs named here in the same change.

### security (`fix/security-decisions`)

Rows: CHAT-032, CHAT-067, CLI-032, CONN-001, CONN-007, CONN-033, SYS-038, TERM-028, TERM-075.

- Each change narrows what an untrusted input or another process can do.
- TERM-028 changes what a background host's program can do; note it in the commit body.
- TERM-075 must keep IME composition working in masked fields; test both.
- Run one independent review on the main model, as the global rules require for security changes.

### cli-contract (`fix/cli-contract-decisions`)

Rows: CHAT-048, CLI-003, CLI-011, CLI-060, CLI-064, CLI-078, CLI-079, CLI-082, CMD-053, CONN-044, CONN-060, CONN-070, CONN-106, NAV-020, SYS-019.

- Update `docs/cli.md` for every changed exit code, message and wait condition.
- Update `skills/spaceport/SKILL.md` when a command's contract changes, such as `run` and `wait online`.
- CLI-060, CLI-078, CLI-082 and CMD-053 change exit codes that scripts may test.
  Use `fix(cli)!:` or a `BREAKING CHANGE:` footer where a script's result changes.
- CLI-079 rewrites the installed skill at every start, but only after the user accepted it.

### hosts (`fix/host-decisions`)

Rows: CMD-009, CMD-048, CONN-012, CONN-041, CONN-058, CONN-059, CONN-098, GAP-020, GAP-028.

- CONN-012 and CMD-048 depend on the update route per platform. Read main's Sparkle stable-channel work (aba299bb8) first.
- New user-facing words go through Fluent.

### core-lifecycle (`fix/core-lifecycle-decisions`)

Rows: CONN-089, CONN-090, NAV-104.

- Read main's #403, "Design the remaining Herdr 2 lifecycle slices", before starting; it may already plan these.
- CONN-089 needs a Core id on each queued kill and a bounded retry. Test both the retry and the bound.
- Use `just test-core` with an explicit `HERDR_CORE_TEST_BINARY` for the live check.

### sidebar (`fix/sidebar-decisions`)

Rows: NAV-009, NAV-015, NAV-018, NAV-054, NAV-055, NAV-077, NAV-096, SET-064.

- NAV-055 drops existing Overview pins once; say so in the changelog subject or body.
- NAV-054 must read an old marks file that names Failed as Idle. Test that file.
- NAV-009 and NAV-077 change the chrome preferences file. Keep old files readable.

### tabs-and-menus (`fix/tab-menu-decisions`)

Rows: CHAT-014, CHAT-020, CMD-005, CMD-056, CMD-077, CMD-097, NAV-037, NAV-042, TERM-044, TERM-067.

- TERM-044 changes a default shortcut on Linux and Windows. Mark it in the changelog.
- NAV-042 needs Herdr's clear-label operation. Confirm it against an installed `herdr` in the test sandbox, and never patch Herdr.
- CHAT-014 changes the closed-tabs key. Keep old saved records readable or drop them deliberately.

### settings (`fix/settings-decisions`)

Rows: SET-005, SET-015, SET-023, SET-027, SET-040, SET-062.

- SET-062 adds headless AccessKit coverage. It does not replace the native check.
- Main moved settings pages into `spaceport-settings-window` (#401). Work on the moved files.

### i18n (`fix/i18n-decisions`)

Rows: NAV-043, NAV-074, SYS-049.

- Add `en-US` messages and check the pseudo-locales, as `docs/i18n.md` describes.

### app-lifecycle (`feat/app-lifecycle-decisions`)

Rows: CHAT-051, SET-060, SYS-018, SYS-053, SYS-054, SYS-056, TERM-003.

- This package adds features. Split it if a PR passes about 600 changed lines.
- SYS-056 makes the app single-instance on macOS and Linux. A second launch hands its target to the running app over the control socket.
- SET-060 adds launch at login on macOS through SMAppService. Signed and unsigned builds may behave differently; test both.
- TERM-003 animates the cursor through `crate::motion` and respects reduced motion.
- SYS-053, SYS-054, SYS-056 and SET-060 need a native desktop check. They stay unverified until one runs.

### docs-and-spec (`docs/decided-doc-fixes`)

Rows: CHAT-040, CHAT-050, CHAT-078, CONN-037, CONN-046, GAP-029, SET-020, SET-034, SYS-023, SYS-032.

- Fix the comments, crate docs and spec text the targets name.
- GAP-029 also changes a test's expectation; run that test.

### native-checks

Row: NAV-091.

- Run tab tear-off by hand on macOS, X11 and Wayland once a desktop is free.
- Fix only the platforms where a release outside the window does not end the drag.

## Re-decided

SYS-032 was first decided as "refuse Production-channel builds".
Main's aba299bb8, "Check the stable channel through Sparkle", now uses that channel.
Doctor Biz re-decided it on 2026-12-02: keep the channel, and document that preview and stable share the app ID.

## Order

1. security, then cli-contract: small, independent and highest value.
2. docs-and-spec, i18n, settings and hosts, in parallel.
3. sidebar and tabs-and-menus: both touch saved state files.
4. core-lifecycle, after reading #403.
5. app-lifecycle last: it adds features and needs a native desktop.
