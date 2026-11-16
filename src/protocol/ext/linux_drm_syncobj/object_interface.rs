//! Identifies Linux drm syncobj interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpLinuxDrmSyncobjManagerV1,
    WpLinuxDrmSyncobjTimelineV1,
    WpLinuxDrmSyncobjSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpLinuxDrmSyncobjManagerV1 => "wp_linux_drm_syncobj_manager_v1",
            Self::WpLinuxDrmSyncobjTimelineV1 => "wp_linux_drm_syncobj_timeline_v1",
            Self::WpLinuxDrmSyncobjSurfaceV1 => "wp_linux_drm_syncobj_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpLinuxDrmSyncobjManagerV1 => 1,
            Self::WpLinuxDrmSyncobjTimelineV1 => 1,
            Self::WpLinuxDrmSyncobjSurfaceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_linux_drm_syncobj_manager_v1" => Self::WpLinuxDrmSyncobjManagerV1,
            "wp_linux_drm_syncobj_timeline_v1" => Self::WpLinuxDrmSyncobjTimelineV1,
            "wp_linux_drm_syncobj_surface_v1" => Self::WpLinuxDrmSyncobjSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
