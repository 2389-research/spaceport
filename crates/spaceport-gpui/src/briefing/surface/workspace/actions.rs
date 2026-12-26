// ABOUTME: Keep verified requests separate from checks suggested by reviewed text.
// ABOUTME: Each button opens only the session that supplied the evidence.
use super::*;
use spaceport_client::briefing_attention::Attention;
use std::rc::Rc;

#[cfg(test)]
mod tests;

#[derive(Default, PartialEq, Eq)]
pub(super) struct FollowUps {
    requests: Vec<Jump>,
    suggestions: Vec<Jump>,
    quiet: usize,
}

#[derive(PartialEq, Eq)]
struct Jump {
    key: Key,
    pane: String,
    tab: usize,
    text: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Investigate,
    Review,
}

// A terminal is a snapshot. Its words can suggest an inspection, never a
// permission request. Prefer a recent result over an earlier failure.
fn hint(text: &str) -> Option<Step> {
    let lower = text.to_ascii_lowercase();
    let mut latest = true;
    for sentence in lower.split_inclusive(['.', '!', '?']).rev() {
        let line = sentence.trim();
        if latest
            && (line.ends_with('?')
                || line.contains("ready for review")
                || line.contains("awaiting approval"))
        {
            return Some(Step::Review);
        }
        latest = false;
        let words = line.trim_end_matches(['.', '!']);
        if words.contains("no longer blocked")
            || words.contains("rerun passed")
            || words.contains("reran successfully")
            || words.contains("retry succeeded")
        {
            return None;
        }
        if words == "0 failed"
            || words.ends_with(" 0 failed")
            || words.starts_with("no ")
            || words.contains(" not blocked")
        {
            continue;
        }
        if [
            " is blocked",
            " blocked by ",
            " blocked on ",
            " timed out",
            " failed to ",
            " failed because ",
        ]
        .iter()
        .any(|phrase| words.contains(phrase))
            || words.ends_with(" failed")
            || words.starts_with("blocked ")
            || words.starts_with("blocked:")
        {
            return Some(Step::Investigate);
        }
    }
    None
}

impl FollowUps {
    pub(super) fn observe(
        &mut self,
        task: &report::Task<'_>,
        tab: usize,
        title: &str,
        requests: &[String],
        excerpt: Option<&String>,
    ) {
        let jump = |text| Jump {
            key: task.entry.key().clone(),
            pane: task.pane.clone(),
            tab,
            text,
        };
        let status = task.entry.label();
        let evidence = excerpt.map_or(title, String::as_str);
        if !requests.is_empty() {
            self.requests.push(jump(requests.join("\n")));
        } else if status == Attention::Waiting {
            self.requests.push(jump(fl!(
                "briefing-action-waiting",
                text = evidence.to_owned()
            )));
        } else {
            let step = if status == Attention::Failed {
                Some(Step::Investigate)
            } else {
                excerpt.and_then(|s| hint(s))
            };
            match step {
                Some(Step::Investigate) => self.suggestions.push(jump(fl!(
                    "briefing-action-investigate",
                    text = evidence.to_owned()
                ))),
                Some(Step::Review) => self.suggestions.push(jump(fl!(
                    "briefing-action-review",
                    text = evidence.to_owned()
                ))),
                None if status == Attention::Working => self.quiet += 1,
                None => {}
            }
        }
    }

    pub(super) fn render(
        &self,
        mut panel: Div,
        token: &Rc<()>,
        theme: &Theme,
        cx: &mut Context<SpaceportWindow>,
    ) -> Div {
        for (items, id, title, color) in [
            (
                &self.requests,
                "briefing-requests",
                fl!("briefing-action-needed"),
                theme.palette[3],
            ),
            (
                &self.suggestions,
                "briefing-suggestions",
                fl!("briefing-action-suggested"),
                theme.palette[5],
            ),
        ] {
            if items.is_empty() {
                continue;
            }
            panel = panel.child(heading(id, title));
            for jump in items {
                panel = panel.child(jump.button(token.clone(), theme, theme.ink(color), cx));
            }
        }
        panel
    }

    pub(super) fn quiet(&self, panel: Div, theme: &Theme) -> Div {
        if self.quiet == 0 {
            return panel;
        }
        panel
            .child(heading("briefing-quiet", fl!("briefing-action-quiet")))
            .child(div().text_color(rgb(theme.subtext())).child(fl!(
                "briefing-action-uninterrupted",
                count = self.quiet as i64
            )))
    }
}

pub(super) fn heading(id: &'static str, title: String) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .mt(px(4.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

impl Jump {
    fn button(
        &self,
        token: Rc<()>,
        theme: &Theme,
        color: u32,
        cx: &mut Context<SpaceportWindow>,
    ) -> Stateful<Div> {
        let key = self.key.clone();
        let open = move |view: &mut SpaceportWindow,
                         window: &mut Window,
                         cx: &mut Context<SpaceportWindow>| {
            if !model::is_result(view, &token) {
                return;
            }
            model::invalidate_stale(view);
            if !model::is_result(view, &token) {
                if let Some(surface) = view.briefing_surface.as_mut() {
                    surface.notice = Some(Notice::Row(RowRefusal::Stale));
                }
                cx.notify();
                return;
            }
            let Some(scope) = view
                .briefing_surface
                .as_ref()
                .and_then(|s| s.workspace.as_ref())
            else {
                return;
            };
            let action = RowAction::new(
                scope.attachment.clone(),
                scope.owner.clone(),
                Selection::new(key.clone()),
            );
            view.open_briefing_row_terminal(action, window, cx);
        };
        let click = open.clone();
        let pane = self.pane.clone();
        let target = fl!(
            "briefing-action-open",
            tab = self.tab.to_string(),
            pane = spaceport_client::text::safe_text(&pane, 40)
        );
        let ring = spaceport_widgets::focus::ring(theme);
        div()
            .id(SharedString::from(format!("briefing-followup-{pane}")))
            .debug_selector(move || format!("briefing-followup-{pane}"))
            .role(Role::Button)
            .aria_label(format!("{} · {target}", self.text))
            .tab_index(0)
            .focus_visible(move |s| s.shadow(ring))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .min_w_0()
            .border_l_2()
            .border_color(rgb(color))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(corners::CONTROL))
            .bg(rgb(theme.surface))
            .hover(|r| r.bg(rgb(theme.active)))
            .cursor_pointer()
            .child(div().min_w_0().flex_auto().child(self.text.clone()))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(target))
            .aria_keyshortcuts(keys::OPEN_TERMINAL)
            .on_click(cx.listener(move |view, _, window, cx| click(view, window, cx)))
            .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                if keys::opens_terminal(&event.keystroke) {
                    cx.stop_propagation();
                    window.prevent_default();
                    if !event.is_held {
                        open(view, window, cx);
                    }
                }
            }))
    }
}
