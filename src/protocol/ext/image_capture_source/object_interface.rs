//! Identifies Image capture source interface types.

use super::constants::*;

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
            Self::ExtImageCaptureSourceV1 => EXT_IMAGE_CAPTURE_SOURCE_V1_NAME,
            Self::ExtOutputImageCaptureSourceManagerV1 => {
                EXT_OUTPUT_IMAGE_CAPTURE_SOURCE_MANAGER_V1_NAME
            }
            Self::ExtForeignToplevelImageCaptureSourceManagerV1 => {
                EXT_FOREIGN_TOPLEVEL_IMAGE_CAPTURE_SOURCE_MANAGER_V1_NAME
            }
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtImageCaptureSourceV1 => EXT_IMAGE_CAPTURE_SOURCE_V1_FIXED_VERSION,
            Self::ExtOutputImageCaptureSourceManagerV1 => {
                EXT_OUTPUT_IMAGE_CAPTURE_SOURCE_MANAGER_V1_MAX_VERSION
            }
            Self::ExtForeignToplevelImageCaptureSourceManagerV1 => {
                EXT_FOREIGN_TOPLEVEL_IMAGE_CAPTURE_SOURCE_MANAGER_V1_MAX_VERSION
            }
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_IMAGE_CAPTURE_SOURCE_V1_NAME => Self::ExtImageCaptureSourceV1,
            EXT_OUTPUT_IMAGE_CAPTURE_SOURCE_MANAGER_V1_NAME => {
                Self::ExtOutputImageCaptureSourceManagerV1
            }
            EXT_FOREIGN_TOPLEVEL_IMAGE_CAPTURE_SOURCE_MANAGER_V1_NAME => {
                Self::ExtForeignToplevelImageCaptureSourceManagerV1
            }
            _ => return None,
        };
        Some(interface)
    }
}
