// ABOUTME: Runs one Apple Intelligence request for the reviewed workspace context.
// ABOUTME: Cancels on hide, navigation, stale data or timeout and keeps no transcript.
use super::context::Input;
use super::*;
use crate::briefing::Error;
use futures_lite::{AsyncReadExt, AsyncWriteExt, future};
use std::{process::Stdio, rc::Rc, time::Duration};

const MAX_BYTES: u64 = 4096;

// A copied app can only run the companion it ships. The unbundled Cargo
// binary and native test harness use the output of their own build script.
fn helper_path(exe: &std::path::Path) -> std::path::PathBuf {
    if exe
        .parent()
        .is_some_and(|dir| dir.ends_with("Contents/MacOS"))
    {
        exe.with_file_name("briefing-model")
    } else {
        std::path::Path::new(env!("OUT_DIR")).join("briefing-model")
    }
}

async fn generate(evidence: Input) -> Result<String, Error> {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "notes": evidence.notes, "titlesOnly": evidence.titles_only,
    }))
    .map_err(|_| Error::Invalid)?;
    if bytes.len() > 32768 {
        return Err(Error::Invalid);
    }
    let command = spaceport_client::new_command(helper_path(&std::env::current_exe()?));
    let mut child = async_process::Command::from(command)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let mut input = child.stdin.take().ok_or(Error::Invalid)?;
    input.write_all(&bytes).await?;
    drop(input);
    let mut answer = String::new();
    child
        .stdout
        .take()
        .ok_or(Error::Invalid)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut answer)
        .await?;
    if answer.len() as u64 > MAX_BYTES {
        return Err(Error::Invalid);
    }
    let status = child.status().await?;
    match status.code() {
        Some(0) => context::paragraph(&answer),
        Some(69) => Err(Error::Unavailable),
        _ => Err(Error::Invalid),
    }
}

enum State {
    Ready,
    Reading {
        _cancel: terminal::Cancel,
        _task: Task<()>,
    },
    Review,
    Running {
        _task: Task<()>,
    },
    Done(Result<String, Error>),
}

pub(super) struct Panel {
    focus: FocusHandle,
    input: Option<Input>,
    screens: terminal::Screens,
    state: State,
    token: Rc<()>,
}

impl Panel {
    fn ready(focus: FocusHandle) -> Self {
        Self {
            focus,
            input: None,
            screens: terminal::Screens::new(),
            state: State::Ready,
            token: Rc::new(()),
        }
    }

    fn review(&mut self, evidence: Option<Input>, failed: bool) {
        self.state = match &evidence {
            Some(input) if input.notes.is_empty() && failed => State::Done(Err(Error::Terminal)),
            Some(input) if input.notes.is_empty() => State::Done(Err(Error::NoExcerpt)),
            Some(_) => State::Review,
            None => State::Done(Err(Error::Invalid)),
        };
        self.input = evidence;
        self.token = Rc::new(());
    }

    fn read_screens(
        &mut self,
        host: spaceport_remote::host_script::Host,
        panes: Vec<terminal::Pane>,
        cx: &mut Context<SpaceportWindow>,
    ) {
        let cancel = terminal::Cancel::default();
        let flag = cancel.0.clone();
        let token = self.token.clone();
        let read = cx.background_spawn(async move { terminal::capture(&host, &panes, &flag) });
        let task = cx.spawn(async move |this, cx| {
            let result = read.await;
            let _ = this.update(cx, |view, cx| {
                invalidate_stale(view);
                if current(view, &token).is_none() {
                    return;
                }
                let failed = result.is_none();
                let screens = result.unwrap_or_default();
                let evidence = Input::read(view, &screens);
                if let Some(panel) = current(view, &token) {
                    panel.screens = screens;
                    panel.review(evidence, failed);
                    cx.notify();
                }
            });
        });
        self.state = State::Reading {
            _cancel: cancel,
            _task: task,
        };
    }

    fn activate(view: &mut SpaceportWindow, token: &Rc<()>, cx: &mut Context<SpaceportWindow>) {
        let Some(panel) = current(view, token) else {
            return;
        };
        if matches!(
            panel.state,
            State::Reading { .. } | State::Running { .. } | State::Done(_)
        ) {
            *panel = Self::ready(panel.focus.clone());
            cx.notify();
            return;
        }
        let Some(selected) = selected(view) else {
            return;
        };
        let evidence = Input::read(view, &selected.screens);
        let host = view
            .endpoints
            .get(view.selected_endpoint)
            .filter(|e| e.connection.handle.is_some())
            .and_then(|e| terminal::host(&e.connection.target, e.live().local_daemon_peer));
        let Some(panel) = current(view, token) else {
            return;
        };
        if matches!(panel.state, State::Ready) {
            if let (Some(host), Some(input)) = (host, evidence.as_ref())
                && let panes = input.panes()
                && !panes.is_empty()
            {
                panel.input = evidence;
                panel.token = Rc::new(());
                panel.read_screens(host, panes, cx);
            } else {
                panel.review(evidence, false);
            }
        } else if panel.input != evidence {
            *panel = Self::ready(panel.focus.clone());
        } else if let Some(input) = evidence {
            let timer = cx.background_executor().timer(Duration::from_secs(20));
            let work = cx.background_spawn(future::or(generate(input), async move {
                timer.await;
                Err(Error::Timeout)
            }));
            let token = token.clone();
            let task = cx.spawn(async move |this, cx| {
                let result = work.await;
                let _ = this.update(cx, |view, cx| {
                    invalidate_stale(view);
                    if let Some(panel) = current(view, &token) {
                        panel.state = State::Done(result);
                        cx.notify();
                    }
                });
            });
            panel.state = State::Running { _task: task };
        }
        cx.notify();
    }

