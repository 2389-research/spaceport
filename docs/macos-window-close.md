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
without Touch Bar hardware. It observes the window's **content view**, where
`SubclassingAdapter::for_window` installs the accessibility subclass and where
AppKit installs its own key-value subclass; GPUI's `GPUIView` is a subview and
carries neither, so observing it would check nothing. On a Mac with an active
desktop:

```sh
cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_window_close -- --ignored --nocapture
```

It closes Settings with the red button, reopens Settings and closes it with
Cmd-W while a theme change is pending, then closes another main window and the
last one. AppKit must be able to remove each observer after close, the theme
must be saved, and the process must exit successfully.

The fixture's first desktop run (2026-12-05, MacBookPro18,4, macOS 26.7.1)
found two defects in the fixture itself, both now fixed. It had passed the key
path to `addObserver:forKeyPath:` as a bare `id` from a helper that dropped the
`NSString` on return, so Foundation hashed a freed string and the GUI child
segfaulted before it could report (#422); the key path is now owned for the
whole call. And it observed GPUI's own view rather than the content view, where
the adapter and AppKit both sit, so its class assertion could never fail. With
both fixed it passes, and it fails — "closing the window discarded AppKit's
key-value subclass" — when the `accesskit_macos` backport is removed from
`[patch.crates-io]`, so it does exercise the adapter's drop. Closing the last
window reaches the final assertion rather than exiting inside `cx.quit()`: the
harness requires the verdict printed after it.

Headless close and save coverage
(`cargo test --locked -p spaceport-gpui settings_window::tests::window_lifecycle`,
`settings_window::tests::quit_saves`, `window::tests::close_window`) uses GPUI's
test platform, not AppKit, so it cannot establish this fix; the fixture is the
only check that can.

## Remaining manual QA

Use a separate macOS test instance with private HOME/XDG paths and an explicit
isolated daemon socket. Record the tested commit and resolved dependency
versions, the hardware, the macOS version, and whether Touch Bar services are
active.

- [ ] Launch a build with the patch and confirm no "already observed with
  key-value observing" panic: the patched adapter refuses a view that something
  observed before it was installed.
- [x] Run the native fixture above by hand and confirm it passes.
  (2026-12-05, MacBookPro18,4, macOS 26.7.1: passes; fails without the backport.
  Tested at 9e3bf55def (objc2 0.5.2, objc2-foundation 0.2.2) with the
  workspace's pinned versions; no Touch Bar services were active.)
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
