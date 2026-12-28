use super::*;
use crate::close_modal::stop::{after_arrow, after_tab};
use gpui::accesskit::Live;

#[::std::prelude::v1::test]
fn tab_walks_through_the_checkbox_and_back() {
    let mut stop = CloseStop::Cancel;
    stop = after_tab(stop, true, true);
    assert_eq!(stop, CloseStop::OnlyWhenBusy);
    stop = after_tab(stop, true, true);
    assert_eq!(stop, CloseStop::Confirm);
    stop = after_tab(stop, true, true);
    assert_eq!(stop, CloseStop::Cancel);
    stop = after_tab(stop, true, false);
    assert_eq!(stop, CloseStop::Confirm);
    stop = after_tab(stop, true, false);
    assert_eq!(stop, CloseStop::OnlyWhenBusy);
    stop = after_tab(stop, true, false);
    assert_eq!(stop, CloseStop::Cancel);
}

#[::std::prelude::v1::test]
fn without_the_checkbox_tab_moves_between_the_buttons() {
    assert_eq!(
        after_tab(CloseStop::Cancel, false, true),
        CloseStop::Confirm
    );
    assert_eq!(
        after_tab(CloseStop::Confirm, false, true),
        CloseStop::Cancel
    );
    assert_eq!(
        after_tab(CloseStop::Confirm, false, false),
        CloseStop::Cancel
    );
    assert_eq!(
        after_tab(CloseStop::OnlyWhenBusy, false, true),
        CloseStop::Confirm,
        "a checkbox stop left over once the box is gone returns to a button"
    );
}

#[::std::prelude::v1::test]
fn arrows_stay_on_the_two_buttons() {
    assert_eq!(after_arrow(CloseStop::Cancel, false), CloseStop::Confirm);
    assert_eq!(after_arrow(CloseStop::Cancel, true), CloseStop::Confirm);
    assert_eq!(after_arrow(CloseStop::Confirm, true), CloseStop::Cancel);
    assert_eq!(after_arrow(CloseStop::Confirm, false), CloseStop::Cancel);
    assert_eq!(
        after_arrow(CloseStop::OnlyWhenBusy, true),
        CloseStop::Cancel
    );
    assert_eq!(
        after_arrow(CloseStop::OnlyWhenBusy, false),
        CloseStop::Confirm
    );
}

#[::std::prelude::v1::test]
fn only_warnings_that_differ_from_the_opening_warning_are_live() {
    let shown = ShownWarning::AtOpen(Some("Working".into()));
    assert_eq!(shown.live("Working"), Live::Off);
    assert_eq!(shown.live("Needs attention"), Live::Polite);
    assert_eq!(ShownWarning::AtOpen(None).live("Working"), Live::Polite);
    assert_eq!(ShownWarning::Unrecorded.live("Working"), Live::Off);
}
