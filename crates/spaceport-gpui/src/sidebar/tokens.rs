//! The daemon's configured sidebar tokens, under the path the app's layouts
//! have always named them by. Reading the config's tokens into the rows a
//! layout paints lives in `spaceport-sidebar`; the app words each status,
//! which is the one thing here that needs the catalog.

pub(super) use spaceport_sidebar::tokens::{ResolvedToken, SpaceContext, agent_rows, space_rows};
pub(super) use spaceport_sidebar::tokens::{TextRole, TokenKind};

fn is_status(token: &ResolvedToken) -> bool {
    matches!(token.kind, TokenKind::Text(_, TextRole::Status))
}

/// Built-in rows always have a slot. Custom rows can omit `state_text`,
/// including through a token rule, or repeat it without repeating the age.
pub(super) fn has_age_slot(lines: &[Vec<ResolvedToken>]) -> bool {
    lines.is_empty() || lines.iter().flatten().any(is_status)
}

/// An Idle heading supplies the generic word. A status-only template keeps a
/// line for the badge, or its word if hiding it would leave the row blank.
pub(super) fn omit_idle_status(lines: &mut Vec<Vec<ResolvedToken>>, has_badge: bool) {
    if lines.is_empty() || (!has_badge && lines.iter().flatten().all(is_status)) {
        return;
    }
    for line in lines.iter_mut() {
        line.retain(|token| !is_status(token));
    }
    lines.retain(|line| !line.is_empty());
    if lines.is_empty() {
        lines.push(Vec::new());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
