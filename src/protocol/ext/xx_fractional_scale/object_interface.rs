//! Defines interface types for this protocol.
use super::constants::*;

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
            Self::XxFractionalScaleManagerV2 => XX_FRACTIONAL_SCALE_MANAGER_V2_NAME,
            Self::XxFractionalScaleV2 => XX_FRACTIONAL_SCALE_V2_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxFractionalScaleManagerV2 => XX_FRACTIONAL_SCALE_MANAGER_V2_MAX_VERSION,
            Self::XxFractionalScaleV2 => XX_FRACTIONAL_SCALE_V2_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_FRACTIONAL_SCALE_MANAGER_V2_NAME => Self::XxFractionalScaleManagerV2,
            XX_FRACTIONAL_SCALE_V2_NAME => Self::XxFractionalScaleV2,
            _ => return None,
        };
        Some(interface)
    }
}
