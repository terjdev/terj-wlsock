//! Identifies Xwayland shell interface types.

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
            Self::XwaylandShellV1 => "xwayland_shell_v1",
            Self::XwaylandSurfaceV1 => "xwayland_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XwaylandShellV1 => 1,
            Self::XwaylandSurfaceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xwayland_shell_v1" => Self::XwaylandShellV1,
            "xwayland_surface_v1" => Self::XwaylandSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
