// ABOUTME: Check which terminals of a device a resume read names.
// ABOUTME: Prove the read covers the selected workspace, and never another one.
use super::*;

/// The read covers the selected workspace's terminals and nothing else: the
/// target the worker reads is the workspace the window draws.
#[gpui::test]
fn the_read_covers_the_selected_workspace_alone(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("-fixture".into());
        monitor.publish(spaces::workspace_sample());
        monitor.take_surface(surface());
        monitor.register(cx);
        let target = Monitor::current(cx)
            .resume_target()
            .unwrap_or_else(|| panic!("the drawn workspace is read"));
        assert_eq!(target.session_id.as_ref(), "s");
        assert_eq!(target.label, "FixtureAlpha");
        let ids: Vec<&str> = target
            .terminals
            .iter()
            .map(|terminal| terminal.block_id.as_ref())
            .collect();
        // Every terminal of the workspace, across its tabs: the fixture's
        // third block is a plugin and holds no program to resume.
        assert_eq!(ids, ["a", "b"]);
        // The second workspace is read only once this window selects it.
        assert!(Monitor::current_mut(cx).select(&("t".into(), "d".into()), surface()));
        let target = Monitor::current(cx)
            .resume_target()
            .unwrap_or_else(|| panic!("the selected workspace is read"));
        assert_eq!(target.session_id.as_ref(), "t");
        let ids: Vec<&str> = target
            .terminals
            .iter()
            .map(|terminal| terminal.block_id.as_ref())
            .collect();
        assert_eq!(ids, ["d"]);
        // A device that lost its connection has nothing to ask Rex for, and a
        // device no window draws reads nothing at all.
        Monitor::current_mut(cx).fail(Failure::Unreachable);
        assert!(Monitor::current(cx).resume_target().is_none());
        let mut unnoticed = Monitor::default();
        unnoticed.publish(spaces::workspace_sample());
        assert!(unnoticed.resume_target().is_none());
    });
}

/// A pane details page open on one window's workspace answers from that
/// workspace, even when another window of the device drew last: the page
/// never waits on a report for a workspace it does not list.
#[gpui::test]
fn an_open_pane_details_page_reads_its_own_workspace(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("-fixture".into());
        monitor.publish(spaces::workspace_sample());
        let first = surface();
        let second = gpui::WindowId::from(9);
        monitor.take_surface(first);
        monitor.take_surface(second);
        assert!(monitor.select(&("s".into(), "a".into()), first));
        assert!(monitor.select(&("t".into(), "d".into()), second));
        monitor.register(cx);
        // The second window drew last, so the device's own selection is its
        // workspace: the one the second window draws.
        let target = Monitor::current(cx)
            .resume_target()
            .unwrap_or_else(|| panic!("a drawn workspace is read"));
        assert_eq!(target.session_id.as_ref(), "t");
        // A page opened on the first window's workspace answers from it.
        Monitor::current_mut(cx).resume_page = Some("s".into());
        let target = Monitor::current(cx)
            .resume_target()
            .unwrap_or_else(|| panic!("the page's workspace is read"));
        assert_eq!(target.session_id.as_ref(), "s");
        let ids: Vec<&str> = target
            .terminals
            .iter()
            .map(|terminal| terminal.block_id.as_ref())
            .collect();
        assert_eq!(ids, ["a", "b"]);
        // A page naming a workspace no window draws leaves the windows' own
        // selection alone, and closing the page follows them again.
        Monitor::current_mut(cx).resume_page = Some("gone".into());
        let target = Monitor::current(cx)
            .resume_target()
            .unwrap_or_else(|| panic!("the drawn workspace is still read"));
        assert_eq!(target.session_id.as_ref(), "t");
        Monitor::current_mut(cx).resume_page = None;
        let target = Monitor::current(cx)
            .resume_target()
            .unwrap_or_else(|| panic!("the drawn workspace is read again"));
        assert_eq!(target.session_id.as_ref(), "t");
    });
}
