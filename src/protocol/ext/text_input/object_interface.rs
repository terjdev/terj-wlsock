//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpTextInputV1,
    ZwpTextInputManagerV1,
    ZwpTextInputV3,
    ZwpTextInputManagerV3,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpTextInputV1 => "zwp_text_input_v1",
            Self::ZwpTextInputManagerV1 => "zwp_text_input_manager_v1",
            Self::ZwpTextInputV3 => "zwp_text_input_v3",
            Self::ZwpTextInputManagerV3 => "zwp_text_input_manager_v3",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpTextInputV1 => 1,
            Self::ZwpTextInputManagerV1 => 1,
            Self::ZwpTextInputV3 => 2,
            Self::ZwpTextInputManagerV3 => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_text_input_v1" => Self::ZwpTextInputV1,
            "zwp_text_input_manager_v1" => Self::ZwpTextInputManagerV1,
            "zwp_text_input_v3" => Self::ZwpTextInputV3,
            "zwp_text_input_manager_v3" => Self::ZwpTextInputManagerV3,
            _ => return None,
        };
        Some(interface)
    }
}