    fn render(&self, theme: &Theme, cx: &mut Context<SpaceportWindow>) -> Div {
        let (id, label, note) = match &self.state {
            State::Ready => (
                "briefing-review-context",
                fl!("briefing-ai-review"),
                fl!("briefing-ai-input"),
            ),
            State::Reading { .. } => (
                "briefing-summary-cancel",
                fl!("briefing-ai-cancel"),
                fl!("briefing-ai-reading"),
            ),
            State::Review => (
                "briefing-summarize",
                fl!("briefing-ai-start"),
                fl!("briefing-ai-check"),
            ),
            State::Running { .. } => (
                "briefing-summary-cancel",
                fl!("briefing-ai-cancel"),
                fl!("briefing-ai-running"),
            ),
            State::Done(result) => (
                "briefing-summary-hide",
                fl!("briefing-ai-hide"),
                match result {
                    Ok(text) => fl!("briefing-ai-result", text = text.clone()),
                    Err(Error::Terminal) => fl!("briefing-ai-terminal-failed"),
                    Err(Error::NoExcerpt) => fl!("briefing-ai-no-excerpt"),
                    Err(Error::Unavailable) => fl!("briefing-ai-unavailable"),
                    Err(_) => fl!("briefing-ai-failed"),
                },
            ),
        };
        let mut panel = div().flex().flex_col().gap(px(8.)).mt(px(12.)).min_w_0();
        if let Some(input) = &self.input {
            if matches!(self.state, State::Review) {
                panel = panel
                    .child(div().text_color(rgb(theme.subtext())).child(note.clone()))
                    .child(
                        div()
                            .id("briefing-reviewed-input")
                            .role(Role::Group)
                            .aria_label(input.preview.clone())
                            .p(px(10.))
                            .rounded(px(corners::CONTROL))
                            .bg(rgb(theme.surface))
                            .child(input.preview.clone()),
                    );
            } else if matches!(self.state, State::Done(_)) {
                panel = input.follow_ups.render(panel, &self.token, theme, cx);
                if matches!(self.state, State::Done(Ok(_))) {
                    panel = panel.child(actions::heading(
                        "briefing-worth-knowing",
                        fl!("briefing-action-worth"),
                    ));
                }
            }
        }
        let mut controls = div().flex().flex_wrap().items_center().gap(px(10.));
        if !matches!(self.state, State::Review) {
            controls = controls.child(
                div()
                    .id("briefing-model-note")
                    .role(Role::Group)
                    .aria_label(note.clone())
                    .flex_auto()
                    .min_w_0()
                    .child(note),
            );
        }
        // A key pressed on Cancel must never activate Summarize on release.
        // Share keyboard focus across transitions, but keep press state per action.
        let token = self.token.clone();
        controls = controls.child(
            self.button(id, label, theme)
                .track_focus(&self.focus)
                .on_click(cx.listener(move |view, _, _, cx| {
                    Self::activate(view, &token, cx);
                })),
        );
        if matches!(self.state, State::Review) {
            let token = self.token.clone();
            controls = controls.child(
                self.button("briefing-context-close", fl!("briefing-ai-cancel"), theme)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        if let Some(panel) = current(view, &token) {
                            *panel = Self::ready(panel.focus.clone());
                            cx.notify();
                        }
                    })),
            );
        }
        let panel = panel.child(controls);
        if let Some(input) = &self.input
            && matches!(self.state, State::Done(Ok(_)))
        {
            return input.follow_ups.quiet(panel, theme);
        }
        panel
    }

    fn button(&self, id: &'static str, label: String, theme: &Theme) -> Stateful<Div> {
        let ring = spaceport_widgets::focus::ring(theme);
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Button)
            .aria_label(label.clone())
            .tab_index(0)
            .focus_visible(move |s| s.shadow(ring.clone()))
            .cursor_pointer()
            .rounded(px(corners::CONTROL))
            .px(px(10.))
            .py(px(6.))
            .bg(rgb(theme.primary_wash()))
            .hover(|s| s.bg(rgb(theme.active)))
            .child(label)
    }
}

