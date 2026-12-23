//! Named Rex workspace presets: a versioned, private file of project launches.
//!
//! A preset binds a saved device, a project directory, an agent, its argument
//! boundaries, environment references and a split layout. Saving checks the
//! shape of every field; preview resolves the device against the saved catalog,
//! asks this machine what it holds at the directory and the agent, and marks
//! each step this client can create today. Rex revision 31 creates one default
//! shell, so a preset that asks for more is saved and refused at the preview
//! instead of silently launching something smaller, and a launch sends that one
//! creation through the operation ledger.

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod error;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod launch;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod local;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod model;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod store;

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use error::{Error, Problem};
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use launch::message as launch_message;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use local::{Local, Located, Machine};
#[cfg(test)]
pub(crate) use model::PlanStep;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use model::{DeviceRef, Direction, Layout, MAX_PRESETS, Preset, Preview, SCHEMA};
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use store::{add, edit, load, remove, resolve};

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;
