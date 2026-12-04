# Agent-text inventory (2026-12-03, main at 78216c7ff)

## Files, by how they reach an agent

| File or family | Bytes | Reaches the agent | Class |
| --- | ---: | --- | --- |
| `AGENTS.md` (`CLAUDE.md` is a symlink) | 48,799 | Every session, in the system prompt | Mixed; see below |
| `gotchas.md` | 34,279 | Owner's global rules say to read it at session start | 59 dated entries; mostly release, signing, CI cache and fixture operations |
| `.claude/skills/release/SKILL.md` | 4,677 | Description always; body when invoked | Owns release operations |
| `docs/spaceport/AGENTS.md` | 5,323 | When opened (root file pointed to it) | Fork-migration working loop (T00 onward) |
| `docs/notes-*.md` (71 files) | 980,727 | When opened | Historical design and extraction notes |
| `docs/investigations`, `docs/audits`, `docs/sift-audit*` | 275,876 | When opened | Point-in-time reports |
| Crate READMEs (6 compiled into rustdoc) | 308,770 | When opened | Architecture docs; out of scope (build inputs) |
| `skills/spaceport/SKILL.md` | 3,478 | Installed into users' agents by the app | Product; out of scope |

All Markdown tracked in the repo: 433 files, about 3.6 MB.

## `AGENTS.md` claims, by section

Delete = restates code, types, config or another doc. Enforce = a check
now holds it. Keep = judgment no check catches.

| Section | Bytes | Delete | Enforce | Keep |
| --- | ---: | --- | --- | --- |
| Fork specification | 1,435 | D60–D65 release decisions (release skill and evidence own them) | — | Pointer to `docs/spaceport/`; mobile build stays out of desktop release |
| Priorities | 638 | — | — | Root-cause changes, preserve others' edits, never patch Herdr |
| Architecture table | 22,065 | Every row restated the crate's `//!` docs | Crate `description` required; `just crates` prints the map | Daemon owns processes; GUI exit leaves them running |
| Architecture bullets | ~2,000 | File-size and function ceilings detail (clippy.toml, script say it) | GPUI only in UI crates (`check-conventions`) | Dependency direction, shared types once, narrow APIs |
| Parallel PRs | 3,081 | Lockfile merge mechanics (moved to CONTRIBUTING) | keep-sorted (already `check-sorted`) | No hard-coded totals; feature `Error` enums; sorted shared structs |
| Command line | 1,548 | File-by-file checklist (moved to `docs/cli.md`) | — | Add a command with the feature; never skip a confirmation |
| Rust conventions | 3,871 | Generic Rust idioms a frontier model already applies (traits, slices, `impl Trait`, closures) | `unwrap`/`expect` (clippy), `unsafe` (lint), workspace deps, string errors, error exports | Typed error variants and sources; the `gpui::*` `#[test]` trap |
| GPUI rules | 2,761 | — | `Command::new` (clippy) | UI thread never blocks; motion clock; activity dots |
| Protocol and safety | 1,946 | — | — | Bincode order, bounds, boot fencing, untrusted content, D58 runtime rule |
| Dependencies | 747 | Toolchain pin (the pin file is the rule) | Workspace versions, Tokio ban (cargo-deny) | — |
| Changelog | 1,718 | cliff.toml mapping | Commit hook and CI range check | `feat`/`fix` for user-visible changes |
| Verification | 5,926 | CI job descriptions (the workflows say it) | Inline test bodies, test sleeps (ratchets) | Signal-based tests; `cfg` proof; quick local checks |
| Opt-in tests | ~1,500 | Recipe list (`just` lists it) | — | Never touch a user's daemon; kill only owned children |
| Git and handoff | 2,886 | PR content rules (`.github/pull_request_template.md`) | AI attribution in commits | Commit only when asked; worktree location |

Result: `AGENTS.md` went from 48,799 to about 6,000 bytes before the eval.

## Prose rules the code already broke

These rules were stated as absolute, yet the code did not follow them. Prose
alone did not hold them, so each is now a check with a shrink-only baseline.

| Rule | Findings at audit time |
| --- | --- |
| "Every crate must expose its own root `Error` and `Result`" | False for 16 pure crates with no failure modes. The check now requires it only of crates that have an `error.rs`; all 24 comply. |
| "Keep test bodies out of production files" | 33 production files hold `mod tests { … }` |
| "Never wait on the wall clock in a test" | 45 test files call `thread::sleep` |
| "Never use `String` as an error type" | 2 sites; both carry an agent's own error text (allowed payloads) |
| "Never add AI attribution" (added 2026-09-26) | 256 commits carried `Co-Authored-By: Claude` through 2026-11-02 |
