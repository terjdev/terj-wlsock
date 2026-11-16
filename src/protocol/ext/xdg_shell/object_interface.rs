//! Identifies XDG shell interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XdgWmBase,
    XdgPositioner,
    XdgSurface,
    XdgToplevel,
    XdgPopup,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XdgWmBase => XDG_WM_BASE_NAME,
            Self::XdgPositioner => XDG_POSITIONER_NAME,
            Self::XdgSurface => XDG_SURFACE_NAME,
            Self::XdgToplevel => XDG_TOPLEVEL_NAME,
            Self::XdgPopup => XDG_POPUP_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgWmBase => XDG_WM_BASE_MAX_VERSION,
            Self::XdgPositioner => XDG_POSITIONER_MAX_VERSION,
            Self::XdgSurface => XDG_SURFACE_MAX_VERSION,
            Self::XdgToplevel => XDG_TOPLEVEL_MAX_VERSION,
            Self::XdgPopup => XDG_POPUP_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XDG_WM_BASE_NAME => Self::XdgWmBase,
            XDG_POSITIONER_NAME => Self::XdgPositioner,
            XDG_SURFACE_NAME => Self::XdgSurface,
            XDG_TOPLEVEL_NAME => Self::XdgToplevel,
            XDG_POPUP_NAME => Self::XdgPopup,
            _ => return None,
        };
        Some(interface)
    }
}
