// ABOUTME: A window and a store are alternate routes for a close, not two closes.
// ABOUTME: Exercises an ambiguous saved target without any daemon or live requests.
use super::*;

#[gpui::test]
fn a_window_close_never_consumes_a_second_tab_with_the_same_id(cx: &mut gpui::TestAppContext) {
    let (view, cx) = window(cx);
    let page = open(&view, cx, "w0", Some(Location::Devices));
    cx.cx.update(|cx| {
        let tab = cx.global::<Store>().get(page).unwrap().clone();
        Store::update(cx, |store| store.duplicate_tab_for_test(tab));
        assert!(matches!(
            close(&Caller::default(), page.into(), cx),
            Response::Done { .. }
        ));
        assert!(cx.global::<Store>().get(page).is_some());
    });
}
