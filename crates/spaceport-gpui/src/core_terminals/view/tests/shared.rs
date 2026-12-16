// ABOUTME: Check shared terminals at a fixed window size across remote resizes.
// ABOUTME: Distinguish pixel hover events from ordinary cell motion.
use super::*;
use spaceport_backend::{ClientMousePosition, FrameData, SurfaceUpdate};
use std::sync::Arc;

fn grid(width: u16, height: u16) -> Arc<FrameData> {
    Arc::new(FrameData {
        width,
        height,
        cells: vec![],
        graphics: vec![],
        hyperlinks: vec![],
        cursor: None,
    })
}

#[gpui::test]
fn remote_grid_drift_rechecks_visible_size(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |host, _, cx| {
        let (link, queue) = Link::test_queue(6);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                host.core_look(),
                host.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, _| {
            pane.shared_grid = Some((14., host.terminal_theme().clone()));
            pane.look.cell_width = 10.;
            pane.look.cell_height = 20.;
            let bounds = Bounds::new(Point::default(), size(px(400.), px(240.)));
            pane.screen.frame = Some(grid(40, 12));
            pane.fit(bounds);
            assert!(queue.try_recv().is_err());
            pane.screen.frame = Some(grid(80, 24));
            pane.fit(bounds);
            let Ok(Command::Resize(wanted)) = queue.try_recv() else {
                panic!("missing size request")
            };
            assert_eq!((wanted.cols(), wanted.rows()), (40, 12));
            pane.fit(bounds);
            assert!(queue.try_recv().is_err());

            // The first fit was refused. Even an expired timer must wait for its receipt.
            pane.fit_retry = Some(std::time::Instant::now());
            assert!(!pane.recheck_grid());
            pane.link.mailbox.finish_writes(1);
            assert!(pane.recheck_grid());
            pane.fit(bounds);
            assert_eq!(queue.try_recv(), Ok(Command::Resize(wanted)));
            pane.link.mailbox.finish_writes(1);
            assert!(!pane.recheck_grid());

            // Ownership changed without any local layout change.
            pane.screen.frame = Some(grid(40, 12));
            pane.fit(bounds);
            assert!(pane.fit_retry.is_none());
            assert!(queue.try_recv().is_err());
        });
    })
    .unwrap();
}

#[gpui::test]
fn pixel_hover_reports_motion_inside_one_cell(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |host, window, cx| {
        let (link, queue) = Link::test_queue(6);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                host.core_look(),
                host.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, cx| {
            pane.shared_grid = Some((14., host.terminal_theme().clone()));
            pane.look.cell_width = 10.;
            pane.look.cell_height = 20.;
            pane.screen.frame = Some(grid(40, 12));
            pane.screen.mouse_reporting = true;
            pane.bounds = Some(Bounds::new(Point::default(), size(px(400.), px(240.))));
            for graphics in [false, true] {
                if graphics {
                    pane.screen.apply(SurfaceUpdate::Graphics {
                        width: 400,
                        height: 240,
                        rgba: vec![255; 400 * 240 * 4],
                    });
                }
                for x in [12., 14., 14.] {
                    pane.mouse_move(
                        &gpui::MouseMoveEvent {
                            position: gpui::point(px(x), px(30.)),
                            ..Default::default()
                        },
                        window,
                        cx,
                    );
                }
                let positions = queue
                    .try_iter()
                    .map(|event| {
                        let Command::Input(ClientPaneInputEvent::Mouse { position, .. }) = event
                        else {
                            panic!("expected mouse movement")
                        };
                        position
                    })
                    .collect::<Vec<_>>();
                if graphics {
                    assert_eq!(
                        positions,
                        [12, 14].map(|x| ClientMousePosition::Pixels {
                            x,
                            y: 30,
                            column: 1,
                            row: 1
                        })
                    );
                } else {
                    assert_eq!(positions, [ClientMousePosition::Cell { column: 1, row: 1 }]);
                }
            }
        });
    })
    .unwrap();
}
