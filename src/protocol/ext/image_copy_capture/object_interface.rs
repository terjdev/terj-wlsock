//! Identifies Image copy capture interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtImageCopyCaptureManagerV1,
    ExtImageCopyCaptureSessionV1,
    ExtImageCopyCaptureFrameV1,
    ExtImageCopyCaptureCursorSessionV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtImageCopyCaptureManagerV1 => EXT_IMAGE_COPY_CAPTURE_MANAGER_V1_NAME,
            Self::ExtImageCopyCaptureSessionV1 => EXT_IMAGE_COPY_CAPTURE_SESSION_V1_NAME,
            Self::ExtImageCopyCaptureFrameV1 => EXT_IMAGE_COPY_CAPTURE_FRAME_V1_NAME,
            Self::ExtImageCopyCaptureCursorSessionV1 => {
                EXT_IMAGE_COPY_CAPTURE_CURSOR_SESSION_V1_NAME
            }
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtImageCopyCaptureManagerV1 => EXT_IMAGE_COPY_CAPTURE_MANAGER_V1_MAX_VERSION,
            Self::ExtImageCopyCaptureSessionV1 => EXT_IMAGE_COPY_CAPTURE_SESSION_V1_MAX_VERSION,
            Self::ExtImageCopyCaptureFrameV1 => EXT_IMAGE_COPY_CAPTURE_FRAME_V1_MAX_VERSION,
            Self::ExtImageCopyCaptureCursorSessionV1 => {
                EXT_IMAGE_COPY_CAPTURE_CURSOR_SESSION_V1_MAX_VERSION
            }
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_IMAGE_COPY_CAPTURE_MANAGER_V1_NAME => Self::ExtImageCopyCaptureManagerV1,
            EXT_IMAGE_COPY_CAPTURE_SESSION_V1_NAME => Self::ExtImageCopyCaptureSessionV1,
            EXT_IMAGE_COPY_CAPTURE_FRAME_V1_NAME => Self::ExtImageCopyCaptureFrameV1,
            EXT_IMAGE_COPY_CAPTURE_CURSOR_SESSION_V1_NAME => {
                Self::ExtImageCopyCaptureCursorSessionV1
            }
            _ => return None,
        };
        Some(interface)
    }
}
