//! Where the page sits and what may reach it: last under Appearance in the
//! section list, found by the search box by name, and named nowhere outside the
//! Settings window.
use core::prelude::v1::test;
use spaceport_settings::catalog;
use spaceport_settings::section::{Group, Section};
use std::path::{Path, PathBuf};

/// The page ends its group, so it is found only by digging into Settings.
#[test]
fn the_page_is_last_under_appearance() {
    assert_eq!(Section::SessionIdentity.group(), Some(Group::Appearance));
    let last = Section::ALL
        .iter()
        .rev()
        .find(|section| section.group() == Some(Group::Appearance))
        .copied();
    assert_eq!(last, Some(Section::SessionIdentity));
}

/// The search box finds the page and its rows by name, in this window's two
/// lookups.
#[test]
fn search_finds_the_page_and_its_rows_by_name() {
    let english = |id: &str| spaceport_i18n::english(id, &[]);
    let hits = catalog::search("session identity", english, english);
    assert!(!hits.is_empty(), "the page names itself");
    for index in &hits {
        assert_eq!(
            catalog::CATALOG[*index].section,
            Section::SessionIdentity,
            "{}",
            catalog::CATALOG[*index].id
        );
    }
    // A row is found by the words it shows, not only by its page's name.
    let treatment = catalog::search("stable treatments", english, english);
    assert!(
        treatment
            .iter()
            .any(|index| catalog::CATALOG[*index].id == catalog::IDENTITY_TREATMENT.id),
        "{treatment:?}"
    );
}

/// The six keys of `[session_identity]` are named in one place, so nothing
/// else in the app can write them or turn the feature on: no hint, dot, menu
/// entry, palette command or toolbar.
#[test]
fn nothing_outside_the_draft_names_the_feature_s_keys() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(crates) = manifest.parent() else {
        panic!("a crate sits in crates/");
    };
    let mut sources = Vec::new();
    rust_files(crates, &mut sources);
    assert!(sources.len() > 100, "the workspace's sources are read");
    // Only a quoted key counts: reading the table is `config.session_identity`,
    // while writing it names the dotted key, and a doc comment or an error's
    // text names one without writing it. A test's fixture is not the app.
    let prefix = concat!("\"session_identity", ".");
    let writers = sources
        .iter()
        .filter(|path| {
            std::fs::read_to_string(path).is_ok_and(|text| {
                text.lines().any(|line| {
                    let code = line.trim_start();
                    !code.starts_with("//") && !code.starts_with('#') && code.contains(prefix)
                })
            })
        })
        .map(|path| {
            // One spelling per source file on every platform.
            path.strip_prefix(crates)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect::<Vec<_>>();
    assert_eq!(
        writers,
        ["spaceport-settings/src/session_identity_draft.rs"],
        "the dotted keys are the draft's alone"
    );
}

/// Every Rust source under `dir` that is not a test, in a stable order.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths = entries
        .flatten()
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if path.is_dir() {
            if name != "target" && name != "tests" && !name.starts_with('.') {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") && name != "tests.rs"
        {
            out.push(path);
        }
    }
}
