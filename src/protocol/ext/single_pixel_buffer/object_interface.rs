//! Identifies Single pixel buffer interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpSinglePixelBufferManagerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpSinglePixelBufferManagerV1 => "wp_single_pixel_buffer_manager_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpSinglePixelBufferManagerV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_single_pixel_buffer_manager_v1" => Self::WpSinglePixelBufferManagerV1,
            _ => return None,
        };
        Some(interface)
    }
}
