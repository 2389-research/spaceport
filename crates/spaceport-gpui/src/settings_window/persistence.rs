// ABOUTME: Runs Settings loads and serial saves off the UI thread.
// ABOUTME: Reconciles captured writes and drains accepted edits before shutdown.
//! Loading and saving preferences off the UI thread, then reconciling the result,
//! including the config watcher and the saves that finish when the app quits.
// i18n: migrated
use super::{Section, SettingsWindow};
use crate::{
    config::{Config, FontFace, Theme, ThemeName},
    herdr_settings::{self, Edit},
    i18n::{Localize, fl},
};
use gpui::*;
#[cfg(test)]
use spaceport_settings::SessionIdentity;
pub(super) use spaceport_settings::save_queue::{
    Kind, Operation, Reconciled, SharedWrite, reconcile,
};
use spaceport_settings::save_queue::{Lifecycle as SaveQueue, PendingWrite};

/// Settings can follow another window before a queued save even starts.
/// Keep the local reload with the window that accepted the edit.
#[derive(Clone)]
pub(super) struct ReloadTarget {
    owner: WeakEntity<crate::SpaceportWindow>,
    target: spaceport_client::ConnectTarget,
}

impl ReloadTarget {
    fn enqueue(
        self,
        current: &WeakEntity<crate::SpaceportWindow>,
        cx: &mut App,
    ) -> spaceport_client::Result<()> {
        use spaceport_client::Error::Disconnected;

        let owner = self
            .owner
            .upgrade()
            .or_else(|| current.upgrade())
            .ok_or(Disconnected)?;
        owner.update(cx, |source, _| {
            // A replacement window can also have a different local session.
            // Only the matching endpoint may hold the reload until activation.
            source
                .endpoints
                .iter_mut()
                .find(|endpoint| endpoint.connection.target == self.target)
                .ok_or(Disconnected)?
                .reload_config()
        })
    }
}

pub(super) type Request =
    spaceport_settings::save_queue::Request<Loaded, crate::Error, Option<ReloadTarget>>;
/// The bounded queue those writes wait in.
pub(super) type Lifecycle = SaveQueue<Request>;

pub(super) struct Loaded {
    pub(super) config: Config,
    pub(super) keymap: spaceport_keymap::Keymap,
    pub(super) theme: Theme,
    pub(super) shared: Option<herdr_settings::Settings>,
    pub(super) error: Option<String>,
}

pub(super) type SaveCompletion = std::result::Result<Reconciled, std::sync::Arc<crate::Error>>;

/// The watched GUI-local and daemon config files, read together.
pub(super) type Sample = [crate::config::watch::Fingerprint; 2];

fn watched_paths() -> Option<[std::path::PathBuf; 2]> {
    let local = Config::local_path().ok()?;
    Some([
        local,
        crate::config::view_settings_path(spaceport_client::local_var),
    ])
}

fn sample(paths: &[std::path::PathBuf; 2]) -> Sample {
    paths
        .each_ref()
        .map(|path| crate::config::watch::fingerprint(path))
}

/// Decides when the watched files need a reload, acknowledging both the
/// watcher's own completed reloads and this window's saves.
#[derive(Default)]
pub(super) struct ConfigWatch {
    watch: crate::config::watch::Watch<Sample>,
    /// The sample a started reload will reflect, and the load revision then.
    pending: Option<(Sample, u64)>,
}

impl ConfigWatch {
    /// `saved` is the state this window's last save wrote and reloaded, and
    /// `revision` the window's current load revision. `true` means reload now.
    pub(super) fn observe(
        &mut self,
        sample: Sample,
        saved: Option<Sample>,
        revision: u64,
        busy: bool,
    ) -> bool {
        if let Some((pending, started)) = self.pending
            && started != revision
        {
            self.watch.accept(pending);
            self.pending = None;
        }
        // After `pending`: a save always follows the watcher reload it waited
        // on, so its sample is the newer one.
        if let Some(saved) = saved {
            self.watch.accept(saved);
        }
        let due = self.watch.observe(sample) && !busy;
        if due {
            self.pending = Some((sample, revision));
        }
        due
    }
}

