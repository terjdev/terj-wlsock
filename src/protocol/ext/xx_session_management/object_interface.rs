//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxSessionManagerV1,
    XxSessionV1,
    XxToplevelSessionV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxSessionManagerV1 => "xx_session_manager_v1",
            Self::XxSessionV1 => "xx_session_v1",
            Self::XxToplevelSessionV1 => "xx_toplevel_session_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxSessionManagerV1 => 1,
            Self::XxSessionV1 => 1,
            Self::XxToplevelSessionV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_session_manager_v1" => Self::XxSessionManagerV1,
            "xx_session_v1" => Self::XxSessionV1,
            "xx_toplevel_session_v1" => Self::XxToplevelSessionV1,
            _ => return None,
        };
        Some(interface)
    }
}
