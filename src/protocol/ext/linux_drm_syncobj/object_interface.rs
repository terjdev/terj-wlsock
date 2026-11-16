//! Identifies Linux drm syncobj interface types.

use super::constants::*;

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
            Self::WpLinuxDrmSyncobjManagerV1 => WP_LINUX_DRM_SYNCOBJ_MANAGER_V1_NAME,
            Self::WpLinuxDrmSyncobjTimelineV1 => WP_LINUX_DRM_SYNCOBJ_TIMELINE_V1_NAME,
            Self::WpLinuxDrmSyncobjSurfaceV1 => WP_LINUX_DRM_SYNCOBJ_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpLinuxDrmSyncobjManagerV1 => WP_LINUX_DRM_SYNCOBJ_MANAGER_V1_MAX_VERSION,
            Self::WpLinuxDrmSyncobjTimelineV1 => WP_LINUX_DRM_SYNCOBJ_TIMELINE_V1_MAX_VERSION,
            Self::WpLinuxDrmSyncobjSurfaceV1 => WP_LINUX_DRM_SYNCOBJ_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_LINUX_DRM_SYNCOBJ_MANAGER_V1_NAME => Self::WpLinuxDrmSyncobjManagerV1,
            WP_LINUX_DRM_SYNCOBJ_TIMELINE_V1_NAME => Self::WpLinuxDrmSyncobjTimelineV1,
            WP_LINUX_DRM_SYNCOBJ_SURFACE_V1_NAME => Self::WpLinuxDrmSyncobjSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
