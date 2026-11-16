//! Defines interface types for this protocol.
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
            Self::ZwpPrimarySelectionDeviceManagerV1 => "zwp_primary_selection_device_manager_v1",
            Self::ZwpPrimarySelectionDeviceV1 => "zwp_primary_selection_device_v1",
            Self::ZwpPrimarySelectionOfferV1 => "zwp_primary_selection_offer_v1",
            Self::ZwpPrimarySelectionSourceV1 => "zwp_primary_selection_source_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpPrimarySelectionDeviceManagerV1 => 1,
            Self::ZwpPrimarySelectionDeviceV1 => 1,
            Self::ZwpPrimarySelectionOfferV1 => 1,
            Self::ZwpPrimarySelectionSourceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_primary_selection_device_manager_v1" => Self::ZwpPrimarySelectionDeviceManagerV1,
            "zwp_primary_selection_device_v1" => Self::ZwpPrimarySelectionDeviceV1,
            "zwp_primary_selection_offer_v1" => Self::ZwpPrimarySelectionOfferV1,
            "zwp_primary_selection_source_v1" => Self::ZwpPrimarySelectionSourceV1,
            _ => return None,
        };
        Some(interface)
    }
}
