//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxImageCaptureColorManagerV1,
    XxImageCaptureSourceColorsV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxImageCaptureColorManagerV1 => "xx_image_capture_color_manager_v1",
            Self::XxImageCaptureSourceColorsV1 => "xx_image_capture_source_colors_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxImageCaptureColorManagerV1 => 1,
            Self::XxImageCaptureSourceColorsV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_image_capture_color_manager_v1" => Self::XxImageCaptureColorManagerV1,
            "xx_image_capture_source_colors_v1" => Self::XxImageCaptureSourceColorsV1,
            _ => return None,
        };
        Some(interface)
    }
}
