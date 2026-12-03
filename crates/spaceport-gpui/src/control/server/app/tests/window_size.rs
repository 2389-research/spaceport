use super::*;
use crate::control::protocol::app::Size;

/// A raw socket request is held to the bounds the CLI parses with, so a
/// caller that skips `spaceport window size` cannot resize past them.
#[gpui::test]
fn a_size_outside_the_cli_bounds_is_refused_as_invalid(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        for (width, height) in [(199, 600), (800, 149), (16_385, 600), (800, 16_385), (0, 0)] {
            let response = window(
                call(WindowOp::Size {
                    size: Some(Size { width, height }),
                }),
                cx,
            );
            assert_eq!(
                code(&response),
                Some(ErrorCode::InvalidRequest),
                "{width}x{height}"
            );
        }
        // In bounds, the request reaches window targeting.
        let fits = window(
            call(WindowOp::Size {
                size: Some(Size {
                    width: 200,
                    height: 16_384,
                }),
            }),
            cx,
        );
        assert_eq!(code(&fits), Some(ErrorCode::NoWindow));
    });
}
