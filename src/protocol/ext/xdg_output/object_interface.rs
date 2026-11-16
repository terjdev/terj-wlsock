//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZxdgOutputManagerV1,
    ZxdgOutputV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZxdgOutputManagerV1 => "zxdg_output_manager_v1",
            Self::ZxdgOutputV1 => "zxdg_output_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZxdgOutputManagerV1 => 3,
            Self::ZxdgOutputV1 => 3,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zxdg_output_manager_v1" => Self::ZxdgOutputManagerV1,
            "zxdg_output_v1" => Self::ZxdgOutputV1,
            _ => return None,
        };
        Some(interface)
    }
}
