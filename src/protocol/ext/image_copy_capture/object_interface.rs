//! Identifies Image copy capture interface types.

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
            Self::ExtImageCopyCaptureManagerV1 => "ext_image_copy_capture_manager_v1",
            Self::ExtImageCopyCaptureSessionV1 => "ext_image_copy_capture_session_v1",
            Self::ExtImageCopyCaptureFrameV1 => "ext_image_copy_capture_frame_v1",
            Self::ExtImageCopyCaptureCursorSessionV1 => "ext_image_copy_capture_cursor_session_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtImageCopyCaptureManagerV1 => 1,
            Self::ExtImageCopyCaptureSessionV1 => 1,
            Self::ExtImageCopyCaptureFrameV1 => 1,
            Self::ExtImageCopyCaptureCursorSessionV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_image_copy_capture_manager_v1" => Self::ExtImageCopyCaptureManagerV1,
            "ext_image_copy_capture_session_v1" => Self::ExtImageCopyCaptureSessionV1,
            "ext_image_copy_capture_frame_v1" => Self::ExtImageCopyCaptureFrameV1,
            "ext_image_copy_capture_cursor_session_v1" => Self::ExtImageCopyCaptureCursorSessionV1,
            _ => return None,
        };
        Some(interface)
    }
}
