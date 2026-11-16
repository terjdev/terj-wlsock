//! Identifies DRM lease interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpDrmLeaseDeviceV1,
    WpDrmLeaseConnectorV1,
    WpDrmLeaseRequestV1,
    WpDrmLeaseV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpDrmLeaseDeviceV1 => WP_DRM_LEASE_DEVICE_V1_NAME,
            Self::WpDrmLeaseConnectorV1 => WP_DRM_LEASE_CONNECTOR_V1_NAME,
            Self::WpDrmLeaseRequestV1 => WP_DRM_LEASE_REQUEST_V1_NAME,
            Self::WpDrmLeaseV1 => WP_DRM_LEASE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpDrmLeaseDeviceV1 => WP_DRM_LEASE_DEVICE_V1_MAX_VERSION,
            Self::WpDrmLeaseConnectorV1 => WP_DRM_LEASE_CONNECTOR_V1_MAX_VERSION,
            Self::WpDrmLeaseRequestV1 => WP_DRM_LEASE_REQUEST_V1_MAX_VERSION,
            Self::WpDrmLeaseV1 => WP_DRM_LEASE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_DRM_LEASE_DEVICE_V1_NAME => Self::WpDrmLeaseDeviceV1,
            WP_DRM_LEASE_CONNECTOR_V1_NAME => Self::WpDrmLeaseConnectorV1,
            WP_DRM_LEASE_REQUEST_V1_NAME => Self::WpDrmLeaseRequestV1,
            WP_DRM_LEASE_V1_NAME => Self::WpDrmLeaseV1,
            _ => return None,
        };
        Some(interface)
    }
}
