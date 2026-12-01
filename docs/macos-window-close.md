# macOS window-close crash (#290)

On affected Macs, closing Settings or the main window can end Spaceport with an
Objective-C exception in AppKit's `_NSTouchBarFinderObservation invalidate`.
AppKit observes the view's `nextResponder` by installing a Key-Value Observing
(KVO) subclass over AccessKit's accessibility subclass. The old adapter restored
the original view class while the observer was still registered. When AppKit
tried to remove the observer, it raised `NSRangeException`.
[sheprd #290](https://github.com/sheprd-labs/sheprd/issues/290) and
[AccessKit #823](https://github.com/AccessKit/accesskit/issues/823) record the
symptoms and the class transitions.

Both close paths reach the same dependency: GPUI installs
`SubclassingAdapter::for_window` on the native content view, and `MacWindow`'s
drop releases that adapter before the native window closes. In this app,
`crates/spaceport-gpui/src/settings_window.rs` closes through
`on_window_should_close`, and the main window closes through
`window.remove_window()` in `window/commands.rs`.

## The fix

[AccessKit #835](https://github.com/AccessKit/accesskit/pull/835) drops the
adapter's state while preserving any outer KVO subclass. Until AppKit removes
its observer, accessibility queries fall through to the original view methods.
An ordinary unobserved view still returns to its original class on close.

GPUI 0.3.10 requires `accesskit_macos` 0.26 and AccessKit's 0.24 tree types. The
published fix in `accesskit_macos` 0.27.2 uses AccessKit 0.25 tree types, and
gpui-pre 0.3.13 still asks for the 0.26 series. The workspace therefore patches
GPUI's dependency in `Cargo.toml` with a backport kept on the
[`sheprd/macos-0.26.3-kvo-close`](https://github.com/sheprd-labs/accesskit/tree/sheprd/macos-0.26.3-kvo-close)
branch of sheprd's AccessKit fork: the 0.26.3 release plus #835, with
`accesskit` and `accesskit_consumer` taken from crates.io so GPUI and the
adapter share one copy of the tree types. Ported from
[sheprd #1447](https://github.com/sheprd-labs/sheprd/pull/1447).

Two other places follow that pin: `deny.toml` allows the one git source, and
`flake.nix` carries its output hash. Remove all three together once a gpui-pre
release depends on an adapter that carries #835.

## Native regression

The fixture installs a `nextResponder` observer itself, so it runs on Macs
without Touch Bar hardware. It is compiled here but has not been run; two
assumptions in it are unproven until its first desktop run: closing the
last window makes GPUI call `cx.quit()`, and AppKit may `exit(0)` inside
it — if that wins the race, the final assertions are skipped while the
run still reads as PASS, so watch for an early exit — and `performClose:`
reenters GPUI asynchronously, so the fixture's poll must outlast its
completion. On a Mac with an active desktop:

```sh
cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_window_close -- --ignored --nocapture
```

It closes Settings with the red button, reopens Settings and closes it with
Cmd-W while a theme change is pending, then closes another main window and the
last one. AppKit must be able to remove each observer after close, the theme
must be saved, and the process must exit successfully.

The fixture is ignored, needs an active desktop, and has been compiled here but
not run. Headless close and save coverage
(`cargo test --locked -p spaceport-gpui settings_window::tests::window_lifecycle`,
`settings_window::tests::quit_saves`, `window::tests::close_window`) uses GPUI's
test platform, not AppKit, so it cannot establish this fix.

## Remaining manual QA

Use a separate macOS test instance with private HOME/XDG paths and an explicit
isolated daemon socket. Record the tested commit and resolved dependency
versions, the hardware, the macOS version, and whether Touch Bar services are
active.

- [ ] Launch a build with the patch and confirm no "already observed with
  key-value observing" panic: the patched adapter refuses a view that something
  observed before it was installed.
- [ ] Run the native fixture above by hand and confirm it passes.
- [ ] Open Settings, close with the red button, reopen and repeat; cover closing
  without edits and closing while preferences are saving.
- [ ] Open two main windows; close either with its red button and with
  **Window > Close Window**. The other window remains usable.
- [ ] Close the final window, and separately use Cmd-Q with Settings open; both
  exit normally, preserve pending preferences, and leave the daemon and its
  terminals running.
- [ ] Repeat with VoiceOver active at launch and enabled after launch.
- [ ] Check both Intel and Apple Silicon affected machines.

Inspect macOS's `~/Library/Logs/DiagnosticReports` after a failed run. This is a
foreign Objective-C exception, so the absence of a Rust panic report does not
establish a clean exit.
