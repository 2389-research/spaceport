// ABOUTME: Builds an agent's two sidebar lines from its terminal and endpoint.
// ABOUTME: Uses the same cleaned terminal title as mobile Home and the tab strip.
use spaceport_client::protocol::{ClientShellAgent, ClientShellSnapshot};
use spaceport_sidebar::tokens::{ResolvedToken, TextRole, TokenKind};

#[cfg(test)]
mod tests;

fn token(kind: TokenKind) -> ResolvedToken {
    ResolvedToken {
        kind,
        style: Default::default(),
    }
}

fn text(value: &str, role: TextRole) -> ResolvedToken {
    token(TokenKind::Text(value.to_owned().into(), role))
}

pub(in crate::sidebar) struct TerminalRow {
    tab_number: Option<String>,
    title: Option<String>,
    directory: Option<String>,
}

impl TerminalRow {
    pub(in crate::sidebar) fn from_snapshot(
        agent: &ClientShellAgent,
        snapshot: &ClientShellSnapshot,
        pane_name: Option<&str>,
    ) -> Option<Self> {
        let pane = snapshot.panes.iter().find(|p| p.pane_id == agent.pane_id);
        let title = spaceport_truncate::agent_terminal_title(agent);
        // Keep the workspace row while a partial snapshot lacks terminal metadata.
        if pane.is_none() && title.is_none() {
            return None;
        }
        let tab_number = snapshot
            .tabs
            .iter()
            .find(|tab| tab.workspace_id == agent.workspace_id && tab.tab_id == agent.tab_id)
            .map(|tab| format!("#{}", tab.number));
        let directory = pane
            .and_then(|p| {
                [p.foreground_cwd.as_deref(), p.cwd.as_deref()]
                    .into_iter()
                    .flatten()
                    .find(|path| !path.trim().is_empty())
            })
            .map(|path| {
                let leaf = path
                    .trim_end_matches(['/', '\\'])
                    .rsplit(['/', '\\'])
                    .next()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(path);
                spaceport_truncate::one_line(leaf, 64)
            });
        Some(Self {
            tab_number,
            title: title.or_else(|| pane_name.map(str::to_owned)),
            directory,
        })
    }

    pub(in crate::sidebar) fn lines(
        &self,
        app: &str,
        host: &str,
        status: Option<&str>,
    ) -> Vec<Vec<ResolvedToken>> {
        let title = self.title.as_deref().unwrap_or(app);
        let mut metadata = vec![text(app, TextRole::Agent)];
        if let Some(number) = &self.tab_number {
            metadata.push(text(number, TextRole::Secondary));
        }
        // An integration that writes the project into its title leaves the
        // folder token saying the same name a second time.
        if let Some(dir) = &self.directory
            && !title_names_folder(title, dir)
        {
            metadata.push(text(dir, TextRole::Directory));
        }
        metadata.push(text(host, TextRole::Secondary));
        if let Some(status) = status {
            metadata.push(text(status, TextRole::Status));
        }
        vec![
            vec![
                token(TokenKind::StateIcon),
                text(title, TextRole::Workspace),
            ],
            metadata,
        ]
    }

    pub(in crate::sidebar) fn spoken(&self, app: &str, host: &str, state: &str) -> String {
        crate::sidebar::accessibility::agent_name(
            app,
            self.title.as_deref(),
            state,
            Some((
                self.tab_number.as_deref().unwrap_or_default(),
                self.directory.as_deref(),
            )),
            Some(host),
        )
    }
}

/// Whether `title` already names `folder`, so row 2 need not repeat it: `π -
/// spaceport - spaceport` does, and `spaceports` is not the folder `spaceport`.
/// Both sides split into whole words and compare without case, so a folder with
/// hyphens of its own matches the run of words the title carries.
fn title_names_folder(title: &str, folder: &str) -> bool {
    let folder: Vec<String> = name_words(folder).map(str::to_lowercase).collect();
    if folder.is_empty() {
        return false;
    }
    let title: Vec<String> = name_words(title).map(str::to_lowercase).collect();
    title
        .windows(folder.len())
        .any(|run| run == folder.as_slice())
}

/// The runs of letters and digits in `value`, split at every other mark.
fn name_words(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}
