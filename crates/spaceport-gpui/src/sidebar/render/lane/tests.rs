use super::*;
use crate::config::Config;

#[::std::prelude::v1::test]
fn a_lane_clamps_between_the_quiet_room_and_one_row_each() {
    let config = Config::default();
    let look = super::super::super::layout::for_config(&config, 1.);
    let font = &config.sidebar;
    let line = line_height(font);
    let heading = line + 2. * look.density.header_padding();
    let footer = line + 2. * look.density.footer_padding();
    let row = look.row_height(line);
    let panel = 480.;
    // Two headings, the spaces footer, the split edge, and one row in each
    // section: the tallest lane that still leaves the lists something to show.
    let ceiling = panel - GRIP - 2. * heading - footer - 2. * row;
    assert!(ceiling < MAX, "this panel binds before the cap: {ceiling}");
    assert!((clamped(160., panel, font, look) - 160.).abs() < 0.01);
    assert!((clamped(ceiling, panel, font, look) - ceiling).abs() < 0.01);
    assert!((clamped(ceiling + 100., panel, font, look) - ceiling).abs() < 0.01);
    assert_eq!(clamped(10., panel, font, look), MIN);
    assert_eq!(clamped(-40., panel, font, look), MIN);
    // However tall the panel, or before it is measured, the lane has its cap.
    assert_eq!(clamped(5000., 2000., font, look), MAX);
    assert_eq!(clamped(5000., f32::INFINITY, font, look), MAX);
    assert_eq!(clamped(1., f32::INFINITY, font, look), MIN);
}
