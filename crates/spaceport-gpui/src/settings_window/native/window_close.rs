// ABOUTME: Closes Settings and main windows with AppKit's nextResponder observed.
// ABOUTME: Proves a closing window still lets AppKit remove that observer.
//! The macOS close crash: dropping the accessibility adapter reset the view's
//! class while AppKit's key-value observer was still registered on
//! `nextResponder`, so removing the observer raised `NSRangeException` and
//! ended the process. AppKit observes that key path on the window's content
//! view, which is also the view `SubclassingAdapter::for_window` subclasses,
//! so this fixture observes that one and needs no Touch Bar.
#![allow(unsafe_code)] // 2026-12-01: AppKit observation needs msg_send!/class!; the rest of the workspace denies unsafe.
#![allow(deprecated)] // 2026-12-09: cocoa 0.27 deprecates `id`/`nil` for objc2; this fixture migrates with the rest of AppKit code.
use super::super::themes::{Choice, Scope};
use super::*;
use crate::open_window;
use crate::sidebar::native_tests::Target;
use anyhow::ensure;
use cocoa::base::{id, nil};
use gpui::*;
use objc::runtime::Object;
use objc::{class, msg_send, sel, sel_impl};
use objc2::rc::Retained;
use objc2_foundation::NSString;
use spaceport_client::ConnectTarget;
use std::ffi::c_void;
use std::time::{Duration, Instant};

/// How long a native window may take to open or to leave the window list.
const SETTLE: Duration = Duration::from_secs(3);

/// The key path AppKit observes, so the observer is removed by the same one it
/// was installed on.
const KEY_PATH: &str = "nextResponder";

/// The runtime class AppKit's key-value observing puts over the adapter's own
/// subclass. A view without it was not exercising the observer this crash
/// needed, so the check would prove nothing.
const OBSERVED: &str = "NSKVONotifying_AccessKitSubclassOf";

/// Closes Settings with the red button, reopens it and closes it through Cmd-W
/// with a pending theme change, then closes another main window and the last
/// one. Every close runs with a `nextResponder` observer installed and must
/// still let AppKit remove it. Needs an active macOS desktop.
pub(crate) async fn verify_native_close(
    source: WindowHandle<SpaceportWindow>,
    verdict: impl FnOnce(),
    cx: &mut AsyncApp,
) -> Result<()> {
    let first = open_settings(source, cx).await?;
    close_observed(first.into(), cx, press_close_button).await?;

    let reopened = open_settings(source, cx).await?;
    let theme = "Nord"; // i18n: data
    reopened.update(cx, |view, _, cx| {
        view.accept_theme_choice(
            Choice {
                scope: Scope::App,
                name: theme.into(),
            },
            cx,
        );
    })?;
    close_observed(reopened.into(), cx, |_, cx| {
        AnyWindowHandle::from(reopened).update(cx, |_, window, cx| -> Result<()> {
            window.draw(cx).clear(cx);
            ensure!(
                window.dispatch_keystroke(Keystroke::parse("cmd-w")?, cx),
                "Settings did not handle Cmd-W"
            );
            Ok(())
        })?
    })
    .await?;
    let path = cx
        .background_executor()
        .spawn(async move { Config::local_path() })
        .await?;
    let saved = cx
        .background_executor()
        .spawn(async move {
            let text = std::fs::read_to_string(&path)?;
            let table: toml::Table = toml::from_str(&text)?;
            anyhow::Ok(table)
        })
        .await?;
    ensure!(
        saved.get("theme").and_then(toml::Value::as_str) == Some(theme),
        "closing Settings did not save the theme"
    );

    let other = cx
        .update(|cx| open_window(ConnectTarget::Local, cx, true))
        .await?;
    close_observed(other.into(), cx, press_close_button).await?;
    // The last window closes through the same path the crash ended in, after
    // every check above, so a crash here still fails the fixture. Closing the
    // last window makes GPUI call `cx.quit()`, which AppKit could `exit(0)`
    // inside before this check runs; the harness requires the verdict after it,
    // so a run that exits early fails instead of reading as a pass
    // (docs/macos-window-close.md). `performClose:` reenters GPUI
    // asynchronously, so the poll in `close_observed` waits for that too.
    // Closing the last window makes GPUI quit, and AppKit can exit the
    // process inside that before this future resumes, so the verdict is given
    // first: a crash during the close still fails the run by its exit status.
    verdict();
    close_observed(source.into(), cx, press_close_button).await
}

