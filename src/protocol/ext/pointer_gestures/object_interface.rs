//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpPointerGesturesV1,
    ZwpPointerGestureSwipeV1,
    ZwpPointerGesturePinchV1,
    ZwpPointerGestureHoldV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpPointerGesturesV1 => ZWP_POINTER_GESTURES_V1_NAME,
            Self::ZwpPointerGestureSwipeV1 => ZWP_POINTER_GESTURE_SWIPE_V1_NAME,
            Self::ZwpPointerGesturePinchV1 => ZWP_POINTER_GESTURE_PINCH_V1_NAME,
            Self::ZwpPointerGestureHoldV1 => ZWP_POINTER_GESTURE_HOLD_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpPointerGesturesV1 => ZWP_POINTER_GESTURES_V1_MAX_VERSION,
            Self::ZwpPointerGestureSwipeV1 => ZWP_POINTER_GESTURE_SWIPE_V1_MAX_VERSION,
            Self::ZwpPointerGesturePinchV1 => ZWP_POINTER_GESTURE_PINCH_V1_MAX_VERSION,
            Self::ZwpPointerGestureHoldV1 => ZWP_POINTER_GESTURE_HOLD_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_POINTER_GESTURES_V1_NAME => Self::ZwpPointerGesturesV1,
            ZWP_POINTER_GESTURE_SWIPE_V1_NAME => Self::ZwpPointerGestureSwipeV1,
            ZWP_POINTER_GESTURE_PINCH_V1_NAME => Self::ZwpPointerGesturePinchV1,
            ZWP_POINTER_GESTURE_HOLD_V1_NAME => Self::ZwpPointerGestureHoldV1,
            _ => return None,
        };
        Some(interface)
    }
}
