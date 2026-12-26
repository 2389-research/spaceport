// ABOUTME: List what this client can do with one saved Rex device now, and why it refuses the rest.
// ABOUTME: Draw the doctor's own abilities in the device's own panel, asking the device nothing.
use super::*;
use crate::rex::{abilities, doctor};

impl SpaceportWindow {
    /// The abilities of the saved device at `target`: the actions this client
    /// offers now and, for each proof the device has not given, the actions
    /// it refuses and why. It reads the same call `rex doctor` reports, so the
    /// panel and the command cannot disagree, and it is drawn from the
    /// device's channels rather than stored.
    pub(in crate::menu::devices) fn render_rex_abilities(
        &self,
        target: &str,
        cx: &App,
    ) -> Stateful<Div> {
        let lines = abilities::lines(&doctor::abilities_of(Monitor::find(Some(target), cx), cx));
        let separator = fl!("rex-abilities-list");
        let mut block = div()
            .id("rex-abilities")
            .debug_selector(|| "rex-abilities".into())
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(self.config.ui.size * 0.75))
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("rex-abilities-heading")),
            );
        if !lines.can.is_empty() {
            block = block.child(
                div()
                    .debug_selector(|| "rex-abilities-can".into())
                    .text_color(rgb(self.theme.muted))
                    .child(fl!(
                        "rex-abilities-can",
                        actions = lines.can.join(&separator)
                    )),
            );
        }
        // A refusal is worth a reader's eye, so it is not the muted colour the
        // device's own detail takes.
        let warning = rgb(crate::menu::warn(&self.theme));
        for (line, refused) in lines.refused.into_iter().enumerate() {
            block = block.child(
                div()
                    .debug_selector(move || format!("rex-abilities-refused-{line}"))
                    .text_color(warning)
                    .child(refused),
            );
        }
        block
    }
}
