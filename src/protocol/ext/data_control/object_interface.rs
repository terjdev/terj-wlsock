//! Identifies Data control interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtDataControlManagerV1,
    ExtDataControlDeviceV1,
    ExtDataControlSourceV1,
    ExtDataControlOfferV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtDataControlManagerV1 => EXT_DATA_CONTROL_MANAGER_V1_NAME,
            Self::ExtDataControlDeviceV1 => EXT_DATA_CONTROL_DEVICE_V1_NAME,
            Self::ExtDataControlSourceV1 => EXT_DATA_CONTROL_SOURCE_V1_NAME,
            Self::ExtDataControlOfferV1 => EXT_DATA_CONTROL_OFFER_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtDataControlManagerV1 => EXT_DATA_CONTROL_MANAGER_V1_MAX_VERSION,
            Self::ExtDataControlDeviceV1 => EXT_DATA_CONTROL_DEVICE_V1_MAX_VERSION,
            Self::ExtDataControlSourceV1 => EXT_DATA_CONTROL_SOURCE_V1_MAX_VERSION,
            Self::ExtDataControlOfferV1 => EXT_DATA_CONTROL_OFFER_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_DATA_CONTROL_MANAGER_V1_NAME => Self::ExtDataControlManagerV1,
            EXT_DATA_CONTROL_DEVICE_V1_NAME => Self::ExtDataControlDeviceV1,
            EXT_DATA_CONTROL_SOURCE_V1_NAME => Self::ExtDataControlSourceV1,
            EXT_DATA_CONTROL_OFFER_V1_NAME => Self::ExtDataControlOfferV1,
            _ => return None,
        };
        Some(interface)
    }
}
