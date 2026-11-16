//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxZoneManagerV1,
    XxZoneItemV1,
    XxZoneV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxZoneManagerV1 => XX_ZONE_MANAGER_V1_NAME,
            Self::XxZoneItemV1 => XX_ZONE_ITEM_V1_NAME,
            Self::XxZoneV1 => XX_ZONE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxZoneManagerV1 => XX_ZONE_MANAGER_V1_MAX_VERSION,
            Self::XxZoneItemV1 => XX_ZONE_ITEM_V1_MAX_VERSION,
            Self::XxZoneV1 => XX_ZONE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_ZONE_MANAGER_V1_NAME => Self::XxZoneManagerV1,
            XX_ZONE_ITEM_V1_NAME => Self::XxZoneItemV1,
            XX_ZONE_V1_NAME => Self::XxZoneV1,
            _ => return None,
        };
        Some(interface)
    }
}
