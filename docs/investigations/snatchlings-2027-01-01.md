# Snatchlings pass over sheprd — 2027-01-01

Range: `968bb9b55089ab278eb4763fba3c23c4b856deaa` to `c7fa2b414666a13873ce3c28bfe021028ff27786` on
`upstream/main` (2,257 commits, 15 days). The census report is
[`upstream-census-2027-01-01.md`](upstream-census-2027-01-01.md).

## The filter

The census's own scope test (a path exists in this tree, or its crate root
does) is too loose for a fork that has dropped whole product families: it
reported 639 in-scope bug fixes, but 545 of those have a `fix`/`perf` subject
and only **24** touch nothing but paths that still exist here (after renaming
`sheprd-` to `spaceport-`). None of the 545 applies cleanly with `git apply`,
because the fork has renamed and reformatted the same lines.

The 24 were read against the local files: a patch is **WANT** when the pre-fix
code is still in our tree, **SKIP** when the code it changes has diverged or
the fork has no such feature.

## Wanted — filed

| upstream | local path | issue |
| --- | --- | --- |
| `2f4ef377a7` fix(ssh): keep sharing connections after a crash leaves files behind | `crates/spaceport-client/src/control_dir.rs` (verbatim pre-fix) | #2045 |
| `a554142cb2` fix(chat): show Claude history with more than 512 project folders | `crates/spaceport-acp/src/observe/identity.rs` (`MAX_PROJECTS = 512`) | #2046 |
| `f1834e3f4c` fix: keep the Close Workspace shortcut working after the last tab closes | `crates/spaceport-gpui/src/browser/groups_view.rs` | #2047 |
| `f3d674c411` fix(chat): show an agent's pictures when it replies after a background task | `crates/spaceport-acp/src/session/pictures.rs` + `session.rs` | #2048 |

## Read and skipped

- `951105495a` fix(chat): answer Codex's questions from the Overview — our
  `spaceport-acp/src/codex/approval.rs` has no `item/tool/requestUserInput`
  branch at all, so this is a feature port, not a snatch.
- `9ea444ce09` + `4aaa364467` fix(chat): read restored entry IDs inside tagged
  messages / accept only their decimal digits — `spaceport-chat-protocol`
  has no `restored_entries` map in `model.rs`; not present here.
- `8ce796cc23` fix: keep ACP chat link replies within the control response size
  limit — a `result_large_err` shaping fix; check whether our `Response` is
  still over the limit before porting.
- `92b060ddef` fix(chat): allow smooth scrolling while agent is working —
  `chat/glide.rs` has diverged; re-check by hand.
- `9437aa8b4d`, `0fe2e2f9fc`, `3c6e6b03f4`, `c274b7a168`, `b369fdf482`,
  `1e0f11deaa`, `9aec65d66e`, `4336bbe9be`, `c5ee882855`, `d5468caf86`,
  `92862d05e1` — the code they change has diverged or is absent; only the
  census scope matched.
- `b837a50c94` (release notices), `9838fcb68b` (Linux package size),
  `3d830e5298` (nix hash), `326db1b737` (D-Bus, Cargo.lock) — packaging and
  lockfile work; take only if the same dependency or script is used here.

## Features (147 in-scope `feat` commits)

Same filter, different shape: a feature adds files, so "every path exists" is
the wrong test. Of the 147, **none** has every modified path in our tree and 25
mainly touch files we still have. Those 25 were read the same way:

- `937523b3c7` feat: make crash reports from releases readable — **WANT**: our
  `crates/spaceport-diagnostics/src/crash.rs` records no frame address or load
  address and `scripts/release/symbolicate.py` does not exist. Needs the release
  workflow's symbol split, so it is a release-pipeline change, filed (issue #2050).
- `80ba9e4966` feat(chat): show send time on the right of your messages — no
  clock formatting in `chat/view/`, so the fork has no equivalent; a small
  standalone feature, verify-first.
- `6687edfa42` feat(chat): show an agent's pictures where it placed them, as it
  writes — rides on the same `session/pictures.rs` work as #2048.
- Not applicable here: `246a7fd173` (account avatar opens Settings > Providers —
  the fork has no providers page), `a340947143` (optional PR/issue counts — the
  sidebar has no counts), `e7eab7afc4` (scrollbar width on hover — no
  `scrollbar.rs`), `3030ba0c6f` (Russian locale), and the mobile, relay, vm,
  machine-broker, mcp, remote-control and GitHub-allowance features, whose
  crates or surfaces the fork does not have.

## Notes

- The fork's divergence is the reason the census alone cannot answer "is this
  fixed here": the crate-level scope test counts files a crate no longer has.
- No app was run and no native check was made in this pass: every verdict is a
  source comparison on `18d80b5339`.
