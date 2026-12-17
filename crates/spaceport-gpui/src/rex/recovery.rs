// ABOUTME: Retry lost Rex observations per device without resending terminal input.
// ABOUTME: Bind keyboard recovery to the same instance, placement and selection.
use super::{
    Monitor, Observation, Ready,
    hosts::{self, Host},
};
use crate::{SpaceportWindow, menu::devices::RexDevices};
use gpui::App;
use spaceport_rex_client::{Error, Result, control};
use std::{
    hash::{BuildHasher, RandomState},
    sync::{Arc, Weak},
    time::Duration,
};

pub(super) struct Recovery {
    pub(super) resume: bool,
    ticket: Arc<()>,
}

impl Monitor {
    pub(super) fn begin_recovery(&mut self, resume: bool) -> Weak<()> {
        let job = self.retry.insert(Recovery {
            resume,
            ticket: Arc::new(()),
        });
        Arc::downgrade(&job.ticket)
    }

    pub(crate) fn cancel_recovery(&mut self) {
        self.retry = None;
    }

    pub(super) fn may_resume(&self) -> bool {
        self.retry.as_ref().is_some_and(|job| job.resume)
    }

    pub(super) fn same_pane(&self, fresh: &Observation, identity: &control::Pin) -> bool {
        let Some(tab) = self.space().and_then(|space| space.tab()) else {
            return false;
        };
        let key = tab.key();
        self.pin.as_deref() == Some(identity)
            && tab.id.is_some()
            && fresh.spaces.iter().any(|space| {
                space.id == key.0
                    && space.tabs.iter().any(|next| {
                        next.id == tab.id
                            && next
                                .panes
                                .iter()
                                .any(|pane| pane.supported && &pane.key == key)
                    })
            })
    }
}

pub(super) fn lost(target: Option<&str>, error: Error, cx: &mut App) {
    let Some(old) = Monitor::find(target, cx) else {
        return;
    };
    let resume = old.can_resume_input(cx);
    let owner = old.input.focus(cx);
    let scroll = old.recovery_scroll(cx);
    let saved = target
        .filter(|_| error.retryable_transport() && old.pin.is_some())
        .and_then(|target| RexDevices::saved(cx).iter().find(|h| h.target == target))
        .cloned();
    // GPUI may retain the outgoing terminal's focus even after dropping its view.
    // Move only that handle to the workspace before releasing the attachment.
    if let Some(owner) = owner
        && let Some(handle) = cx
            .windows()
            .into_iter()
            .find_map(|w| w.downcast::<SpaceportWindow>())
    {
        let _ = handle.update(cx, |view, window, cx| {
            if view.menu.page.is_none() && owner.is_focused(window) {
                window.focus(&view.focus, cx);
            }
        });
    }
    let Some(monitor) = Monitor::find_mut(target, cx) else {
        return;
    };
    monitor.restore_scroll = scroll;
    monitor.fail(super::doctor::failure(&error));
    let Some(saved) = saved else { return };
    let ticket = monitor.begin_recovery(resume);
    let timer = cx.background_executor().clone();
    cx.spawn(async move |cx| {
        let jitter = RandomState::new();
        for attempt in 0_u64.. {
            timer.timer(delay(attempt, jitter.hash_one(attempt))).await;
            let current = cx.update(|cx| {
                let monitor = Monitor::find_mut(Some(&saved.target), cx)?;
                if ticket.strong_count() == 0 {
                    return None;
                }
                monitor.attempting();
                Some(())
            });
            if current.is_none() {
                return;
            }
            let host = saved.clone();
            let request = ticket.clone();
            let result = timer.spawn(async move { reconnect(&host, request) }).await;
            if result.as_ref().is_err_and(Error::retryable_transport) {
                continue;
            }
            cx.update(|cx| finish(&saved.target, &ticket, result, cx));
            return;
        }
    })
    .detach();
}

pub(super) fn delay(attempt: u64, jitter: u64) -> Duration {
    let base = 500_u64 << attempt.min(6);
    Duration::from_millis(base + jitter % (base / 2))
}

fn reconnect(saved: &Host, ticket: Weak<()>) -> Result<Ready> {
    let records = hosts::load().map_err(|_| Error::Untrusted)?;
    let current = records
        .iter()
        .find(|h| saved.same_device(h))
        .ok_or(Error::Identity)?;
    Ready::connect(&current.target, &current.label, Some(current), ticket)
}

fn finish(target: &str, ticket: &Weak<()>, result: Result<Ready>, cx: &mut App) {
    let Some(old) = Monitor::find(Some(target), cx) else {
        return;
    };
    if !old
        .retry
        .as_ref()
        .is_some_and(|job| Weak::ptr_eq(&Arc::downgrade(&job.ticket), ticket))
    {
        return;
    }
    let ready = match result {
        Ok(ready) => ready,
        Err(error) => {
            if let Some(stale) = Monitor::find_mut(Some(target), cx) {
                stale.cancel_recovery();
                stale.fail(super::doctor::failure(&error));
                stale.reconnect_error = Some(crate::i18n::fl!("add-device-rex-failed"));
            }
            return;
        }
    };
    if !old.visible() {
        ready.install(cx);
        return;
    }
    let resume = old.may_resume() && ready.same_pane(old);
    #[cfg(feature = "integration-test")]
    eprintln!(
        "rex_recovery eligible={} same={}",
        old.may_resume(),
        ready.same_pane(old)
    );
    let shown = old.space().and_then(|space| space.key()).cloned();
    if let Some(handle) = cx
        .windows()
        .into_iter()
        .find_map(|w| w.downcast::<SpaceportWindow>())
    {
        let _ = handle.update(cx, |view, window, cx| {
            let focus = view.rex_can_focus(window, cx);
            ready.install(cx);
            if focus {
                view.restore_rex_pane(shown.as_ref(), resume, window, cx);
                if resume && cx.global::<Monitor>().input_view().is_some() {
                    cx.global_mut::<Monitor>().terminal_attempt = 1;
                }
            } else {
                view.show_rex_pane(shown.as_ref(), cx);
            }
            cx.notify();
        });
    }
}
