// ABOUTME: Registers Core terminal presentation and worker tests.
// ABOUTME: Shares the isolated scripted Core fixture across lifecycle tests.
mod chats;
#[cfg(unix)]
mod cmd_w_ask;
#[cfg(unix)]
mod ending;
#[cfg(unix)]
mod fallback_loss;
mod fallback_reuse;
mod focus;
mod folder;
mod keys;
mod menus;
#[cfg(unix)]
mod move_to_group;
mod move_to_tab;
#[cfg(unix)]
mod new_terminal_machine;
#[cfg(unix)]
mod pane_end;
mod pane_owner;
mod pane_processes;
mod pane_swap;
mod panes;
mod paste;
#[cfg(unix)]
mod program_end;
mod restart;
mod saved_state;
mod screen;
#[cfg(unix)]
pub(crate) mod scripted_core;
mod selection;
mod shortcuts;
mod sidebar_ports;
mod spawn_identity;
mod spawn_queue;
#[cfg(unix)]
mod tab_close;
mod tab_close_ask;
mod worker;