/// Opens Settings from `source` and waits for it to load, since the app defers
/// the window past the call that asked for it.
async fn open_settings(
    source: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<WindowHandle<SettingsWindow>> {
    source.update(cx, |_, _, cx| open(cx.entity().downgrade(), cx))?;
    let deadline = Instant::now() + SETTLE;
    loop {
        let opened = cx.update(|cx| {
            cx.windows()
                .into_iter()
                .find_map(|window| window.downcast::<SettingsWindow>())
        });
        if let Some(opened) = opened
            && opened.update(cx, |view, _, _| !view.busy())?
        {
            return Ok(opened);
        }
        ensure!(
            Instant::now() < deadline,
            "Settings did not open and finish loading"
        );
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
}

/// Presses AppKit's close button. `performClose:` reenters GPUI
/// asynchronously — the caller's deadline poll must outlast its completion,
/// which is not guaranteed synchronously.
fn press_close_button(target: &Target, _: &mut AsyncApp) -> Result<()> {
    unsafe {
        let _: () = msg_send![target.window(), performClose: nil];
    }
    Ok(())
}

/// Closes `handle` with a `nextResponder` observer installed, then checks
/// AppKit can still remove that observer.
async fn close_observed(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    close: impl FnOnce(&Target, &mut AsyncApp) -> Result<()>,
) -> Result<()> {
    let target = handle.update(cx, |_, window, _| Target::acquire(window))??;
    let view = observed_view(&target)?;
    let observer = unsafe { Observer::install(view) }?;
    // Native close reenters GPUI, so it runs outside the update above.
    close(&target, cx)?;
    let deadline = Instant::now() + SETTLE;
    while cx.update(|cx| cx.windows().contains(&handle)) {
        ensure!(Instant::now() < deadline, "native window did not close");
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
    // The class AppKit subclassed must still be the one its observer belongs
    // to. The adapter's old drop reset it here, and the removal below then
    // raised NSRangeException inside AppKit.
    ensure!(
        unsafe { &*view }.class().name().starts_with(OBSERVED),
        "closing the window discarded AppKit's key-value subclass"
    );
    unsafe { observer.release(view) }
}

/// The view AppKit's observing and the accessibility adapter share: the
/// window's content view, which `SubclassingAdapter::for_window` subclasses and
/// which AppKit observes `nextResponder` on. GPUI's own view is a subview and
/// carries neither, so observing it would prove nothing.
fn observed_view(target: &Target) -> Result<id> {
    // SAFETY: `contentView` is a Cocoa getter returning a window-owned view
    // under autorelease semantics; the window outlives this fixture call, so
    // the bare `id` is valid for its whole use.
    let view: id = unsafe { msg_send![target.window(), contentView] };
    ensure!(!view.is_null(), "fixture window has no content view");
    Ok(view)
}

/// A bare `NSObject` registered for key-value observing of one view's
/// `nextResponder`, so the fixture owns exactly the registration AppKit makes.
struct Observer(id);

impl Observer {
    /// Registers a fresh observer on `view` and checks AppKit's own subclass is
    /// the one wrapping the accessibility adapter's.
    ///
    /// # Safety
    ///
    /// `view` must be a live AppKit view on the main thread, which
    /// `Target::acquire` has already established.
    unsafe fn install(view: id) -> Result<Self> {
        let observer: id = unsafe { msg_send![class!(NSObject), new] };
        ensure!(!observer.is_null(), "cannot create a key-value observer");
        // Bound for the whole call: Foundation caches the string in the
        // property it builds for this class, so a key path freed first leaves
        // the next lookup hashing freed memory.
        let key_path = key_path();
        // SAFETY: AppKit owns this live view and the observer outlives the
        // registration, which `release` removes on the same thread.
        unsafe {
            let _: () = msg_send![view, addObserver: observer
                forKeyPath: key_path.id() options: 0_usize
                context: std::ptr::null_mut::<c_void>()];
        }
        // SAFETY: `view` is the live main-thread content view this fixture was
        // handed; AppKit owns it for the window's lifetime, so borrowing it for
        // this class read is sound.
        let observed = unsafe { &*view }.class();
        ensure!(
            observed.name().starts_with(OBSERVED),
            "expected a key-value subclass over the active accessibility adapter, found {}",
            observed.name()
        );
        Ok(Self(observer))
    }

    /// Removes the registration and frees the observer.
    ///
    /// # Safety
    ///
    /// `view` must be the same live main-thread view this observer was
    /// installed on.
    unsafe fn release(self, view: id) -> Result<()> {
        // Bound for the whole call, as in `install`.
        let key_path = key_path();
        // This is the call that raised NSRangeException while the adapter's
        // drop reset the class the observer was registered against.
        unsafe {
            let _: () = msg_send![view, removeObserver: self.0 forKeyPath: key_path.id()];
            let _: () = msg_send![self.0, release];
        }
        Ok(())
    }
}

/// The key path AppKit observes, owned by the caller so it stays alive for the
/// message that reads it.
fn key_path() -> KeyPath {
    KeyPath(NSString::from_str(KEY_PATH))
}

/// An owned key path string. Owning it is the point: a bare `id` freed before
/// the observing call left Foundation hashing a deallocated string.
struct KeyPath(Retained<NSString>);

impl KeyPath {
    /// The borrowed string as the `id` the observing messages take.
    ///
    /// # Safety
    ///
    /// The returned `id` is borrowed, not retained: the caller must keep this
    /// `KeyPath` alive across every message that uses it.
    fn id(&self) -> id {
        (&*self.0 as *const NSString).cast_mut().cast::<Object>()
    }
}
