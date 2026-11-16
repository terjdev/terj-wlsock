//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxTextInputV3,
    XxTextInputManagerV3,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxTextInputV3 => XX_TEXT_INPUT_V3_NAME,
            Self::XxTextInputManagerV3 => XX_TEXT_INPUT_MANAGER_V3_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxTextInputV3 => XX_TEXT_INPUT_V3_MAX_VERSION,
            Self::XxTextInputManagerV3 => XX_TEXT_INPUT_MANAGER_V3_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_TEXT_INPUT_V3_NAME => Self::XxTextInputV3,
            XX_TEXT_INPUT_MANAGER_V3_NAME => Self::XxTextInputManagerV3,
            _ => return None,
        };
        Some(interface)
    }
}
