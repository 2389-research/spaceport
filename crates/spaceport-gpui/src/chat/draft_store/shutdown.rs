// ABOUTME: Keeps the drafts writer alive beyond GPUI's bounded quit hook.
// ABOUTME: On macOS the app must finish writing before it asks AppKit to quit.
use super::{Saved, Store};
use futures_channel::oneshot;
use gpui::App;
use spaceport_state_file::Writer;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

/// The event loop and its caller share the one join handle. Neither quit
/// future owns it: GPUI can drop those futures before their first poll.
#[derive(Clone, Default)]
pub(crate) struct Drain(Rc<RefCell<Option<Writer<Saved>>>>);

impl Drain {
    /// Blocks. Only call after the event loop has returned.
    pub(crate) fn finish(self) {
        if let Some(writer) = self.0.take() {
            writer.finish();
        }
    }
}

#[derive(Default)]
pub(super) struct Worker {
    completed: Option<oneshot::Receiver<()>>,
    drain: Drain,
    #[cfg(any(target_os = "macos", test))]
    preflight: Option<oneshot::Receiver<()>>,
}

impl Worker {
    pub(super) fn start<G: Send + 'static>(
        path: PathBuf,
        initialize: impl FnOnce() -> G + Send + 'static,
    ) -> Self {
        // Dropping these senders follows the final write attempt, even on
        // failure. An external quit during preflight can still wait on its
        // own signal without taking the preflight task's receiver away.
        let (signal, completed) = oneshot::channel();
        #[cfg(any(target_os = "macos", test))]
        let (early, preflight) = oneshot::channel();
        #[cfg(any(target_os = "macos", test))]
        let signal = (signal, early);
        let writer =
            Writer::start_with_initialization("chat-drafts", path, move |_| (signal, initialize()));
        match writer {
            Ok(writer) => Self {
                completed: Some(completed),
                drain: Drain(Rc::new(RefCell::new(Some(writer)))),
                #[cfg(any(target_os = "macos", test))]
                preflight: Some(preflight),
            },
            Err(error) => {
                tracing::warn!(%error, "Cannot start the chat drafts worker");
                Self::default()
            }
        }
    }

    pub(super) fn save(&self, saved: &Saved) {
        if let Some(writer) = self.drain.0.borrow().as_ref() {
            writer.save(saved.clone());
        }
    }
}

impl Store {
    pub(crate) fn drain(&self) -> Drain {
        self.writer.drain.clone()
    }

    pub(crate) fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.on_app_quit(|cx| {
            Self::finalize(cx);
            let completed = cx.global_mut::<Self>().writer.completed.take();
            async move {
                if let Some(completed) = completed {
                    let _ = completed.await;
                }
            }
        })
        .detach();
    }

    fn finalize(cx: &mut App) {
        if cx.global::<Self>().quitting {
            return;
        }
        // Read every live composer before GPUI releases the windows: the last
        // poll may be behind what a person typed since it, and no window's
        // quit order may decide whether its drafts are kept. Fit replacements
        // and clears together, as in a single poll.
        let now_ms = crate::chat::now_ms();
        crate::SpaceportWindow::save_every_chat_draft(cx, now_ms);
        let store = cx.global_mut::<Self>();
        if let Err(error) = store.merge_quit_batch(now_ms) {
            tracing::warn!(%error, "Cannot save the chat drafts");
        }
        store.quitting = true;
        if let Some(writer) = store.writer.drain.0.borrow_mut().as_mut() {
            writer.stop();
        }
    }

    pub(crate) fn request_quit(cx: &mut App) {
        // Linux and Windows return from run() on ordinary quit. AppKit can
        // exit inside terminate: without ever returning to our caller.
        #[cfg(not(target_os = "macos"))]
        cx.quit();
        #[cfg(target_os = "macos")]
        Self::preflight(cx, |cx| cx.quit());
    }

    #[cfg(any(target_os = "macos", test))]
    pub(in crate::chat) fn preflight(cx: &mut App, quit: impl FnOnce(&mut App) + 'static) {
        // A command can still hold the root view. On last close its release
        // must also get the chance to save before we stop the writer.
        cx.defer(move |cx| {
            let Some(store) = Self::of(cx) else {
                return quit(cx);
            };
            if store.quitting {
                return;
            }
            Self::finalize(cx);
            let Some(completed) = cx.global_mut::<Self>().writer.preflight.take() else {
                return quit(cx);
            };
            // Keyboard focus and mouse actions must both stop at the snapshot.
            for window in cx.windows() {
                if let Some(window) = window.downcast::<crate::SpaceportWindow>() {
                    let _ = window.update(cx, |view, window, cx| {
                        view.chats.input_frozen = true;
                        window.disable_focus(cx);
                    });
                }
            }
            cx.spawn(async move |cx| {
                let _ = completed.await;
                cx.update(quit);
            })
            .detach();
        });
    }

    #[cfg(test)]
    pub(in crate::chat) fn with_writer<G: Send + 'static>(
        path: PathBuf,
        initialize: impl FnOnce() -> G + Send + 'static,
    ) -> Self {
        let writer = Worker::start(path, initialize);
        Self {
            writer,
            ..Self::default()
        }
    }
}
