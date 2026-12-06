# AGENTS.md

Spaceport is a native Rust (GPUI) desktop client for the Herdr terminal
daemons. The workspace's crates live under `crates/`; `just crates` lists
what each one owns.

- Test one crate with `cargo test -p <crate>`.
- `just ci` runs every check: formatting, clippy with `-D warnings`, file
  size, sorted regions, crate conventions, and tests. Fix what it reports.
- Never modify Herdr itself.
