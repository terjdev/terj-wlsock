//! Identifies Foreign toplevel list interface types.

use super::constants::*;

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
            Self::ExtForeignToplevelListV1 => EXT_FOREIGN_TOPLEVEL_LIST_V1_NAME,
            Self::ExtForeignToplevelHandleV1 => EXT_FOREIGN_TOPLEVEL_HANDLE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtForeignToplevelListV1 => EXT_FOREIGN_TOPLEVEL_LIST_V1_MAX_VERSION,
            Self::ExtForeignToplevelHandleV1 => EXT_FOREIGN_TOPLEVEL_HANDLE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_FOREIGN_TOPLEVEL_LIST_V1_NAME => Self::ExtForeignToplevelListV1,
            EXT_FOREIGN_TOPLEVEL_HANDLE_V1_NAME => Self::ExtForeignToplevelHandleV1,
            _ => return None,
        };
        Some(interface)
    }
}
