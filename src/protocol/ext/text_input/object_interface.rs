//! Defines interface types for this protocol.
use super::constants::*;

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
            Self::ZwpTextInputV1 => ZWP_TEXT_INPUT_V1_NAME,
            Self::ZwpTextInputManagerV1 => ZWP_TEXT_INPUT_MANAGER_V1_NAME,
            Self::ZwpTextInputV3 => ZWP_TEXT_INPUT_V3_NAME,
            Self::ZwpTextInputManagerV3 => ZWP_TEXT_INPUT_MANAGER_V3_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpTextInputV1 => ZWP_TEXT_INPUT_V1_MAX_VERSION,
            Self::ZwpTextInputManagerV1 => ZWP_TEXT_INPUT_MANAGER_V1_MAX_VERSION,
            Self::ZwpTextInputV3 => ZWP_TEXT_INPUT_V3_MAX_VERSION,
            Self::ZwpTextInputManagerV3 => ZWP_TEXT_INPUT_MANAGER_V3_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_TEXT_INPUT_V1_NAME => Self::ZwpTextInputV1,
            ZWP_TEXT_INPUT_MANAGER_V1_NAME => Self::ZwpTextInputManagerV1,
            ZWP_TEXT_INPUT_V3_NAME => Self::ZwpTextInputV3,
            ZWP_TEXT_INPUT_MANAGER_V3_NAME => Self::ZwpTextInputManagerV3,
            _ => return None,
        };
        Some(interface)
    }
}
