//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxCutoutsManagerV1,
    XxCutoutsV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxCutoutsManagerV1 => XX_CUTOUTS_MANAGER_V1_NAME,
            Self::XxCutoutsV1 => XX_CUTOUTS_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxCutoutsManagerV1 => XX_CUTOUTS_MANAGER_V1_MAX_VERSION,
            Self::XxCutoutsV1 => XX_CUTOUTS_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_CUTOUTS_MANAGER_V1_NAME => Self::XxCutoutsManagerV1,
            XX_CUTOUTS_V1_NAME => Self::XxCutoutsV1,
            _ => return None,
        };
        Some(interface)
    }
}
