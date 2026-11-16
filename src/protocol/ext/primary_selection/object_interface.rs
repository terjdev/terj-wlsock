//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpPrimarySelectionDeviceManagerV1,
    ZwpPrimarySelectionDeviceV1,
    ZwpPrimarySelectionOfferV1,
    ZwpPrimarySelectionSourceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpPrimarySelectionDeviceManagerV1 => {
                ZWP_PRIMARY_SELECTION_DEVICE_MANAGER_V1_NAME
            }
            Self::ZwpPrimarySelectionDeviceV1 => ZWP_PRIMARY_SELECTION_DEVICE_V1_NAME,
            Self::ZwpPrimarySelectionOfferV1 => ZWP_PRIMARY_SELECTION_OFFER_V1_NAME,
            Self::ZwpPrimarySelectionSourceV1 => ZWP_PRIMARY_SELECTION_SOURCE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpPrimarySelectionDeviceManagerV1 => {
                ZWP_PRIMARY_SELECTION_DEVICE_MANAGER_V1_MAX_VERSION
            }
            Self::ZwpPrimarySelectionDeviceV1 => ZWP_PRIMARY_SELECTION_DEVICE_V1_MAX_VERSION,
            Self::ZwpPrimarySelectionOfferV1 => ZWP_PRIMARY_SELECTION_OFFER_V1_MAX_VERSION,
            Self::ZwpPrimarySelectionSourceV1 => ZWP_PRIMARY_SELECTION_SOURCE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_PRIMARY_SELECTION_DEVICE_MANAGER_V1_NAME => {
                Self::ZwpPrimarySelectionDeviceManagerV1
            }
            ZWP_PRIMARY_SELECTION_DEVICE_V1_NAME => Self::ZwpPrimarySelectionDeviceV1,
            ZWP_PRIMARY_SELECTION_OFFER_V1_NAME => Self::ZwpPrimarySelectionOfferV1,
            ZWP_PRIMARY_SELECTION_SOURCE_V1_NAME => Self::ZwpPrimarySelectionSourceV1,
            _ => return None,
        };
        Some(interface)
    }
}
