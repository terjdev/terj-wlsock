//! Defines interface types for this protocol.
use super::constants::*;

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
            Self::XxImageCaptureColorManagerV1 => XX_IMAGE_CAPTURE_COLOR_MANAGER_V1_NAME,
            Self::XxImageCaptureSourceColorsV1 => XX_IMAGE_CAPTURE_SOURCE_COLORS_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxImageCaptureColorManagerV1 => XX_IMAGE_CAPTURE_COLOR_MANAGER_V1_MAX_VERSION,
            Self::XxImageCaptureSourceColorsV1 => XX_IMAGE_CAPTURE_SOURCE_COLORS_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_IMAGE_CAPTURE_COLOR_MANAGER_V1_NAME => Self::XxImageCaptureColorManagerV1,
            XX_IMAGE_CAPTURE_SOURCE_COLORS_V1_NAME => Self::XxImageCaptureSourceColorsV1,
            _ => return None,
        };
        Some(interface)
    }
}
