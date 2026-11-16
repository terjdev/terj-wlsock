//! Defines interface types for this protocol.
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
            Self::ZwlrExportDmabufManagerV1 => "zwlr_export_dmabuf_manager_v1",
            Self::ZwlrExportDmabufFrameV1 => "zwlr_export_dmabuf_frame_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrExportDmabufManagerV1 => 1,
            Self::ZwlrExportDmabufFrameV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_export_dmabuf_manager_v1" => Self::ZwlrExportDmabufManagerV1,
            "zwlr_export_dmabuf_frame_v1" => Self::ZwlrExportDmabufFrameV1,
            _ => return None,
        };
        Some(interface)
    }
}
