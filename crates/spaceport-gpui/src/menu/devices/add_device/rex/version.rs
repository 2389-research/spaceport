// ABOUTME: Name the Rex server version a saved device's row answered with.
// ABOUTME: Mark a version nobody checked without changing the row's state or order.
use super::*;
use spaceport_control_protocol::protocol::rex::TESTED_SERVER_VERSIONS;

/// The most characters of a reported version the row draws. The peer sends
/// this text, so it is cut rather than laid out at whatever length it names.
const VERSION_CHARS: usize = 32;

impl SpaceportWindow {
    /// The detail line under a saved device's address: the version and api
    /// revision its verified roster reported, and the mark `rex doctor` gives
    /// a version nobody has checked. A device the window holds no roster for
    /// draws no line, so a row that shows nothing still shows nothing.
    pub(in crate::menu::devices) fn render_rex_version(
        &self,
        index: usize,
        target: &str,
        cx: &App,
    ) -> Option<Div> {
        let facts = &Monitor::find(Some(target), cx)?.observation.as_ref()?.facts;
        // The peer's own text: bounded and without control characters, and no
        // line at all when nothing of a version survives that.
        let version = crate::notifications::safe_text(&facts.rex_version, VERSION_CHARS);
        if version.is_empty() {
            return None;
        }
        let revision = facts.api_revision;
        Some(
            div()
                .debug_selector(move || format!("rex-device-version-{index}"))
                .flex()
                .items_center()
                .gap(px(4.))
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_color(rgb(self.theme.muted))
                        .text_size(px(self.config.ui.size * 0.85))
                        .child(fl!(
                            "add-device-rex-version",
                            version = version.as_str(),
                            revision = revision
                        )),
                )
                .when(
                    !TESTED_SERVER_VERSIONS.contains(&version.as_str()),
                    |line| line.child(self.untested_badge(index, revision)),
                ),
        )
    }

    /// The one mark an untested version carries: the word `rex doctor` prints,
    /// and the sentence it means on hover and to a screen reader. It is a
    /// label, never a button: nothing here takes focus, a key or a click, so
    /// the device still connects exactly as a tested one does.
    fn untested_badge(&self, index: usize, revision: u32) -> Stateful<Div> {
        let note = SharedString::from(fl!("add-device-rex-untested-note", revision = revision));
        let warn = crate::menu::warn(&self.theme);
        let foreground = self.theme.foreground;
        let surface = self.theme.surface;
        div()
            .id(("rex-device-untested", index))
            .debug_selector(move || format!("rex-device-untested-{index}"))
            .role(Role::Label)
            .aria_value(note.clone())
            .flex_none()
            .px(px(5.))
            .rounded(px(crate::config::corners::SMALL))
            .bg(rgb(crate::config::mix(self.theme.background, warn, 18)))
            .text_color(rgb(warn))
            .text_size(px(self.config.ui.size * 0.75))
            .tooltip(move |_, cx| {
                cx.new(|_| crate::hint::Hint {
                    text: note.clone(),
                    foreground,
                    surface,
                })
                .into()
            })
            .child(fl!("add-device-rex-untested"))
    }
}
