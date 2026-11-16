//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpLinuxExplicitSynchronizationV1,
    ZwpLinuxSurfaceSynchronizationV1,
    ZwpLinuxBufferReleaseV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpLinuxExplicitSynchronizationV1 => ZWP_LINUX_EXPLICIT_SYNCHRONIZATION_V1_NAME,
            Self::ZwpLinuxSurfaceSynchronizationV1 => ZWP_LINUX_SURFACE_SYNCHRONIZATION_V1_NAME,
            Self::ZwpLinuxBufferReleaseV1 => ZWP_LINUX_BUFFER_RELEASE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpLinuxExplicitSynchronizationV1 => {
                ZWP_LINUX_EXPLICIT_SYNCHRONIZATION_V1_MAX_VERSION
            }
            Self::ZwpLinuxSurfaceSynchronizationV1 => {
                ZWP_LINUX_SURFACE_SYNCHRONIZATION_V1_MAX_VERSION
            }
            Self::ZwpLinuxBufferReleaseV1 => ZWP_LINUX_BUFFER_RELEASE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_LINUX_EXPLICIT_SYNCHRONIZATION_V1_NAME => Self::ZwpLinuxExplicitSynchronizationV1,
            ZWP_LINUX_SURFACE_SYNCHRONIZATION_V1_NAME => Self::ZwpLinuxSurfaceSynchronizationV1,
            ZWP_LINUX_BUFFER_RELEASE_V1_NAME => Self::ZwpLinuxBufferReleaseV1,
            _ => return None,
        };
        Some(interface)
    }
}
