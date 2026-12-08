# macOS native window-close post-fix rerun — 2026-12-08

The post-fix rerun for [#422](https://github.com/2389-research/spaceport/issues/422),
which the [macOS acceptance record](t13-macos-acceptance.md) reported as
`native_window_close` SIGSEGVing deterministically in 3/3 runs with an empty `gui.log`.

## Fix

Commit `37c7b142a56ff92b3950c46ec513382ccabe93fc` — **fix(test): Stop the macOS
window-close fixture segfaulting on a freed key path (#424)**.

In one line: the fixture now keeps its Objective-C key-path string alive across observer
installation and removal, and observes the window content view that carries the AppKit and
accessibility subclasses instead of GPUI's subview.

## Machine and revision

- MacBook Pro `MacBookPro18,4`, Apple M1 Max, `arm64`.
- macOS 26.7.1 (build 25G313), active desktop session.
- Revision `e3ea9afdc44c2483bc64b935c185200b633a12b0` on `main`; the fix commit is an
  ancestor of this revision. Immediately before run 1, the working tree had no source
  changes; only this evidence path was untracked.

## What ran

The exact command was run three times, each as a separate process:

```sh
cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored --nocapture --test-threads=1 native_window_close
```

The exact filter selected one test, `native_window_close`, with 17 filtered out. This is the
test named by the t13 record's failing case, so no substitute fixture was chosen.

## Results

| Run | Result | Fixture time | Exit |
| --- | --- | --- | --- |
| 1 | 1 passed; 0 failed; 17 filtered out | 8.35 s | 0 |
| 2 | 1 passed; 0 failed; 17 filtered out | 8.47 s | 0 |
| 3 | 1 passed; 0 failed; 17 filtered out | 8.36 s | 0 |

All three GUI children reached the same verdict that the pre-fix crash never printed:

```text
WINDOW CLOSE native PASS: Settings closed twice with AppKit's nextResponder observer intact, Cmd-W saved the theme, and two main windows closed without an exception
```

The first run also rebuilt `spaceport-gpui` in 16.78 seconds. The next two reused the build.
No run failed for an environment or harness reason.

## What this does not prove

- It does **not** close A22's scenario. This GUI-only fixture uses no daemon and does not
  prove that closing the last Spaceport window leaves the runtime and its terminals alive.
- It does **not** touch [#423](https://github.com/2389-research/spaceport/issues/423) or rerun
  `native_gui_live`'s SSH-shaped remote-clipboard leg.
- It is a post-fix receipt, not a pre-fix reproduction or bisection.

## Verdict

The fixture that failed deterministically 3/3 before the fix passed 3/3 at the revision
above. This records the post-fix result for [#422](https://github.com/2389-research/spaceport/issues/422)
without changing A22's separate scenario status or #423's remote-clipboard status.
