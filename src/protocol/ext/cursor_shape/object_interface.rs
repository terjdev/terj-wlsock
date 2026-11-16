//! Identifies Cursor shape interface types.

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
            Self::WpCursorShapeManagerV1 => "wp_cursor_shape_manager_v1",
            Self::WpCursorShapeDeviceV1 => "wp_cursor_shape_device_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpCursorShapeManagerV1 => 2,
            Self::WpCursorShapeDeviceV1 => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_cursor_shape_manager_v1" => Self::WpCursorShapeManagerV1,
            "wp_cursor_shape_device_v1" => Self::WpCursorShapeDeviceV1,
            _ => return None,
        };
        Some(interface)
    }
}
