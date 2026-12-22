//! The category list starts with General on its own, then runs group by
//! group, each group's pages together and the groups in their own order, so a
//! new section has one obvious place to go: the end of its group.

use crate::section::{Group, Section};

#[test]
fn sections_run_group_by_group_after_ungrouped_general() {
    // General leads the list outside every group, as the catch-all people
    // look in when they do not know where a setting lives.
    assert_eq!(Section::ALL.first(), Some(&Section::General));
    assert_eq!(Section::General.group(), None);
    assert_eq!(Section::General.nav_item(), 0);
    let groups: Vec<_> = Section::ALL.iter().map(|section| section.group()).collect();
    let mut grouped = groups.clone();
    grouped.sort_by_key(|group| {
        group.map(|group| Group::ALL.iter().position(|candidate| *candidate == group))
    });
    assert_eq!(groups, grouped);
}

#[test]
fn a_page_s_nav_index_counts_its_group_s_label_before_it() {
    // The section list's children are the ungrouped pages, then each group's
    // label followed by its pages.
    assert_eq!(Section::Theme.nav_item(), 2, "after General and its group");
    assert_eq!(Section::Configuration.nav_item(), Section::ALL.len() + 3);
}

#[test]
fn sharing_sits_under_connect_after_integrations() {
    assert_eq!(Section::Sharing.group(), Some(Group::Connect));
    let position = |section| {
        Section::ALL
            .iter()
            .position(|candidate| *candidate == section)
    };
    assert!(position(Section::Integrations) < position(Section::Sharing));
    assert!(position(Section::Sharing) < position(Section::Configuration));
}
