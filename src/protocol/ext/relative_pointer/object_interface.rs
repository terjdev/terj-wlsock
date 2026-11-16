//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpRelativePointerManagerV1,
    ZwpRelativePointerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpRelativePointerManagerV1 => "zwp_relative_pointer_manager_v1",
            Self::ZwpRelativePointerV1 => "zwp_relative_pointer_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpRelativePointerManagerV1 => 1,
            Self::ZwpRelativePointerV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_relative_pointer_manager_v1" => Self::ZwpRelativePointerManagerV1,
            "zwp_relative_pointer_v1" => Self::ZwpRelativePointerV1,
            _ => return None,
        };
        Some(interface)
    }
}
