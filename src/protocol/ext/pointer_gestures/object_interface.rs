//! Defines interface types for this protocol.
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
            Self::ZwpPointerGesturesV1 => "zwp_pointer_gestures_v1",
            Self::ZwpPointerGestureSwipeV1 => "zwp_pointer_gesture_swipe_v1",
            Self::ZwpPointerGesturePinchV1 => "zwp_pointer_gesture_pinch_v1",
            Self::ZwpPointerGestureHoldV1 => "zwp_pointer_gesture_hold_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpPointerGesturesV1 => 3,
            Self::ZwpPointerGestureSwipeV1 => 3,
            Self::ZwpPointerGesturePinchV1 => 3,
            Self::ZwpPointerGestureHoldV1 => 3,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_pointer_gestures_v1" => Self::ZwpPointerGesturesV1,
            "zwp_pointer_gesture_swipe_v1" => Self::ZwpPointerGestureSwipeV1,
            "zwp_pointer_gesture_pinch_v1" => Self::ZwpPointerGesturePinchV1,
            "zwp_pointer_gesture_hold_v1" => Self::ZwpPointerGestureHoldV1,
            _ => return None,
        };
        Some(interface)
    }
}
