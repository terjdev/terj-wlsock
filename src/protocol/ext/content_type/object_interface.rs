//! Identifies Content type interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpContentTypeManagerV1,
    WpContentTypeV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpContentTypeManagerV1 => WP_CONTENT_TYPE_MANAGER_V1_NAME,
            Self::WpContentTypeV1 => WP_CONTENT_TYPE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpContentTypeManagerV1 => WP_CONTENT_TYPE_MANAGER_V1_MAX_VERSION,
            Self::WpContentTypeV1 => WP_CONTENT_TYPE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_CONTENT_TYPE_MANAGER_V1_NAME => Self::WpContentTypeManagerV1,
            WP_CONTENT_TYPE_V1_NAME => Self::WpContentTypeV1,
            _ => return None,
        };
        Some(interface)
    }
}
