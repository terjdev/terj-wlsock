//! Identifies Xwayland shell interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XwaylandShellV1,
    XwaylandSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XwaylandShellV1 => XWAYLAND_SHELL_V1_NAME,
            Self::XwaylandSurfaceV1 => XWAYLAND_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XwaylandShellV1 => XWAYLAND_SHELL_V1_MAX_VERSION,
            Self::XwaylandSurfaceV1 => XWAYLAND_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XWAYLAND_SHELL_V1_NAME => Self::XwaylandShellV1,
            XWAYLAND_SURFACE_V1_NAME => Self::XwaylandSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
