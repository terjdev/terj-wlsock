//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxFractionalScaleManagerV2,
    XxFractionalScaleV2,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxFractionalScaleManagerV2 => "xx_fractional_scale_manager_v2",
            Self::XxFractionalScaleV2 => "xx_fractional_scale_v2",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxFractionalScaleManagerV2 => 1,
            Self::XxFractionalScaleV2 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_fractional_scale_manager_v2" => Self::XxFractionalScaleManagerV2,
            "xx_fractional_scale_v2" => Self::XxFractionalScaleV2,
            _ => return None,
        };
        Some(interface)
    }
}
