//! Identifies DRM lease interface types.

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
            Self::WpDrmLeaseDeviceV1 => "wp_drm_lease_device_v1",
            Self::WpDrmLeaseConnectorV1 => "wp_drm_lease_connector_v1",
            Self::WpDrmLeaseRequestV1 => "wp_drm_lease_request_v1",
            Self::WpDrmLeaseV1 => "wp_drm_lease_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpDrmLeaseDeviceV1 => 1,
            Self::WpDrmLeaseConnectorV1 => 1,
            Self::WpDrmLeaseRequestV1 => 1,
            Self::WpDrmLeaseV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_drm_lease_device_v1" => Self::WpDrmLeaseDeviceV1,
            "wp_drm_lease_connector_v1" => Self::WpDrmLeaseConnectorV1,
            "wp_drm_lease_request_v1" => Self::WpDrmLeaseRequestV1,
            "wp_drm_lease_v1" => Self::WpDrmLeaseV1,
            _ => return None,
        };
        Some(interface)
    }
}
