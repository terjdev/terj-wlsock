//! Identifies Transient seat interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtTransientSeatManagerV1,
    ExtTransientSeatV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtTransientSeatManagerV1 => EXT_TRANSIENT_SEAT_MANAGER_V1_NAME,
            Self::ExtTransientSeatV1 => EXT_TRANSIENT_SEAT_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtTransientSeatManagerV1 => EXT_TRANSIENT_SEAT_MANAGER_V1_MAX_VERSION,
            Self::ExtTransientSeatV1 => EXT_TRANSIENT_SEAT_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_TRANSIENT_SEAT_MANAGER_V1_NAME => Self::ExtTransientSeatManagerV1,
            EXT_TRANSIENT_SEAT_V1_NAME => Self::ExtTransientSeatV1,
            _ => return None,
        };
        Some(interface)
    }
}
