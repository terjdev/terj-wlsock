//! Defines Viewporter object interface types.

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
            Self::WpViewport => "wp_viewport",
            Self::WpViewporter => "wp_viewporter",
        }
    }
    /// Returns the highest supported version of this interface.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpViewport => 1,
            Self::WpViewporter => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_viewport" => Self::WpViewport,
            "wp_viewporter" => Self::WpViewporter,
            _ => return None,
        };
        Some(interface)
    }
}
