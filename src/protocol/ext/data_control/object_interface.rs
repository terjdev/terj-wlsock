//! Identifies Data control interface types.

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
            Self::ExtDataControlManagerV1 => "ext_data_control_manager_v1",
            Self::ExtDataControlDeviceV1 => "ext_data_control_device_v1",
            Self::ExtDataControlSourceV1 => "ext_data_control_source_v1",
            Self::ExtDataControlOfferV1 => "ext_data_control_offer_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtDataControlManagerV1 => 1,
            Self::ExtDataControlDeviceV1 => 1,
            Self::ExtDataControlSourceV1 => 1,
            Self::ExtDataControlOfferV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_data_control_manager_v1" => Self::ExtDataControlManagerV1,
            "ext_data_control_device_v1" => Self::ExtDataControlDeviceV1,
            "ext_data_control_source_v1" => Self::ExtDataControlSourceV1,
            "ext_data_control_offer_v1" => Self::ExtDataControlOfferV1,
            _ => return None,
        };
        Some(interface)
    }
}
