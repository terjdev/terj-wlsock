//! Identifies WLR virtual pointer interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrVirtualPointerV1,
    ZwlrVirtualPointerManagerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrVirtualPointerV1 => "zwlr_virtual_pointer_v1",
            Self::ZwlrVirtualPointerManagerV1 => "zwlr_virtual_pointer_manager_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrVirtualPointerV1 => 2,
            Self::ZwlrVirtualPointerManagerV1 => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_virtual_pointer_v1" => Self::ZwlrVirtualPointerV1,
            "zwlr_virtual_pointer_manager_v1" => Self::ZwlrVirtualPointerManagerV1,
            _ => return None,
        };
        Some(interface)
    }
}
