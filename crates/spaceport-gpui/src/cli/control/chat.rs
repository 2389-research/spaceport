//! `chat`: the native views of `herdr-acp` chats over their panes.
use super::{Args, ChatOp, CliError, Switch, unknown};

pub(super) const CHAT_USAGE: &str = "spaceport chat [status]\n    The window's sheprd-acp chat panes on this machine or an SSH host: pane, agent, status,\n    and whether the native chat view or the terminal shows. Exits 4 when\n    there are none.\nspaceport chat show|hide|toggle [--pane ID]\n    Show the native chat view over the pane, or its terminal, for this\n    window. The pane is the caller's own, else the focused one. Exits 5 when\n    it runs no chat the window can show.\nspaceport chat stop|resume|clear-queue [--pane ID]\n    Act on a chat this window can show: stop ends the running turn and holds\n    its queued prompts, resume sends the oldest held prompt once the agent is\n    free, and clear-queue drops every queued prompt. Each sends the\n    program's own command, so a program older than this app refuses one\n    rather than ending the queue instead.\n    The pane is the caller's own, else the focused one. Exits 5 when it runs\n    no chat the window can show. The reply says what was asked; the program\n    answers later.\nspaceport chat new AGENT [--pane ID]\n    Open a tab running a sheprd-acp chat with AGENT (claude, codex, copilot,\n    gemini, opencode, or pi) in the workspace and folder of the pane, else the\n    caller's own. On an SSH host the tab runs that host's sheprd-acp, from\n    ~/.herdr/bin or PATH. With no Herdr pane to go by, a Herdr 2 tab in the\n    active group splits its pane in use with the chat instead. The chat view\n    attaches once the program starts.\n    Exits 8 when ACP chats are off in Settings, sheprd-acp is missing here,\n    or the agent is not installed there. Exits 1 when the host cannot be\n    reached.";

pub(super) fn chat(args: &mut Args) -> Result<ChatOp, CliError> {
    let Some(verb) = args.verb() else {
        return Ok(ChatOp::Status);
    };
    let switch = match verb.to_str() {
        Some("status" | "list") => return Ok(ChatOp::Status),
        Some("stop") => {
            return Ok(ChatOp::Stop {
                pane: args.text_option("--pane")?,
            });
        }
        Some("resume") => {
            return Ok(ChatOp::ResumeQueue {
                pane: args.text_option("--pane")?,
            });
        }
        Some("clear-queue") => {
            return Ok(ChatOp::ClearQueue {
                pane: args.text_option("--pane")?,
            });
        }
        Some("new") => {
            let pane = args.text_option("--pane")?;
            // The wire names the agent; only a built-in one's name is sent.
            let agent: spaceport_chat_protocol::Agent = args
                .required_text("an agent, such as claude")?
                .parse()
                .map_err(|_| CliError::InvalidValue("AGENT"))?;
            return Ok(ChatOp::New {
                agent: agent.name().to_owned(),
                pane,
            });
        }
        Some("show") => Switch::On,
        Some("hide") => Switch::Off,
        Some("toggle") => Switch::Toggle,
        _ => return Err(unknown("chat", verb)),
    };
    Ok(ChatOp::View {
        switch,
        pane: args.text_option("--pane")?,
    })
}
