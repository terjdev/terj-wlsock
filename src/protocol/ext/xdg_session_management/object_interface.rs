//! Identifies Xdg session management interface types.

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
            Self::XdgSessionManagerV1 => "xdg_session_manager_v1",
            Self::XdgSessionV1 => "xdg_session_v1",
            Self::XdgToplevelSessionV1 => "xdg_toplevel_session_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgSessionManagerV1 => 1,
            Self::XdgSessionV1 => 1,
            Self::XdgToplevelSessionV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xdg_session_manager_v1" => Self::XdgSessionManagerV1,
            "xdg_session_v1" => Self::XdgSessionV1,
            "xdg_toplevel_session_v1" => Self::XdgToplevelSessionV1,
            _ => return None,
        };
        Some(interface)
    }
}