#[cfg(test)]
type SizeWriter = dyn Fn(Vec<(FontFace, f32)>) -> crate::Result<()> + Send + Sync;

#[cfg(test)]
#[derive(Clone)]
pub(super) struct SizeIo {
    pub(super) write: std::sync::Arc<SizeWriter>,
    pub(super) load: fn() -> crate::Result<Loaded>,
}

#[cfg(test)]
type SessionIdentityWriter =
    dyn Fn(SessionIdentity, SessionIdentity) -> crate::Result<()> + Send + Sync;

/// The Session identity page's write through a test's own store instead of the
/// local overrides file: the committed and asked values in, a reload out.
#[cfg(test)]
#[derive(Clone)]
pub(super) struct SessionIdentityIo {
    pub(super) write: std::sync::Arc<SessionIdentityWriter>,
    pub(super) load: std::sync::Arc<dyn Fn() -> crate::Result<Loaded> + Send + Sync>,
}

impl SettingsWindow {
    pub(super) fn watch_config(&mut self, cx: &mut Context<Self>) {
        let Some(paths) = watched_paths() else {
            return;
        };
        self._watch = Some(cx.spawn(async move |this, cx| {
            let mut watch = ConfigWatch::default();
            loop {
                let paths = paths.clone();
                let sample = cx
                    .background_executor()
                    .spawn(async move { sample(&paths) })
                    .await;
                if this
                    .update(cx, |this, cx| {
                        // This window owns the Dock icon too, and the system's icon
                        // style reaches an alternate only by drawing it again.
                        crate::app_icon::follow_system_style();
                        this.refresh_sharing(cx);
                        let saved = this.saved_sample.take();
                        if watch.observe(sample, saved, this.load_revision, this.busy()) {
                            this.reload(cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
            }
        }));
    }

    pub(super) fn shutdown(&mut self, cx: &mut Context<Self>) -> Task<crate::Result<()>> {
        #[cfg(test)]
        if let Some(io) = self.size_io.clone() {
            return self.shutdown_with(move |sizes| (io.write)(sizes), cx);
        }
        self.shutdown_with(
            |sizes| Config::save_font_sizes(&sizes).map_err(crate::Error::from),
            cx,
        )
    }

    pub(super) fn shutdown_with(
        &mut self,
        write: impl FnOnce(Vec<(FontFace, f32)>) -> crate::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Task<crate::Result<()>> {
        self.hover_theme(None, cx);
        self.persistence.quit();
        self._watch = None;
        let pending = self.take_pending_control_sizes();
        let theme = self.take_shutdown_theme();
        let layout = self
            .layout_intent
            .take()
            .filter(|mode| !matches!(self.persistence.kind(), Some(Kind::Layout(saved)) if saved == mode))
            .map(|mode| self.layout_operation(mode));
        let sidebar = self.take_shutdown_sidebar();
        let completion = self.save_completion.take();
        let mut pending_writes = self.persistence.take_pending();
        let executor = cx.background_executor().clone();
        cx.background_executor().spawn(async move {
            let mut shared = None;
            let mut preceding = Ok(());
            if let Some(completion) = completion {
                // Yield rather than occupying the executor thread needed by
                // the preceding save, including single-threaded test workers.
                loop {
                    match completion.try_recv() {
                        Ok(result) => {
                            match result {
                                Ok(reconciled) => {
                                    shared = reconciled.snapshot;
                                    if let Some(write) = reconciled.write {
                                        for request in &mut pending_writes {
                                            request.advance_shared(&write);
                                        }
                                    }
                                }
                                Err(error) => preceding = Err(crate::Error::SettingsSave(error)),
                            }
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                        Err(std::sync::mpsc::TryRecvError::Empty) => {
                            executor.timer(std::time::Duration::from_millis(10)).await;
                        }
                    }
                }
            }
            while let Some(request) = pending_writes.pop_front() {
                let (operation, load, _) = request.into_parts();
                let saved = operation.run();
                let loaded = load();
                let reconciled = reconcile(
                    &saved,
                    loaded
                        .as_ref()
                        .ok()
                        .and_then(|loaded| loaded.shared.as_ref()),
                );
                if saved.is_ok() {
                    shared = reconciled.snapshot;
                }
                if let Some(write) = reconciled.write {
                    for request in &mut pending_writes {
                        request.advance_shared(&write);
                    }
                }
                preceding = preceding.and(saved.map(|_| ()));
            }
            let sizes = if pending.is_empty() {
                Ok(())
            } else {
                write(pending)
            };
            let theme = theme.map_or(Ok(()), |theme| theme(shared));
            let layout = layout.map_or(Ok(()), |write| write());
            let sidebar = sidebar.map_or(Ok(()), |write| write());
            preceding.and(sizes).and(theme).and(layout).and(sidebar)
        })
    }

    pub(super) fn save_control_sizes(
        &mut self,
        sizes: Vec<(FontFace, f32)>,
        cx: &mut Context<Self>,
    ) {
        #[cfg(test)]
        if let Some(io) = self.size_io.clone() {
            self.save_kind(
                move || (io.write)(sizes),
                io.load,
                false,
                Kind::Ordinary,
                cx,
            );
            return;
        }
        self.save_kind(
            move || Config::save_font_sizes(&sizes).map_err(crate::Error::from),
            self.loader(cx),
            false,
            Kind::Ordinary,
            cx,
        );
    }

    pub(super) fn loader(
        &self,
        cx: &App,
    ) -> impl FnOnce() -> crate::Result<Loaded> + Send + 'static + use<> {
        let light = matches!(
            cx.window_appearance(),
            WindowAppearance::Light | WindowAppearance::VibrantLight
        );
        let text_system = cx.text_system().clone();
        let installed = self.installed_fonts.clone();
        move || {
            let mut config = Config::load()?;
            config.resolve_fonts(|| {
                installed
                    .get_or_init(|| text_system.all_font_names())
                    .iter()
                    .cloned()
            });
            let (shared, error, theme) = match herdr_settings::Settings::load() {
                Ok(shared) => {
                    config.apply_shared_notifications(&shared);
                    let theme = if ThemeName::follows_herdr(&config.theme, light) {
                        shared.theme(light)?.styled_for(&config)
                    } else {
                        config.theme(light)?
                    };
                    (Some(shared), None, theme)
                }
                // The side shown has no theme without Herdr's settings.
                Err(error) if ThemeName::follows_herdr(&config.theme, light) => {
                    return Err(error.into());
                }
                Err(error) => (
                    None,
                    Some(fl!("settings-error-load-herdr", error = error.localize())),
                    config.theme(light)?,
                ),
            };
            let keymap = crate::config::keymap(&config)?;
            Ok(Loaded {
                config,
                keymap,
                theme,
                shared,
                error,
            })
        }
    }

    pub(super) fn apply_loaded(&mut self, loaded: crate::Result<Loaded>, cx: &mut Context<Self>) {
        self.load_revision = self.load_revision.wrapping_add(1);
        // A released slider's save has reloaded, or a reload with no save
        // replaced a drag that never ended: either way show the file.
        self.drop_number_preview(cx);
        let valid = loaded.is_ok();
        match loaded {
            Ok(loaded) => {
                self.loaded_config = loaded.config.clone();
                let live = self
                    .theme_intent
                    .as_ref()
                    .map(|_| (self.config.theme.clone(), self.theme.clone()));
                crate::caffeine::set_scope(loaded.config.status_bar.keep_awake_scope, cx);
                // Settings may outlive every main window, whose reload also follows it.
                crate::i18n::follow_config(&loaded.config.language, cx);
                // This window also owns the Dock icon, so a pick shows at once
                // even when no main window is open.
                if loaded.config.app_icon != self.config.app_icon {
                    crate::app_icon::apply(loaded.config.app_icon);
                }
                // The language list's choices follow the setting (a tag
                // without messages is listed), so a list opened before the
                // setting changed would pick by stale positions.
                if loaded.config.language != self.config.language
                    && self
                        .dropdown
                        .as_ref()
                        .is_some_and(|open| open.field == super::inputs::DropdownField::Language)
                {
                    self.dropdown = None;
                }
                self.config = loaded.config;
                self.keymap = loaded.keymap;
                if let Some(mode) = self.layout_intent {
                    self.config.layout.mode = mode;
                }
                self.rebase_sidebar_draft();
                // A load replaces the Session identity draft's values, unless a
                // preview or a refused write is still on screen: those wait for
                // the person's answer, and the write's own reload follows them.
                if !self.session_identity.previewing() && self.session_identity_asked.is_none() {
                    self.session_identity =
                        spaceport_settings::SessionIdentityDraft::of(self.config.session_identity);
                }
                self.theme = loaded.theme;
                if let Some((name, theme)) = live {
                    self.config.theme = name;
                    self.theme = theme;
                }
                self.shared = loaded.shared;
                self.error = loaded.error;
                self.sync_chat_env_field(cx);
                self.sync_sharing_field(cx);
                // The saved volume reaches the shared sound worker now, not when
                // a main window's watcher next reloads, which waits for its
                // samples.
                if let Some(source) = self.source.upgrade() {
                    source.read(cx).sound.set_volume(self.config.sound.volume);
                }
            }
            Err(error) => self.error = Some(fl!("settings-error-reload", error = error.localize())),
        }
        // Appearance or system contrast may have changed while the loader was
        // running. Re-resolve a mismatched contrast or Follow Herdr from the
        // prepared snapshot against the current OS state.
        if valid && self.theme.contrast != self.config.contrast.or_system() {
            self.follow_system_appearance(cx);
        }
        self.sync_appearance(cx);
        self.drive_theme_intent(cx);
        if valid {
            self.publish_appearance(cx);
        }
        cx.notify();
    }

    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        let load = self.loader(cx);
        self.reload_everything(load, cx);
    }

    /// Re-reads the local files with `load` and, on a page that shows SSH
    /// hosts, every host's pane-history state, so a failed host gets another
    /// try.
    pub(super) fn reload_everything(
        &mut self,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        // Buttons stay clickable while busy; the remote re-read must not start
        // for a reload `reload_with` would then refuse.
        if self.busy() {
            return;
        }
        if matches!(self.section, Section::General | Section::Tabs) {
            self.sync_remote_history(true, cx);
        }
        self.reload_with(load, cx);
    }

    pub(super) fn reload_with(
        &mut self,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.busy() {
            return;
        }
        self.persistence.begin_load();
        self.error = None;
        // Size intents can arrive while this read is running. Keep the model
        // alive until reconciliation has transferred them to the save worker.
        let retained = cx.entity();
        let load = cx.background_executor().spawn(async move { load() });
        cx.spawn(async move |_, cx| {
            let loaded = load.await;
            retained.update(cx, |this, cx| {
                this.persistence.finish_load();
                if this.persistence.quitting() {
                    return;
                }
                this.resume_pending(cx);
                this.apply_loaded(loaded, cx);
                this.finish_close(cx);
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn save_native(
        &mut self,
        operation: impl FnOnce() -> crate::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.save_with(operation, self.loader(cx), false, cx);
    }

    pub(super) fn save_shared(&mut self, edit: Edit, cx: &mut Context<Self>) {
        self.save_shared_with(edit, self.loader(cx), cx);
    }

    pub(super) fn reload_target(&self, shared: bool) -> Option<ReloadTarget> {
        if !shared {
            return None;
        }
        Some(ReloadTarget {
            owner: self.source.clone(),
            target: self.source_window.local_target.clone()?,
        })
    }

    fn save_request(
        &self,
        operation: Operation<crate::Error>,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        shared: bool,
    ) -> Request {
        Request::new(operation, Box::new(load), self.reload_target(shared))
    }

    pub(super) fn save_shared_with(
        &mut self,
        edit: Edit,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(shared) = self.shared.clone() else {
            return;
        };
        self.submit(
            self.save_request(
                Operation::Shared {
                    snapshot: std::sync::Arc::new(shared),
                    edit,
                },
                load,
                true,
            ),
            cx,
        );
    }

    pub(super) fn save_with(
        &mut self,
        operation: impl FnOnce() -> crate::Result<()> + Send + 'static,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        shared: bool,
        cx: &mut Context<Self>,
    ) {
        self.submit(
            self.save_request(Operation::plain(operation), load, shared),
            cx,
        );
    }

    fn submit(&mut self, request: Request, cx: &mut Context<Self>) {
        if self.persistence.quitting() || self.persistence.closing() {
            return;
        }
        if self.busy() {
            if !self.persistence.enqueue(request) {
                self.error = Some(fl!("settings-save-queue-full"));
                cx.notify();
            }
            return;
        }
        self.start_save(request, Kind::Ordinary, |_| {}, cx);
    }

    pub(super) fn save_with_completion(
        &mut self,
        operation: impl FnOnce() -> crate::Result<()> + Send + 'static,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        shared: bool,
        on_saved: impl FnOnce(&mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        // This action's UI is disabled while busy. Its callback records the
        // managed skill choice, so retain its existing single-write contract.
        if self.busy() || self.persistence.closing() {
            return;
        }
        self.start_save(
            self.save_request(Operation::plain(operation), load, shared),
            Kind::Ordinary,
            on_saved,
            cx,
        );
    }

    pub(super) fn save_kind(
        &mut self,
        operation: impl FnOnce() -> crate::Result<()> + Send + 'static,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        shared: bool,
        kind: Kind,
        cx: &mut Context<Self>,
    ) {
        self.save_kind_with_snapshot(
            move || operation().map(|_| None),
            load,
            self.reload_target(shared),
            kind,
            cx,
        );
    }

    pub(super) fn save_kind_with_snapshot(
        &mut self,
        operation: impl FnOnce() -> crate::Result<Option<SharedWrite>> + Send + 'static,
        load: impl FnOnce() -> crate::Result<Loaded> + Send + 'static,
        reload_target: Option<ReloadTarget>,
        kind: Kind,
        cx: &mut Context<Self>,
    ) {
        if self.busy() {
            return;
        }
        self.start_save(
            Request::new(
                Operation::Captured(Box::new(operation)),
                Box::new(load),
                reload_target,
            ),
            kind,
            |_| {},
            cx,
        );
    }

    /// Settles the draft fields a save was writing: the chat's environment and
    /// the Sharing page's ticket acknowledge only the text they submitted, and
    /// a refused ticket keeps its own words beside the field.
    fn settle_field_drafts(
        &mut self,
        saved: &std::result::Result<(), std::sync::Arc<crate::Error>>,
        cx: &mut Context<Self>,
    ) {
        self.finish_chat_env_save(saved.is_ok(), cx);
        self.finish_sharing_save(saved.as_ref().err().map(|error| error.localize()), cx);
    }

    /// A landed Session identity write stops its retry for good, whatever the
    /// reload read back: a reload that failed already says the saved state is
    /// not shown, and a file another writer changed in between is the file
    /// now. A refused write keeps the asked values for the page's retry.
    /// Called before the loaded state is applied, whose theme drive flushes any
    /// waiting draft.
    fn settle_session_identity(
        &mut self,
        identity_save: bool,
        saved: bool,
        loaded: &crate::Result<Loaded>,
    ) {
        if !identity_save || !saved {
            return;
        }
        self.session_identity_asked = None;
        if let Ok(loaded) = loaded {
            self.session_identity =
                spaceport_settings::SessionIdentityDraft::of(loaded.config.session_identity);
        }
    }

    fn resume_pending(&mut self, cx: &mut Context<Self>) {
        if let Some(request) = self.persistence.take_next() {
            self.start_save(request, Kind::Ordinary, |_| {}, cx);
        }
    }

    fn start_save(
        &mut self,
        request: Request,
        kind: Kind,
        on_saved: impl FnOnce(&mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let (operation, load, reload_target) = request.into_parts();
        self.persistence.begin_save(kind);
        self.error = None;
        let retained = cx.entity();
        let (finished, completion) = std::sync::mpsc::sync_channel(1);
        self.save_completion = Some(completion);
        // Only a watched window needs its own write fingerprinted.
        let watched = self._watch.is_some().then(watched_paths).flatten();
        let work = cx.background_executor().spawn(async move {
            let saved = operation.run();
            // Fingerprint before loading: the load then reflects at least this
            // state, and any later edit still differs for the watcher.
            let written = watched.as_ref().map(sample);
            // A persistence error can occur after replacement. Always reconcile.
            let loaded = load();
            let reconciled = reconcile(
                &saved,
                loaded
                    .as_ref()
                    .ok()
                    .and_then(|loaded| loaded.shared.as_ref()),
            );
            let saved = saved.map(|_| ()).map_err(std::sync::Arc::new);
            let _ = finished.send(saved.clone().map(|()| reconciled.clone()));
            (saved, loaded, written, reconciled.write)
        });
        cx.spawn(async move |_, cx| {
            let (saved, loaded, written, shared_write) = work.await;
            retained.update(cx, |this, cx| {
                let kind = this.persistence.finish_save();
                this.save_completion = None;
                this.saved_sample = written;
                if saved.is_ok() {
                    on_saved(cx);
                }
                if this.persistence.quitting() {
                    return;
                }
                let reloaded = loaded.is_ok();
                let theme_save = matches!(kind, Kind::Theme(_));
                let layout_save = matches!(kind, Kind::Layout(_));
                if saved.is_err() {
                    // Failed drafts stay live until an explicit retry.
                    this.persistence.fail();
                }
                if saved.is_ok() && matches!(&kind, Kind::Theme(revision)
                    if this.theme_intent.as_ref().is_some_and(|intent| intent.revision == *revision)) {
                    this.theme_intent = None;
                    super::drafts::drafts_mut(cx).clear_theme();
                }
                if saved.is_ok() && matches!(&kind, Kind::Layout(mode) if this.layout_intent == Some(*mode)) {
                    this.layout_intent = None;
                    super::drafts::drafts_mut(cx).clear_layout();
                }
                this.settle_session_identity(matches!(kind, Kind::SessionIdentity), saved.is_ok(), &loaded);
                let sidebar_save = match kind { Kind::Sidebar(intent) => Some(intent), _ => None };
                let sidebar_saved = this.finish_sidebar_save(sidebar_save, saved.is_ok(), cx);
                this.settle_field_drafts(&saved, cx);
                // A later queued success must not hide an earlier refused or failed edit.
                let earlier_error = this.error.take();
                if let Some(write) = shared_write { this.persistence.advance_shared(write); }
                this.resume_pending(cx);
                this.apply_loaded(loaded, cx);
                this.error = earlier_error.or(this.error.take());
                if sidebar_saved {
                    this.broadcast_sidebar(cx);
                }
                if theme_save && saved.is_ok() {
                    this.broadcast_theme(cx);
                }
                if layout_save && saved.is_ok() {
                    this.broadcast_layout(cx);
                }
                this.finish_close(cx);
                // Success is visible in the controls themselves; only problems
                // earn a footer line.
                if !this.persistence.saving() {
                    this.status = match (saved.is_ok(), reloaded) {
                        (true, true) => None,
                        (true, false) => Some(fl!("settings-saved-unreloaded")),
                        (false, true) => Some(fl!("settings-save-failed-reloaded")),
                        (false, false) => Some(fl!("settings-save-failed")),
                    };
                }
                if let Err(error) = &saved {
                    this.error = Some(fl!("settings-error-save", error = error.localize()));
                }
                if saved.is_ok()
                    && let Some(target) = reload_target
                    && let Err(error) = target.enqueue(&this.source, cx)
                    && !this.persistence.saving()
                {
                    this.status = Some(fl!("settings-saved-daemon-unqueued", error = error.to_string()));
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
