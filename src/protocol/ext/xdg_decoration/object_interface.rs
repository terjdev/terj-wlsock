//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZxdgDecorationManagerV1,
    ZxdgToplevelDecorationV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZxdgDecorationManagerV1 => "zxdg_decoration_manager_v1",
            Self::ZxdgToplevelDecorationV1 => "zxdg_toplevel_decoration_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZxdgDecorationManagerV1 => 2,
            Self::ZxdgToplevelDecorationV1 => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zxdg_decoration_manager_v1" => Self::ZxdgDecorationManagerV1,
            "zxdg_toplevel_decoration_v1" => Self::ZxdgToplevelDecorationV1,
            _ => return None,
        };
        Some(interface)
    }
}
