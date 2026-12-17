# A46 accretive bug fix — one fixture, two runs (partial, Herdr 1 leg)

Record for [#1167](https://github.com/2389-research/spaceport/issues/1167), a child
of [#324](https://github.com/2389-research/spaceport/issues/324). A46 asks that a
targeting or lifecycle defect be shown failing under a small regression fixture,
then fixed, with the review handoff recorded — and that the record say plainly
that no second runtime system came with it.

This is a partial attestation. It reproduces a defect the repository already
fixed and keeps both runs, so it does not run a *new* defect through its own
review cycle. See [What this record does not prove](#what-this-record-does-not-prove).

## The defect and its exact source

| Field | Value |
| --- | --- |
| Fix commit | `c88c1ca4b5a9a5659baf8bd154a0f3ddb87f3243` — **fix(core): end a machine-scoped Core group's terminal** |
| Review handoff | [PR #1150](https://github.com/2389-research/spaceport/pull/1150), branch `fix/987-machine-scoped-ending`, merged 2026-12-17T14:57:32Z |
| Parent issue | #987 (Core groups and new Core terminals cannot target another Core machine) |
| Predecessor | #1107 taught the Core side to resolve a machine-qualified address but left the ending guard in place |

The defect is A46's third named example, literally: **a terminal outliving its
group**. `owner()` in
`crates/spaceport-browser/src/store/ending.rs` matched a Core scope only when
`machine_id.is_none()`. A group whose scope names a machine therefore failed the
match and fell through to `None`: closing one of its tabs or panes queued no end
and armed no retry, and the terminal kept running after its group was gone.

## Diff shape

The fix stayed inside the ending path of two existing crates. No new crate, no
new module, no new thread, process or daemon:

| File | +/− | What it carries |
| --- | --- | --- |
| `crates/spaceport-browser/src/store/ending.rs` | +97 −22 | `address_parts`, `group_machine`, `reported_address`, `driven_at`; `owner`, `withdraw`, `shared`, `queued_end_core` spell the address once; new `Store::terminal_end` read |
| `crates/spaceport-browser/src/store/tests/ending.rs` | +121 −7 | Four new ending fixtures plus a refused-move case; the old mixed unproven/machine-scoped test splits into the unproven half alone |
| `crates/spaceport-browser/src/store.rs` | +9 −0 | `move_terminal` refuses a source in a machine-scoped group |
| `crates/spaceport-gpui/src/core_terminals/tabs/ending.rs` | +6 −5 | The pane close sends the address `Store::terminal_end` names |
| `crates/spaceport-gpui/src/core_terminals/tests/ending.rs` | +45 −2 | Store-to-Core address agreement |
| `crates/spaceport-gpui/src/core_terminals/tests/pane_end.rs` | +34 −1 | Pane close reaches the machine-qualified address |
| **Total** | **+312 −37** | `git show --numstat c88c1ca4b5` |

The store stays the single owner of endings: it still decides what may end, still
revalidates the exact address on the worker's own Core before anything is sent,
and still ends nothing it cannot spell.

## Method

The branch for this record is `docs/1167-a46-accretive-bug-fix`, cut from
`origin/main` at `16ba241c18a38a0a3dd0930c9bea11454f899bae`. It holds no source
change: both runs below used the same scratch fixture, added to the working tree
and then discarded.

The fixture the fix merged cannot serve as the failing run. It asserts through
`Store::terminal_end`, which the fix introduced, so it does not compile against
the pre-fix store. The scratch fixture below asserts the same behaviour through
`has_ending` and `claim_ending`, which exist unchanged on both sides, so the one
fixture compiles before and after the fix:

```rust
// A46: a machine-scoped group's close must queue the end of the terminal it
// holds, under the address the Core that lists it reports.
#[::std::prelude::v1::test]
fn a46_a_machine_scoped_group_queues_the_end_it_holds() {
    let mut store = Store::default();
    let now = Instant::now();
    let machine =
        CoreGroupKey::new("hub-a", Some("box"), "spaceport", Uuid::from_u128(71)).unwrap();
    let tab = store.open_core(&machine, terminal("t7")).unwrap();
    store.close(tab).unwrap();
    let (ended, _) = store.claim_ending("hub-a", now).unwrap();
    assert_eq!(ended, TerminalId::new("box/t7").unwrap());
}
```

- **Red run.** The fix's three `crates/spaceport-browser/` files were checked out
  at `c88c1ca4b5^` — the defect back in place, the fixture present — and
  `cargo test --locked -p spaceport-browser -- --test-threads=1` ran.
- **Green run.** The same three files were restored to the branch tip, the same
  fixture was appended again, and the same command ran.

## Runs

| Run | Source state | Fixture | Result | Exit | Log |
| --- | --- | --- | --- | --- | --- |
| Red | `c88c1ca4b5^` | `a46_a_machine_scoped_group_queues_the_end_it_holds` | **148 passed, 1 failed** | 101 | [`logs/A46-red-ending.log`](logs/A46-red-ending.log) |
| Green | `16ba241c18` (fix an ancestor) | the same fixture | **154 passed, 0 failed** | 0 | [`logs/A46-green-ending.log`](logs/A46-green-ending.log) |

The red run fails in the one place the defect predicts — `claim_ending` finds
nothing queued and returns `None`:

```text
---- store::tests::ending::a46_a_machine_scoped_group_queues_the_end_it_holds stdout ----
thread '...' panicked at crates/spaceport-browser/src/store/tests/ending.rs:665:55:
called `Option::unwrap()` on a `None` value
test result: FAILED. 148 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

The fixture is the only failure in either run: the 148 other tests of the pre-fix
state and the 153 other tests of the tip state all passed. The green log also
carries the four fixtures the fix merged, all `ok`:

```text
test store::tests::ending::a_machine_scoped_group_ends_its_own_terminal_under_the_machines_name ... ok
test store::tests::ending::a_machine_scoped_group_ends_nothing_it_cannot_spell ... ok
test store::tests::ending::a_machine_scoped_group_ends_one_member_however_the_tab_spells_it ... ok
test store::tests::ending::a_move_out_of_a_machine_scoped_group_is_refused ... ok
```

Machine: `Mac16,6`, arm64, macOS 15.7.1 (build 24G231), `rustc 1.100.0`
(`0ef1bc386 2026-11-09`). `CARGO_TARGET_DIR=/Users/clint/code/spaceport/target`;
the logs print it as `$CARGO_TARGET_DIR`. No daemon, host agent or network was
contacted: this is a store-crate unit suite with an injected clock.

## What the review handoff carried

PR #1150 carried the change, its own validation and both automated reviewers:

- **Reviewers.** `chatgpt-codex-connector` commented; `harperreed` was requested.
- **One finding, P2**, at `crates/spaceport-browser/src/store/ending.rs:60`:
  "Resolve the permanent machine ID before forming an end address" — a group's
  `machine_id` is a permanent ID, and the store folds it verbatim as an address
  prefix.
- **Disposition recorded in the PR body, not fixed.** The handoff named it
  "Latent: the scope's `machine_id` is documented as permanent id while the store
  folds it verbatim as name prefix; no product path creates a machine-scoped
  group key today." The fix was not widened to resolve names.
- **Checks.** The rollup reported 20 results: 14 green, 5 skipped (both `Release`
  legs, the Windows package and installer, and `Proof`) and one green result with
  no name. The named green ones cover `Format, lint, and test` on `macos-15`,
  `ubuntu-24.04` and `ubuntu-24.04-arm` (default and all features), `Windows
  check` on `windows-2025` and `windows-11-arm`, both `Windows native GUI` jobs,
  `Workflow Security` and `Commit messages`. The PR body also lists `cargo test
  --locked -p spaceport-browser` (153 passed at that revision), the
  `core_terminals::` filter (330 passed, 9 ignored), clippy with `-D warnings`,
  the file-size, sort, convention and i18n checks, and the commit message check.

The fixture is a crate-local unit test. It needs no owner to run it by hand, and
the owner contract it leans on is the existing one: the store decides, the worker
revalidates on its own Core, and an unspellable address ends nothing.

## No redundant architecture dump, no second runtime system

Stated explicitly, because A46's expected result is exactly this:

- **No new runtime system.** The fix adds no crate, thread, process, socket, file
  or persisted field. Its six files are three source files in two existing
  crates and three test files. `git show --numstat` above is the whole change.
- **No second status registry.** Endings are still owned by `store::ending`. The
  fix adds one read, `Store::terminal_end`, which reports what that same store
  already decided; it does not keep state.
- **No architecture dump.** The change adds a doc comment on the helpers it
  introduces and one `move_terminal` refusal. Nothing in it restates the crate
  graph or duplicates a contract.

This record's own branch adds documentation only: this file and two logs.

## What this record does not prove

- **No new defect was authored for it.** The defect, the fixture and the review
  are the repository's own history, reproduced here. A46's first two boxed items
  are met in substance — one fixture fails without the fix and passes with it,
  and both runs are kept — but the cycle that produced them is PR #1150's, not
  this branch's.
- **Not a review of this record.** Nobody has reviewed this file as A46 evidence.
- **Nothing runtime-facing.** No Herdr 1 daemon, Core, window or real terminal was
  in the loop: the pre-fix terminal "kept running" is a store-level fact (`no
  queued end, no retry`), not an observed process surviving its group. A22, A23
  and A40's live halves stay where they were.
- **The P2 finding is still open.** The permanent-ID-versus-name prefix gap is
  documented and unfixed, and no product path reaches it yet.
- **No `core` leg.** The record is runtime-neutral, and it is cited on the
  `herdr1` leg only because #1167 names `A46-herdr1.md`; one record is not copied
  across legs.

## Verdict

The herdr1 leg stays `not_run`. A46's fixture-and-owner-contract half is shown:
one small fixture, a red run and a green run on either side of a real lifecycle
fix, a recorded review handoff, and no second runtime system. The remaining half
is a defect authored and reviewed on its own branch, which this record reproduces
rather than performs.
