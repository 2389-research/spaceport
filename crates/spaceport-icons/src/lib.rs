//! The artwork the app draws: each agent's mark, each status set and the UI
//! glyphs. [`direction`] also places rows and mirrors arrows for right-to-left
//! languages. The caller supplies the direction; this crate stores no locale.
//!
//! Every file is embedded at build time from `assets/icons` at the repository
//! root, so nothing is read from disk at run time and no asset has to be
//! installed beside the binary. `Icons` is the `gpui::AssetSource` the app
//! registers once, and it is also the only list of what can be drawn, so
//! loading and listing cannot drift.
//!
//! The About box's one still is embedded here too, for the same reason: [the
//! app serves every embedded image from this source](still).
//!
//! The crate holds artwork and the shapes that draw it (`icon`, and the tinted
//! `note`/`muted` marks with `spoken_muted`'s labelled wrapper). It holds no app
//! state, names no message, and leaves to the app which mark a row shows and
//! when.

mod brand;
pub mod direction;
mod icons;
mod still;

pub use icons::{
    AgentIcon, Icons, MUTED, STARRED, UNSTARRED, app_icon, icon, muted, note, spoken_muted,
    status_icon,
};
pub use still::ABOUT_STILL;
