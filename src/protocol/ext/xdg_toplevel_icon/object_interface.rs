//! Identifies Xdg toplevel icon interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XdgToplevelIconManagerV1,
    XdgToplevelIconV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XdgToplevelIconManagerV1 => XDG_TOPLEVEL_ICON_MANAGER_V1_NAME,
            Self::XdgToplevelIconV1 => XDG_TOPLEVEL_ICON_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgToplevelIconManagerV1 => XDG_TOPLEVEL_ICON_MANAGER_V1_MAX_VERSION,
            Self::XdgToplevelIconV1 => XDG_TOPLEVEL_ICON_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XDG_TOPLEVEL_ICON_MANAGER_V1_NAME => Self::XdgToplevelIconManagerV1,
            XDG_TOPLEVEL_ICON_V1_NAME => Self::XdgToplevelIconV1,
            _ => return None,
        };
        Some(interface)
    }
}
