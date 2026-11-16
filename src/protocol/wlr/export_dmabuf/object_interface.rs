//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrExportDmabufManagerV1,
    ZwlrExportDmabufFrameV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrExportDmabufManagerV1 => ZWLR_EXPORT_DMABUF_MANAGER_V1_NAME,
            Self::ZwlrExportDmabufFrameV1 => ZWLR_EXPORT_DMABUF_FRAME_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrExportDmabufManagerV1 => ZWLR_EXPORT_DMABUF_MANAGER_V1_MAX_VERSION,
            Self::ZwlrExportDmabufFrameV1 => ZWLR_EXPORT_DMABUF_FRAME_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWLR_EXPORT_DMABUF_MANAGER_V1_NAME => Self::ZwlrExportDmabufManagerV1,
            ZWLR_EXPORT_DMABUF_FRAME_V1_NAME => Self::ZwlrExportDmabufFrameV1,
            _ => return None,
        };
        Some(interface)
    }
}
