//! Identifies Color representation interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpColorRepresentationManagerV1,
    WpColorRepresentationSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpColorRepresentationManagerV1 => WP_COLOR_REPRESENTATION_MANAGER_V1_NAME,
            Self::WpColorRepresentationSurfaceV1 => WP_COLOR_REPRESENTATION_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpColorRepresentationManagerV1 => WP_COLOR_REPRESENTATION_MANAGER_V1_MAX_VERSION,
            Self::WpColorRepresentationSurfaceV1 => WP_COLOR_REPRESENTATION_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_COLOR_REPRESENTATION_MANAGER_V1_NAME => Self::WpColorRepresentationManagerV1,
            WP_COLOR_REPRESENTATION_SURFACE_V1_NAME => Self::WpColorRepresentationSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
