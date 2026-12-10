// ABOUTME: AppKit geometry the macOS fixtures hand to raw `msg_send!` calls.
// ABOUTME: Mirrors AppKit's structures so `objc` 0.2 can pass and return them.
//! The fixtures send and receive AppKit values with `objc` 0.2's `msg_send!`,
//! which moves them through that crate's `Encode` trait. `objc2`'s geometry
//! types encode for `objc2`'s trait, which the same message send cannot use,
//! so the fixtures carry these `repr(C)` mirrors of AppKit's structures.
#![allow(unsafe_code)] // 2026-12-09: `objc` 0.2's `Encode` is an unsafe trait; each impl states AppKit's layout.

use objc::{Encode, Encoding};

/// How AppKit measures a point. Every macOS target is 64-bit, so the
/// encodings below spell it `d`.
type CGFloat = f64;

/// A point in a view's coordinate space.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct NSPoint {
    pub(crate) x: CGFloat,
    pub(crate) y: CGFloat,
}

impl NSPoint {
    /// The point at `x`, `y`.
    pub(crate) fn new(x: CGFloat, y: CGFloat) -> Self {
        Self { x, y }
    }
}

// SAFETY: `NSPoint` is two `CGFloat`s, AppKit's `CGPoint`.
unsafe impl Encode for NSPoint {
    fn encode() -> Encoding {
        // SAFETY: the string is `CGPoint`'s encoding, and the layout above
        // matches it.
        unsafe { Encoding::from_str("{CGPoint=dd}") }
    }
}

/// A width and a height, in points.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct NSSize {
    pub(crate) width: CGFloat,
    pub(crate) height: CGFloat,
}

// SAFETY: `NSSize` is two `CGFloat`s, AppKit's `CGSize`.
unsafe impl Encode for NSSize {
    fn encode() -> Encoding {
        // SAFETY: the string is `CGSize`'s encoding, and the layout above
        // matches it.
        unsafe { Encoding::from_str("{CGSize=dd}") }
    }
}

/// A rectangle: where it starts and how far it reaches.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct NSRect {
    pub(crate) origin: NSPoint,
    pub(crate) size: NSSize,
}

// SAFETY: `NSRect` nests the two structures above, as AppKit's `CGRect` does.
unsafe impl Encode for NSRect {
    fn encode() -> Encoding {
        // SAFETY: the string is `CGRect`'s encoding, and the layout above
        // matches it.
        unsafe { Encoding::from_str("{CGRect={CGPoint=dd}{CGSize=dd}}") }
    }
}

#[cfg(test)]
mod tests;
