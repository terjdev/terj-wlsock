//! Defines interface types for this protocol.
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
            Self::XxZoneManagerV1 => "xx_zone_manager_v1",
            Self::XxZoneItemV1 => "xx_zone_item_v1",
            Self::XxZoneV1 => "xx_zone_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxZoneManagerV1 => 1,
            Self::XxZoneItemV1 => 1,
            Self::XxZoneV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_zone_manager_v1" => Self::XxZoneManagerV1,
            "xx_zone_item_v1" => Self::XxZoneItemV1,
            "xx_zone_v1" => Self::XxZoneV1,
            _ => return None,
        };
        Some(interface)
    }
}
