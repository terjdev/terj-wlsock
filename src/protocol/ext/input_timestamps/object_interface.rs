//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpInputTimestampsManagerV1,
    ZwpInputTimestampsV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpInputTimestampsManagerV1 => "zwp_input_timestamps_manager_v1",
            Self::ZwpInputTimestampsV1 => "zwp_input_timestamps_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpInputTimestampsManagerV1 => 1,
            Self::ZwpInputTimestampsV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_input_timestamps_manager_v1" => Self::ZwpInputTimestampsManagerV1,
            "zwp_input_timestamps_v1" => Self::ZwpInputTimestampsV1,
            _ => return None,
        };
        Some(interface)
    }
}
