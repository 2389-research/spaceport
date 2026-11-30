# Post-mortem inputs: the 2026-11-28 "PR fuckup" (stale-tree squash merge)

Forensics by the Spaceport orchestration session, 2026-11-28. No fixes applied —
harper is driving remediation (the `integrate/fix-pr307` branch and #307's re-point
are already part of it). This file is the verified causal chain and damage inventory.

## Root cause (verified end to end)

1. **Stale worker trees.** The wave-3 extraction workers built on
   `6a678a90f5` (main as of Nov 26 ~20:46Z) — *before* #298
   (`refactor!: Remove the plan usage and Automations views`, D73) merged at
   04:04Z Nov 27. Their commit trees still contained what #298 had deliberately
   deleted: 31 `*_absence.py` tombstone tests, `removed_updater.rs` in four
   crates, `crates/spaceport-gpui/src/automations.rs`, and others. A5's tree was
   additionally stacked on A4's pre-rebase commit (`73b66315c2`).
2. **The re-parent restack hid the staleness.** At 19:18:30Z a "commit-tree
   restack" loop re-parented A5's and A6's tip commits onto `925370ab1b` with
   `git commit-tree <old tree> -p <new base>`. That fixes the *parent SHA*
   without re-merging *content*, so the branch claimed a current base while its
   tree was a pre-#298 snapshot.
3. **GitHub could not see the trap.** Squash diffs are a three-way merge against
   the merge-base. Because the branch's merge-base was the old main, every file
   #298 deleted appeared as a clean *addition* (absent in merge-base, present in
   head), and nothing conflicted. CI was green because a stale tree is a
   self-consistent snapshot of a working repo.
4. **The merge.** `#308` (A5, "Move the Keybinds page") squash-merged at
   20:31:56Z carrying **511 files, +12,680/−2,795** — the keybinds move plus the
   entire pre-#298 rollback. Five seconds later `#309` (A6) merged clean-looking
   (10 files) because the poison was already in its three-way base.

## Damage inventory (diff `f4f0e2f9da..2b1342cccb`, i.e. #308's squash)

Resurrected: 31 `scripts/release/tests/*_absence.py`, `removed_updater.rs` in
`gpui` (3 copies), `control-protocol`, `settings`; `gpui/src/automations.rs`;
`config/tests/removed_chat_lifecycle.rs`; `spaceport-remote/src/error.rs` content
and others. Deleted on main: `gpui/src/hint.rs`,
`gpui/tests/build_identity/release.rs` (the D60 identity test #298 had re-homed),
`chat/tests/viewer.rs` (101 lines), `control/server/tabs/tests/windows.rs`,
`core_terminals/view/tests.rs`, `browser/store/tests/recovery.rs`,
`sidebar` `row.rs`/`parts.rs` fragments, `scripts/test_board_guard.py`,
`screenshot` PNGs — ~27 files fully deleted beyond the PR's scope.

Separately (not the restack's fault): harper's `#334` branch deleted
`spaceport-endpoint/src/history.rs` + tests (312 lines) inside an iOS feature
commit whose base predated that file's current shape.

## Why it went unnoticed

- Merge order put the poisoned squash *first* (#308) and the other stale branch
  (#309) second, so the second looked clean by absorption.
- Only conflicted PRs got real rebases that morning; "mergeable" was read as
  "clean", which a re-parented stale tree trivially satisfies.
- CI stayed green on main throughout; nothing on main asserts the *absence* of
  the deleted content anymore.

## Guardrail candidates (for whoever writes the fix)

1. Never `commit-tree` a re-parent: a changed base must be a real `git rebase`
   (content merge) or a fresh cherry-pick with `--no-commit` verification.
2. Gate every merge on "PR diff file-count matches the PR's stated scope"
   (a check between `gh pr view --files` and the changed surface, or a
   `.github` workflow that fails a PR whose diff exceeds a declared bound).
3. Add a guard test on main asserting the absence of a small D73 marker
   (`scripts/release/tests/test_updater_absence.py` must not exist, etc.) so a
   resurrection fails CI immediately.
