//! Identifies Xdg toplevel drag interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XdgToplevelDragManagerV1,
    XdgToplevelDragV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XdgToplevelDragManagerV1 => XDG_TOPLEVEL_DRAG_MANAGER_V1_NAME,
            Self::XdgToplevelDragV1 => XDG_TOPLEVEL_DRAG_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgToplevelDragManagerV1 => XDG_TOPLEVEL_DRAG_MANAGER_V1_MAX_VERSION,
            Self::XdgToplevelDragV1 => XDG_TOPLEVEL_DRAG_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XDG_TOPLEVEL_DRAG_MANAGER_V1_NAME => Self::XdgToplevelDragManagerV1,
            XDG_TOPLEVEL_DRAG_V1_NAME => Self::XdgToplevelDragV1,
            _ => return None,
        };
        Some(interface)
    }
}
