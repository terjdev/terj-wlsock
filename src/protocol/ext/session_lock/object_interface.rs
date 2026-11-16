//! Identifies Session lock interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtSessionLockManagerV1,
    ExtSessionLockV1,
    ExtSessionLockSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtSessionLockManagerV1 => EXT_SESSION_LOCK_MANAGER_V1_NAME,
            Self::ExtSessionLockV1 => EXT_SESSION_LOCK_V1_NAME,
            Self::ExtSessionLockSurfaceV1 => EXT_SESSION_LOCK_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtSessionLockManagerV1 => EXT_SESSION_LOCK_MANAGER_V1_MAX_VERSION,
            Self::ExtSessionLockV1 => EXT_SESSION_LOCK_V1_MAX_VERSION,
            Self::ExtSessionLockSurfaceV1 => EXT_SESSION_LOCK_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_SESSION_LOCK_MANAGER_V1_NAME => Self::ExtSessionLockManagerV1,
            EXT_SESSION_LOCK_V1_NAME => Self::ExtSessionLockV1,
            EXT_SESSION_LOCK_SURFACE_V1_NAME => Self::ExtSessionLockSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
