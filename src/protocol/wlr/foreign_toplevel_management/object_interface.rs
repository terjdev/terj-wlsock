//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrForeignToplevelManagerV1,
    ZwlrForeignToplevelHandleV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrForeignToplevelManagerV1 => "zwlr_foreign_toplevel_manager_v1",
            Self::ZwlrForeignToplevelHandleV1 => "zwlr_foreign_toplevel_handle_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrForeignToplevelManagerV1 => 3,
            Self::ZwlrForeignToplevelHandleV1 => 3,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_foreign_toplevel_manager_v1" => Self::ZwlrForeignToplevelManagerV1,
            "zwlr_foreign_toplevel_handle_v1" => Self::ZwlrForeignToplevelHandleV1,
            _ => return None,
        };
        Some(interface)
    }
}
