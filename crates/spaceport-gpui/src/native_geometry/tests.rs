//! Pins the layout and encodings AppKit reads through the fixtures' messages.

use super::{NSPoint, NSRect, NSSize};
use objc::Encode;
use std::mem::{align_of, offset_of, size_of};

#[test]
fn geometry_matches_the_layout_and_encoding_appkit_sends() {
    let double = size_of::<f64>();
    assert_eq!(size_of::<NSPoint>(), 2 * double);
    assert_eq!(size_of::<NSSize>(), 2 * double);
    assert_eq!(size_of::<NSRect>(), 4 * double);
    assert_eq!(align_of::<NSRect>(), align_of::<f64>());
    assert_eq!(offset_of!(NSPoint, y), double);
    assert_eq!(offset_of!(NSSize, height), double);
    assert_eq!(offset_of!(NSRect, size), 2 * double);
    assert_eq!(NSPoint::encode().as_str(), "{CGPoint=dd}");
    assert_eq!(NSSize::encode().as_str(), "{CGSize=dd}");
    assert_eq!(
        NSRect::encode().as_str(),
        "{CGRect={CGPoint=dd}{CGSize=dd}}"
    );
}
