//! `spaceport wait tab-closed ID` is about the tab being gone, so an ID the
//! app never gave out is already closed and its wait is met at once
//! (CLI-078).
use super::*;
use crate::browser::TabId;

/// The app tab `ID` in `store`, which the wait names by the number the app
/// gave it.
fn open_tab(view: &gpui::Entity<crate::SpaceportWindow>, cx: &mut App) -> TabId {
    let scope = crate::browser::scope(&view.read(cx).endpoints[0]);
    Store::update(cx, |store| store.open(scope, "w0", None, None)).unwrap()
}

/// The wait the app resolves for `spaceport wait tab-closed ID`.
fn tab_closed(id: u64, cx: &mut App) -> WaitFor {
    WaitFor::resolve(Condition::TabClosed { id }, &Caller::default(), cx).unwrap()
}

#[gpui::test]
fn a_tab_the_app_never_opened_is_already_closed(cx: &mut gpui::TestAppContext) {
    let (view, cx) = window(cx);
    // A store with tabs in it, so the answer is about this ID rather than
    // the app having no tabs at all.
    cx.cx.update(|cx| open_tab(&view, cx));
    let never = cx.cx.update(|cx| tab_closed(4096, cx));
    // Nothing in the app can close an ID it never gave out, so the wait is
    // met as asked instead of holding the caller for the whole timeout.
    cx.cx.update(|cx| assert!(never.met(cx)));
}

#[gpui::test]
fn a_tab_closed_wait_is_unmet_until_its_tab_is_gone(cx: &mut gpui::TestAppContext) {
    let (view, cx) = window(cx);
    let id = cx.cx.update(|cx| open_tab(&view, cx));
    let target = cx.cx.update(|cx| tab_closed(id.into(), cx));
    cx.cx
        .update(|cx| assert!(!target.met(cx), "the tab is still there"));
    cx.cx.update(|cx| {
        let closed = Store::update(cx, |store| store.close(id));
        assert!(closed.is_some(), "the tab was there to close");
    });
    cx.cx.update(|cx| assert!(target.met(cx)));
}
