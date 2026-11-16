//! Identifies Xdg session management interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XdgSessionManagerV1,
    XdgSessionV1,
    XdgToplevelSessionV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XdgSessionManagerV1 => XDG_SESSION_MANAGER_V1_NAME,
            Self::XdgSessionV1 => XDG_SESSION_V1_NAME,
            Self::XdgToplevelSessionV1 => XDG_TOPLEVEL_SESSION_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgSessionManagerV1 => XDG_SESSION_MANAGER_V1_MAX_VERSION,
            Self::XdgSessionV1 => XDG_SESSION_V1_MAX_VERSION,
            Self::XdgToplevelSessionV1 => XDG_TOPLEVEL_SESSION_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XDG_SESSION_MANAGER_V1_NAME => Self::XdgSessionManagerV1,
            XDG_SESSION_V1_NAME => Self::XdgSessionV1,
            XDG_TOPLEVEL_SESSION_V1_NAME => Self::XdgToplevelSessionV1,
            _ => return None,
        };
        Some(interface)
    }
}