pub(super) fn is_result(view: &SpaceportWindow, token: &Rc<()>) -> bool {
    selected(view).is_some_and(|p| Rc::ptr_eq(&p.token, token) && matches!(p.state, State::Done(_)))
}

fn selected(view: &SpaceportWindow) -> Option<&Panel> {
    view.briefing_surface
        .as_ref()?
        .workspace
        .as_ref()?
        .panel
        .as_ref()
}

pub(super) fn invalidate_stale(view: &mut SpaceportWindow) {
    let Some(panel) = selected(view) else {
        return;
    };
    if let Some(previous) = &panel.input
        && Input::read(view, &panel.screens).as_ref() != Some(previous)
    {
        let token = panel.token.clone();
        if let Some(panel) = current(view, &token) {
            *panel = Panel::ready(panel.focus.clone());
        }
    }
}

fn current<'a>(view: &'a mut SpaceportWindow, token: &Rc<()>) -> Option<&'a mut Panel> {
    view.briefing_surface
        .as_mut()?
        .workspace
        .as_mut()?
        .panel
        .as_mut()
        .filter(|p| Rc::ptr_eq(&p.token, token))
}

impl Scope {
    pub(super) fn summary_panel(
        &mut self,
        eligible: bool,
        theme: &Theme,
        cx: &mut Context<SpaceportWindow>,
    ) -> Option<Div> {
        if !eligible {
            self.panel = None;
            return None;
        }
        Some(
            self.panel
                .get_or_insert_with(|| Panel::ready(cx.focus_handle().tab_index(0).tab_stop(true)))
                .render(theme, cx),
        )
    }
}

#[cfg(feature = "integration-test")]
impl SpaceportWindow {
    pub(crate) fn attach_briefing_sample(&mut self, pane: &str, program: &str) -> Result<()> {
        use crate::chat::{Route, Source, Surface, Target};
        use spaceport_chat_protocol::{
            Entry, EntryId, EntryKind, Question, QuestionId, SessionInfo, Transcript,
        };
        self.config.features.acp_chats = true;
        self.endpoints[0].connection.target = ConnectTarget::Local;
        self.live.local_daemon_peer = true;
        let mut transcript = Transcript::new("Claude");
        transcript.session = Some(SessionInfo {
            id: "fixture-session".into(),
            cwd: None,
            title: None,
        });
        transcript.entries = vec![
            Entry {
                id: EntryId(1),
                kind: EntryKind::User {
                    text: "Check the preview before release.".into(),
                    files: 0,
                },
            },
            Entry {
                id: EntryId(2),
                kind: EntryKind::Agent {
                    text: "Smoke checks passed. I haven't tested the updater.".into(),
                },
            },
        ];
        transcript.questions.push(Question {
            call_id: None,
            fields: vec![],
            id: QuestionId(1),
            message: "Should I test the updater before release?".into(),
        });
        self.chats.preview(
            Target {
                pane_id: pane.into(),
                route: Route::Local,
                source: Source::Program(program.parse()?),
                surface: Surface::Herdr,
            },
            transcript,
        )?;
        Ok(())
    }

    pub(crate) fn request_summary_for_capture(&mut self, cx: &mut Context<Self>) -> Result<()> {
        let Some(panel) = self
            .briefing_surface
            .as_mut()
            .and_then(|s| s.workspace.as_mut())
            .and_then(|s| s.panel.as_mut())
        else {
            anyhow::bail!("expected the workspace to offer a summary");
        };
        let token = panel.token.clone();
        Panel::activate(self, &token, cx);
        Ok(())
    }

    pub(crate) fn summary_for_capture(&self) -> Result<bool> {
        match self
            .briefing_surface
            .as_ref()
            .and_then(|s| s.workspace.as_ref())
            .and_then(|s| s.panel.as_ref())
            .map(|p| &p.state)
        {
            Some(State::Running { .. }) => Ok(false),
            Some(State::Done(Ok(text))) => {
                anyhow::ensure!(
                    reports_preview(text),
                    "expected the preview result and updater caveat in the brief"
                );
                Ok(true)
            }
            Some(State::Done(Err(error))) => anyhow::bail!("model failed: {error}"),
            _ => anyhow::bail!("missing or unsupported headline"),
        }
    }
}

#[cfg(feature = "integration-test")]
fn reports_preview(text: &str) -> bool {
    let prose = text.to_ascii_lowercase();
    let has = |subject: &str, words: &[&str]| {
        prose.split(['.', '!', '?']).any(|sentence| {
            sentence.contains(subject) && words.iter().any(|word| sentence.contains(word))
        })
    };
    has("smoke", &["passed", "successful"])
        && has(
            "updater",
            &[
                "not test",
                "n't test",
                "not been test",
                "untested",
                "not completed",
                "pending",
                "still needs",
            ],
        )
        && !prose.contains("— “")
        && !prose.contains("fixture-session")
}

#[cfg(test)]
mod tests;
