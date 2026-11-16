//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpPointerConstraintsV1,
    ZwpLockedPointerV1,
    ZwpConfinedPointerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpPointerConstraintsV1 => ZWP_POINTER_CONSTRAINTS_V1_NAME,
            Self::ZwpLockedPointerV1 => ZWP_LOCKED_POINTER_V1_NAME,
            Self::ZwpConfinedPointerV1 => ZWP_CONFINED_POINTER_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpPointerConstraintsV1 => ZWP_POINTER_CONSTRAINTS_V1_MAX_VERSION,
            Self::ZwpLockedPointerV1 => ZWP_LOCKED_POINTER_V1_MAX_VERSION,
            Self::ZwpConfinedPointerV1 => ZWP_CONFINED_POINTER_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_POINTER_CONSTRAINTS_V1_NAME => Self::ZwpPointerConstraintsV1,
            ZWP_LOCKED_POINTER_V1_NAME => Self::ZwpLockedPointerV1,
            ZWP_CONFINED_POINTER_V1_NAME => Self::ZwpConfinedPointerV1,
            _ => return None,
        };
        Some(interface)
    }
}
