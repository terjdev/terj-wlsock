//! Identifies WLR data control interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrDataControlManagerV1,
    ZwlrDataControlDeviceV1,
    ZwlrDataControlSourceV1,
    ZwlrDataControlOfferV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrDataControlManagerV1 => ZWLR_DATA_CONTROL_MANAGER_V1_NAME,
            Self::ZwlrDataControlDeviceV1 => ZWLR_DATA_CONTROL_DEVICE_V1_NAME,
            Self::ZwlrDataControlSourceV1 => ZWLR_DATA_CONTROL_SOURCE_V1_NAME,
            Self::ZwlrDataControlOfferV1 => ZWLR_DATA_CONTROL_OFFER_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrDataControlManagerV1 => ZWLR_DATA_CONTROL_MANAGER_V1_MAX_VERSION,
            Self::ZwlrDataControlDeviceV1 => ZWLR_DATA_CONTROL_DEVICE_V1_MAX_VERSION,
            Self::ZwlrDataControlSourceV1 => ZWLR_DATA_CONTROL_SOURCE_V1_MAX_VERSION,
            Self::ZwlrDataControlOfferV1 => ZWLR_DATA_CONTROL_OFFER_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWLR_DATA_CONTROL_MANAGER_V1_NAME => Self::ZwlrDataControlManagerV1,
            ZWLR_DATA_CONTROL_DEVICE_V1_NAME => Self::ZwlrDataControlDeviceV1,
            ZWLR_DATA_CONTROL_SOURCE_V1_NAME => Self::ZwlrDataControlSourceV1,
            ZWLR_DATA_CONTROL_OFFER_V1_NAME => Self::ZwlrDataControlOfferV1,
            _ => return None,
        };
        Some(interface)
    }
}
