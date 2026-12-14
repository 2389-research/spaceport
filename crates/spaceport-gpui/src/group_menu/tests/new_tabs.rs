use super::*;
use crate::browser::WebUrl;

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector}"));
    cx.simulate_click(bounds.center(), Modifiers::none());
    draw(cx);
}

fn first_group(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> GroupId {
    groups(view, cx)[0]
}

/// Workspace `w0` listening on every interface and on loopback alone.
fn seed_ports(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    seed(
        view,
        cx,
        "L 1 *:3000 node\nL 1 127.0.0.1:5173 vite\nE 1 w0\n",
    );
}

fn seed(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, scan: &str) {
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.listening_ports.seed(
                spaceport_remote::Host::Local,
                crate::listening_ports::parse(scan).unwrap(),
            );
            cx.notify();
        })
    });
    draw(cx);
}

#[gpui::test]
fn plus_opens_a_terminal_tab_in_the_group_that_asked(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::SplitEditor, window, cx)
        })
    });
    draw(cx);
    let right = view.read_with(cx, |view, _| view.group_slots()[1].id);
    click(cx, "g1-new-tab");
    view.read_with(cx, |view, _| {
        // No menu: the tab is asked for at once, for the right group.
        assert!(view.menu.page.is_none());
        assert_eq!(view.expected_new_tab_group(), Some(right));
    });
}

#[gpui::test]
fn listening_ports_follow_the_tab_kinds(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    seed_ports(&view, cx);
    click(cx, "tab-actions");
    let group = first_group(&view, cx);
    let ports: Vec<_> = actions(&view, cx, group)
        .into_iter()
        .filter_map(|action| match action {
            Action::Port { link, process, .. } => Some((link.label(), process)),
            _ => None,
        })
        .collect();
    assert_eq!(
        ports,
        [
            ("localhost:3000".to_owned(), "node".to_owned()),
            ("localhost:5173".to_owned(), "vite".to_owned()),
        ]
    );
    let first = cx.debug_bounds("group-menu-Port3000").unwrap();
    let split = cx.debug_bounds("group-menu-Split").unwrap();
    assert!(split.top() > first.bottom());
    // Hidden ports are not offered either.
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| view.update(cx, |view, _| view.config.show_listening_ports = false));
    assert_eq!(without_chat(actions(&view, cx, group)), [Action::Split]);
}

#[gpui::test]
fn a_native_tab_keeps_port_actions_in_the_group_menu(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_native_tab(window, cx)));
    draw(cx);
    assert!(cx.debug_bounds("devices-tab").is_some());
    assert!(cx.debug_bounds("browser-placeholder").is_none());
    seed_ports(&view, cx);
    click(cx, "tab-actions");
    assert!(cx.debug_bounds("group-menu-Port5173").is_some());
    click(cx, "group-menu-Port3000");
    assert_eq!(cx.opened_url().as_deref(), Some("http://localhost:3000/"));
    assert!(cx.debug_bounds("devices-tab").is_some());
    assert!(cx.debug_bounds("browser-placeholder").is_none());
}

#[test]
fn a_port_link_names_where_it_opens() {
    let page = Link::Page(WebUrl::try_from("http://localhost:5173/").unwrap());
    assert_eq!(page.label(), "localhost:5173");
    // The whole value stays in the row; only the selector is short.
    let action = Action::Port {
        number: 5173,
        process: "vite".into(),
        link: page,
    };
    assert_eq!(action.selector(), "group-menu-Port5173");
}

#[gpui::test]
fn a_long_process_name_leaves_the_port_address_readable(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    // The scan keeps at most 32 characters of a process name.
    let name = "w".repeat(32);
    seed(&view, cx, &format!("L 1 127.0.0.1:5173 {name}\nE 1 w0\n"));
    click(cx, "tab-actions");
    let panel = cx.debug_bounds("menu-panel").unwrap();
    let row = cx.debug_bounds("group-menu-Port5173").unwrap();
    let address = cx.debug_bounds("group-menu-Port5173-label").unwrap();
    let process = cx.debug_bounds("group-menu-Port5173-detail").unwrap();
    assert!(process.size.width <= px(PROCESS_WIDTH), "{process:?}");
    assert!(address.right() <= process.left(), "{address:?} {process:?}");
    assert!(row.right() <= panel.right(), "{row:?} {panel:?}");
    // The address keeps most of the row rather than being squeezed out.
    assert!(address.size.width >= px(100.), "{address:?}");
}

#[gpui::test]
fn the_keyboard_scrolls_a_long_menu_to_the_selected_row(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let scan: String = (3000..3040)
        .map(|port| format!("L 1 127.0.0.1:{port} node\n"))
        .chain(["E 1 w0\n".to_owned()])
        .collect();
    // A short window, which the listed ports outgrow.
    cx.simulate_resize(size(px(1200.), px(500.)));
    seed(&view, cx, &scan);
    click(cx, "tab-actions");
    let panel = cx.debug_bounds("menu-panel").unwrap();
    // Split Right starts out of view.
    let split = cx.debug_bounds("group-menu-Split").unwrap();
    assert!(split.bottom() > panel.bottom(), "{split:?} {panel:?}");

    // Up wraps to the last row, which scrolls into the panel.
    cx.simulate_keystrokes("up");
    draw(cx);
    let split = cx.debug_bounds("group-menu-Split").unwrap();
    assert!(
        split.top() >= panel.top() && split.bottom() <= panel.bottom(),
        "{split:?} {panel:?}"
    );

    // Down wraps back to the first, which scrolls back up to it.
    cx.simulate_keystrokes("down");
    draw(cx);
    let first = cx.debug_bounds("group-menu-Port3000").unwrap();
    assert!(first.top() >= panel.top(), "{first:?} {panel:?}");
}

#[test]
fn the_listening_heading_shifts_the_rows_after_it() {
    let port = Action::Port {
        number: 3000,
        process: "node".into(),
        link: Link::Page(WebUrl::try_from("http://localhost:3000/").unwrap()),
    };
    let actions = [port, Action::Split];
    assert_eq!(child_index(&actions, 0), 1);
    assert_eq!(child_index(&actions, 1), 2);
    assert_eq!(child_index(&actions[..1], 0), 1);
}
