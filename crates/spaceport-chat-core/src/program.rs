// ABOUTME: Resolve the remote chat helper across installations and app bundles.
// ABOUTME: Discovery and attachment must run the same helper on an SSH host.
/// Folders a remote `sheprd-acp` is looked for in before the remote `PATH`,
/// which a noninteractive SSH shell often leaves short. `~/.herdr/bin` is
/// where `cargo install --root ~/.herdr` puts it. A Mac may have it inside the
/// app bundle, which never joins `PATH`. Older supported bundle names remain discoverable.
const REMOTE_PROGRAM_DIRS: &[&str] = &[
    "$HOME/.herdr/bin",
    "$HOME/.cargo/bin",
    "$HOME/.local/bin",
    "$HOME/Applications/Spaceport.app/Contents/MacOS", // i18n: data
    "$HOME/Applications/Herdr.app/Contents/MacOS",     // i18n: data
    "$HOME/Applications/Sheprd.app/Contents/MacOS",    // i18n: data
    "/Applications/Spaceport.app/Contents/MacOS",      // i18n: data
    "/Applications/Herdr.app/Contents/MacOS",          // i18n: data
    "/Applications/Sheprd.app/Contents/MacOS",         // i18n: data
];

/// The remote `/bin/sh` script that runs the first `sheprd-acp` found with
/// `args`, or says where it looked and exits 127. `args` must be
/// shell-safe; the script has no single quotes, so it may be wrapped in them.
pub fn remote_program_script(args: &str) -> String {
    let candidates: String = ["sheprd-acp", "herdr-acp"]
        .into_iter()
        .flat_map(|program| {
            REMOTE_PROGRAM_DIRS
                .iter()
                .map(move |dir| format!("\"{dir}/{program}\" "))
                .chain(std::iter::once(format!("\"$(command -v {program})\" ")))
        })
        .collect();
    format!(
        // i18n: data
        "for p in {candidates}; do [ -x \"$p\" ] && exec \"$p\" {args}; done; \
         echo \"sheprd-acp is not installed here: install it in ~/.herdr/bin\" >&2; exit 127"
    )
}
