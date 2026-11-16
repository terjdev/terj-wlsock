//! Identifies Xdg toplevel drag interface types.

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
            Self::XdgToplevelDragManagerV1 => "xdg_toplevel_drag_manager_v1",
            Self::XdgToplevelDragV1 => "xdg_toplevel_drag_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgToplevelDragManagerV1 => 1,
            Self::XdgToplevelDragV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xdg_toplevel_drag_manager_v1" => Self::XdgToplevelDragManagerV1,
            "xdg_toplevel_drag_v1" => Self::XdgToplevelDragV1,
            _ => return None,
        };
        Some(interface)
    }
}
