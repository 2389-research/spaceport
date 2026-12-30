# Lab-rex restore scenario — 2026-12-30

**The `--restore=true` half of the fixture restart scenario now has a built live
test, and it passed on the disposable Ubuntu 24.04 guest `lab-rex` against rex
1.0.1.** It closes the gap [the lab-rex gate](lab-rex-gate-20261230.md) named:
`fixture-restart-reconcile` covered the no-restore half; this covers the saved
and restored half.

## What the server does

Measured by hand on the guest before writing the test: a server started with
`--restore=true` logs `restored saved sessions … clean_shutdown=true` on the next
start and `starting restored blocks` / `started restored blocks` for the saved
session's block. A server started with `--restore=false` logs `not restoring or
saving sessions` and saves nothing — so the first run must also use
`--restore=true` for a snapshot to exist. The session ID and block ID are kept
across the restart; the instance ID changes.

## The test

`crates/spaceport-rex-client/tests/rex_fixture.rs`:

```sh
SPACEPORT_REX_TEST_BINARY=/bin/rex SPACEPORT_REX_TEST_TMPDIR=/tmp \
  cargo test --locked -p spaceport-rex-client --all-features --test rex_fixture -- \
  --exact --ignored restoring_the_fixture_reuses_the_saved_session_and_block_ids --nocapture
```

`RexFixture::start_restoring()` (`crates/test-support/rex.rs`) starts the
fixture's server with `--restore=true`; `start()` remains `--restore=false` for
the reconcile scenario. The test starts a restoring fixture, creates one session,
stops the server cleanly, starts a restoring server on the same private root and
asserts the new instance identity, the same session and block IDs, and that one
more creation adds exactly one session that two connections agree on.

## The run

| Field | Value |
| --- | --- |
| Scenario | `fixture-restart-restore` (RX17, RX19, control) |
| Date | 2026-12-30 |
| Build | branch `test/rex-fixture-restore` on `main` 5237201696, debug, `-p spaceport-rex-client --all-features --test rex_fixture` |
| Platform | Ubuntu 24.04.5 LTS, `Linux x86_64`, kernel `6.8.0-155-generic`, 4 vCPU / 16 GiB |
| Transport | `unix` — the fixture's own 0600 socket under a 0700 root |
| Server | rex 1.0.1, `/bin/rex`, commit `fd6318a2a8b1aeb29f554dc25d55aaaa8febbdb0`, SHA-256 `302dffb09e4e0eb955bbc43119cf75357cc2955008f6137c1d690d15ebd8a32f`, api revision 31 |
| Fixture | a private `/tmp/rx…` root (`mktemp` pattern, removed on drop), two server starts (`--restore=true`, clean stop, `--restore=true`), cleared HOME/XDG/TMPDIR; workload: create one session, stop, restore, create one more |
| Observation | `sessions_after_restore=1`, `blocks_after_restore=1`; the restored session and block kept their IDs; the restart changed the instance identity; two connections agreed on the roster |
| Result | pass (`test restoring_the_fixture_reuses_the_saved_session_and_block_ids … ok`, 0.16 s) |
| Redaction | nothing recorded from the fixture except the platform/transport/server line and the two counters; the private root is quoted as a pattern |

The full ignored `rex_fixture` target on the same guest passed 5 tests in 0.54 s
(`--ignored --test-threads=1`): the four from [the lab-rex gate](lab-rex-gate-20261230.md)
plus the new restore test.

## What still stays `not_run`

The overnight-sleep, network-switch and identity-mismatch-across-hosts legs, the
native-window measurements and the two-machine/direct-HTTPS legs each need a
fixture or machine they have not had yet.
