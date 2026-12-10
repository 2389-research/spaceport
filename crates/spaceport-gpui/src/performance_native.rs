//! AppKit adapter for GPUI 0.2.2's inaccessible dispatch_event return type.
#![allow(unsafe_code, unexpected_cfgs)]
use crate::native_geometry::{NSPoint, NSRect};
use anyhow::{Result, anyhow, bail};
use core_graphics::{
    event::{CGEvent, CGEventType, CGMouseButton, EventField},
    event_source::{CGEventSource, CGEventSourceStateID},
    geometry::CGPoint,
};
use foreign_types::ForeignType;
use objc::runtime::Object;
use objc::{class, msg_send, sel, sel_impl};

// Called on the application main thread, outside any GPUI App/Window borrow.
// Only the fixture's own content view receives events; nothing is posted globally.
pub fn dispatch(y: f64, scroll: Option<i32>) -> Result<()> {
    unsafe {
        let window = fixture_window()?;
        let view = gpui_view(window)?;
        let frame: NSRect = msg_send![view, frame];
        let height = frame.size.height;
        let number: isize = msg_send![window, windowNumber];
        let event: *mut Object = msg_send![class!(NSEvent), mouseEventWithType: 5_usize
            location: NSPoint::new(100., height - y) modifierFlags: 0_usize
            timestamp: 0_f64 windowNumber: number
            context: std::ptr::null_mut::<Object>() eventNumber: 0_isize
            clickCount: 0_isize pressure: 0_f32];
        if event.is_null() {
            bail!("cannot create native mouse event");
        }
        let _: () = msg_send![view, mouseMoved: event];
        if let Some(delta) = scroll {
            post_scroll(view, height, y, delta)?;
        }
        Ok(())
    }
}

/// The window AppKit titles `WINDOW_TITLE`, which the fixture opened.
///
/// # Safety
///
/// AppKit's window list is main-thread-only, and `dispatch` runs on that
/// thread.
unsafe fn fixture_window() -> Result<*mut Object> {
    unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let windows: *mut Object = msg_send![app, windows];
        let count: usize = msg_send![windows, count];
        for i in 0..count {
            let candidate: *mut Object = msg_send![windows, objectAtIndex: i];
            let title: *mut Object = msg_send![candidate, title];
            let text: *const std::ffi::c_char = msg_send![title, UTF8String];
            if !text.is_null()
                && std::ffi::CStr::from_ptr(text).to_bytes()
                    == crate::constants::WINDOW_TITLE.as_bytes()
            {
                return Ok(candidate);
            }
        }
        bail!("fixture window not found");
    }
}

/// The `GPUIView` in `window`'s content view, which receives the events.
///
/// # Safety
///
/// `window` must be the live main-thread fixture window, as `fixture_window`
/// returns it.
unsafe fn gpui_view(window: *mut Object) -> Result<*mut Object> {
    unsafe {
        let content: *mut Object = msg_send![window, contentView];
        let children: *mut Object = msg_send![content, subviews];
        let count: usize = msg_send![children, count];
        for i in 0..count {
            let candidate: *mut Object = msg_send![children, objectAtIndex: i];
            if (*candidate).class().name() == "GPUIView" {
                return Ok(candidate);
            }
        }
        bail!("GPUIView not found");
    }
}

/// Posts one continuous scroll-wheel event to `view`, `y` points into a view
/// `height` points tall.
///
/// # Safety
///
/// `view` must be the live main-thread fixture view, as `gpui_view` returns
/// it.
unsafe fn post_scroll(view: *mut Object, height: f64, y: f64, delta: i32) -> Result<()> {
    let source =
        CGEventSource::new(CGEventSourceStateID::Private).map_err(|()| anyhow!("event source"))?;
    unsafe {
        let screens: *mut Object = msg_send![class!(NSScreen), screens];
        let screen: *mut Object = msg_send![screens, objectAtIndex: 0_usize];
        let screen_frame: NSRect = msg_send![screen, frame];
        let event = CGEvent::new_mouse_event(
            source,
            CGEventType::MouseMoved,
            CGPoint::new(100., screen_frame.size.height - height + y),
            CGMouseButton::Left,
        )
        .map_err(|()| anyhow!("scroll event"))?;
        event.set_type(CGEventType::ScrollWheel);
        event.set_integer_value_field(EventField::SCROLL_WHEEL_EVENT_IS_CONTINUOUS, 1);
        event.set_integer_value_field(
            EventField::SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS_1,
            i64::from(delta),
        );
        // AppKit flips the unattached CGEvent's global Y about the primary screen;
        // compensate so GPUI receives the same local point as the mouse event.
        let native: *mut Object = msg_send![class!(NSEvent), eventWithCGEvent: event.as_ptr()];
        if native.is_null() {
            bail!("cannot create native scroll event");
        }
        let _: () = msg_send![view, scrollWheel: native];
    }
    Ok(())
}
