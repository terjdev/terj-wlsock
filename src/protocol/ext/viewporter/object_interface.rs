//! Defines Viewporter object interface types.

use super::constants::*;

/// Identifies a client object interface independently of its version.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    /// Object of interface `wp_viewporter`; maximum supported version: 1.
    WpViewporter,
    /// Object of interface `wp_viewport`; maximum supported version: 1.
    WpViewport,
}
impl ObjectInteface {
    /// Returns the interface name defined in XML.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpViewport => WP_VIEWPORT_NAME,
            Self::WpViewporter => WP_VIEWPORTER_NAME,
        }
    }
    /// Returns the highest supported version of this interface.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpViewport => WP_VIEWPORT_MAX_VERSION,
            Self::WpViewporter => WP_VIEWPORTER_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_VIEWPORT_NAME => Self::WpViewport,
            WP_VIEWPORTER_NAME => Self::WpViewporter,
            _ => return None,
        };
        Some(interface)
    }
}
