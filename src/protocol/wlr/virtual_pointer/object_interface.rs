//! Identifies WLR virtual pointer interface types.

use super::constants::*;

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
            Self::ZwlrVirtualPointerV1 => ZWLR_VIRTUAL_POINTER_V1_NAME,
            Self::ZwlrVirtualPointerManagerV1 => ZWLR_VIRTUAL_POINTER_MANAGER_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrVirtualPointerV1 => ZWLR_VIRTUAL_POINTER_V1_MAX_VERSION,
            Self::ZwlrVirtualPointerManagerV1 => ZWLR_VIRTUAL_POINTER_MANAGER_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWLR_VIRTUAL_POINTER_V1_NAME => Self::ZwlrVirtualPointerV1,
            ZWLR_VIRTUAL_POINTER_MANAGER_V1_NAME => Self::ZwlrVirtualPointerManagerV1,
            _ => return None,
        };
        Some(interface)
    }
}
