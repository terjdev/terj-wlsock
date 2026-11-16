//! Identifies Foreign toplevel list interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtForeignToplevelListV1,
    ExtForeignToplevelHandleV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtForeignToplevelListV1 => "ext_foreign_toplevel_list_v1",
            Self::ExtForeignToplevelHandleV1 => "ext_foreign_toplevel_handle_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtForeignToplevelListV1 => 1,
            Self::ExtForeignToplevelHandleV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_foreign_toplevel_list_v1" => Self::ExtForeignToplevelListV1,
            "ext_foreign_toplevel_handle_v1" => Self::ExtForeignToplevelHandleV1,
            _ => return None,
        };
        Some(interface)
    }
}
