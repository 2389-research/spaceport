# Rex P0 restore against a disposable server — g1614 (#1060 slice 6)

**The saved-layout restore was measured against one disposable `rex` server:
a clean quit's record reopens the verified pane after a restoring restart, a
server that came back without its state opens nothing, and an older-schema
record is refused before any resume.** Two ignored live tests over
`crates/test-support/rex.rs`; no production code changed.

## What ran

```
SPACEPORT_REX_TEST_BINARY=/bin/rex SPACEPORT_REX_TEST_TMPDIR=/tmp \
  cargo test --locked -p spaceport-gpui --bin spaceport -- \
  rex::restore::tests::live --ignored --nocapture --test-threads=1
```

On the disposable Ubuntu 24.04 guest `lab-rex` (Linux x86_64, rex 1.0.1 at
`/bin/rex`, api revision 31, transport `unix` — the fixture's own 0600 socket
under a 0700 private root). Result: **2 passed** (0.49 s). The same command runs
on a Mac with a disposable rex binary.

## Legs

| Leg | What the test does | Observation | Result |
| --- | --- | --- | --- |
| **Clean quit** | `a_live_recorded_pane_reopens_after_a_restoring_restart_and_a_wiped_server_opens_nothing`: connects to the fixture, creates one session with the real client, observes the live roster and builds the `Saved` layout from the roster's own IDs and labels (`workspace`/`workspace_label`, window `tab`, pane `block` and `pane_label`), saves the `rex.restore.v1` record atomically (`save_in`), reloads it | `load_from` round-trips the record; `Record::resume("lab", &observation)` = `Resume::Open { key, scroll: 0 }` | **pass** |
| **Restoring restart (reboot path)** | cleanly stops the fixture and starts it with `--restore=true` on the same root, then observes the fresh roster | the restored session and block keep their IDs and labels; the same record resumes to `Resume::Open` | **pass** |
| **Crash / wiped server** | stops the fixture and restarts it without state (`--restore=false`), observes the fresh roster | fresh roster holds no rows → `Resume::Missing` (nothing opened); the previous record stayed whole (`load_from` returns the identical record) | **pass** |
| **Older schema** | `an_older_schema_record_is_refused_against_a_live_roster`: writes a `rex.restore.v0` record beside a live roster that has the named pane; also a record with no schema | `load_from` = `Err(Error::Unsupported)`; no record reaches `resume`, so nothing is opened. No schema = `Err(Error::Corrupt)` | **pass** |

The crash-mid-save half (a forced exit during the write leaves the previous
record whole) is the deterministic proof
`rex/restore/tests/forced_exit.rs::an_interrupted_save_leaves_the_previous_record_whole`;
the UI capture path (`capture(cx)`) stays pinned by
`a_clean_quit_records_the_pane_the_user_was_in`.

## Platform, transport, limits

- Platform: Linux x86_64 (lab-rex), guest kernel 6.8; transport `unix`. No
  personal daemon, config or session; all IDs and labels are the fixture's own
  disposable ones.
- No native window: the legs drive the restore record against a live
  `Observation::prepare` roster; the window capture/selection path is the
  deterministic proofs above.
- "Upgrade" beyond the record schema (the two-build capability work, #1061) was
  not run: one rex build (1.0.1) only.
- A machine reboot was not run: the restart leg restarts the server, not the
  guest.
- The guest's umask is 0002, so a plain temporary directory is group-writable
  and the record's privacy check refuses it; the tests set the temporary
  directory to 0700, the mode the app keeps in its own state directory.

## What changed

- `crates/spaceport-gpui/src/rex/restore/tests/live.rs` (new ignored live
  tests) and `mod live;` in `crates/spaceport-gpui/src/rex/restore/tests.rs`.
- `docs/spaceport/plan/acceptance.json`: this note is cited on the RX15 and
  RX17 legs (`rex.macos`, `rex.linux`); status stays `not_run` — the scenarios
  have legs beyond this matrix.
