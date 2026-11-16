//! Identifies Image capture source interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtImageCaptureSourceV1,
    ExtOutputImageCaptureSourceManagerV1,
    ExtForeignToplevelImageCaptureSourceManagerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtImageCaptureSourceV1 => "ext_image_capture_source_v1",
            Self::ExtOutputImageCaptureSourceManagerV1 => {
                "ext_output_image_capture_source_manager_v1"
            }
            Self::ExtForeignToplevelImageCaptureSourceManagerV1 => {
                "ext_foreign_toplevel_image_capture_source_manager_v1"
            }
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtImageCaptureSourceV1 => 1,
            Self::ExtOutputImageCaptureSourceManagerV1 => 1,
            Self::ExtForeignToplevelImageCaptureSourceManagerV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_image_capture_source_v1" => Self::ExtImageCaptureSourceV1,
            "ext_output_image_capture_source_manager_v1" => {
                Self::ExtOutputImageCaptureSourceManagerV1
            }
            "ext_foreign_toplevel_image_capture_source_manager_v1" => {
                Self::ExtForeignToplevelImageCaptureSourceManagerV1
            }
            _ => return None,
        };
        Some(interface)
    }
}
