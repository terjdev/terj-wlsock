//! Identifies Content type interface types.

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
            Self::WpContentTypeManagerV1 => "wp_content_type_manager_v1",
            Self::WpContentTypeV1 => "wp_content_type_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpContentTypeManagerV1 => 1,
            Self::WpContentTypeV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_content_type_manager_v1" => Self::WpContentTypeManagerV1,
            "wp_content_type_v1" => Self::WpContentTypeV1,
            _ => return None,
        };
        Some(interface)
    }
}
