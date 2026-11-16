//! Identifies Session lock interface types.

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
            Self::ExtSessionLockManagerV1 => "ext_session_lock_manager_v1",
            Self::ExtSessionLockV1 => "ext_session_lock_v1",
            Self::ExtSessionLockSurfaceV1 => "ext_session_lock_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtSessionLockManagerV1 => 1,
            Self::ExtSessionLockV1 => 1,
            Self::ExtSessionLockSurfaceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_session_lock_manager_v1" => Self::ExtSessionLockManagerV1,
            "ext_session_lock_v1" => Self::ExtSessionLockV1,
            "ext_session_lock_surface_v1" => Self::ExtSessionLockSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
