//! Identifies WLR data control interface types.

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
            Self::ZwlrDataControlManagerV1 => "zwlr_data_control_manager_v1",
            Self::ZwlrDataControlDeviceV1 => "zwlr_data_control_device_v1",
            Self::ZwlrDataControlSourceV1 => "zwlr_data_control_source_v1",
            Self::ZwlrDataControlOfferV1 => "zwlr_data_control_offer_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrDataControlManagerV1 => 2,
            Self::ZwlrDataControlDeviceV1 => 2,
            Self::ZwlrDataControlSourceV1 => 1,
            Self::ZwlrDataControlOfferV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_data_control_manager_v1" => Self::ZwlrDataControlManagerV1,
            "zwlr_data_control_device_v1" => Self::ZwlrDataControlDeviceV1,
            "zwlr_data_control_source_v1" => Self::ZwlrDataControlSourceV1,
            "zwlr_data_control_offer_v1" => Self::ZwlrDataControlOfferV1,
            _ => return None,
        };
        Some(interface)
    }
}
