//! Defines interface types for this protocol.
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
            Self::ZwpLinuxExplicitSynchronizationV1 => "zwp_linux_explicit_synchronization_v1",
            Self::ZwpLinuxSurfaceSynchronizationV1 => "zwp_linux_surface_synchronization_v1",
            Self::ZwpLinuxBufferReleaseV1 => "zwp_linux_buffer_release_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpLinuxExplicitSynchronizationV1 => 2,
            Self::ZwpLinuxSurfaceSynchronizationV1 => 2,
            Self::ZwpLinuxBufferReleaseV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_linux_explicit_synchronization_v1" => Self::ZwpLinuxExplicitSynchronizationV1,
            "zwp_linux_surface_synchronization_v1" => Self::ZwpLinuxSurfaceSynchronizationV1,
            "zwp_linux_buffer_release_v1" => Self::ZwpLinuxBufferReleaseV1,
            _ => return None,
        };
        Some(interface)
    }
}
