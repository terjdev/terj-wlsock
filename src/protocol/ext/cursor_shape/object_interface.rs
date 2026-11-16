//! Identifies Cursor shape interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpCursorShapeManagerV1,
    WpCursorShapeDeviceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpCursorShapeManagerV1 => WP_CURSOR_SHAPE_MANAGER_V1_NAME,
            Self::WpCursorShapeDeviceV1 => WP_CURSOR_SHAPE_DEVICE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpCursorShapeManagerV1 => WP_CURSOR_SHAPE_MANAGER_V1_MAX_VERSION,
            Self::WpCursorShapeDeviceV1 => WP_CURSOR_SHAPE_DEVICE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_CURSOR_SHAPE_MANAGER_V1_NAME => Self::WpCursorShapeManagerV1,
            WP_CURSOR_SHAPE_DEVICE_V1_NAME => Self::WpCursorShapeDeviceV1,
            _ => return None,
        };
        Some(interface)
    }
}
