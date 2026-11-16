//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxInputMethodV1,
    XxInputPopupSurfaceV2,
    XxInputPopupPositionerV1,
    XxInputMethodManagerV2,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxInputMethodV1 => XX_INPUT_METHOD_V1_NAME,
            Self::XxInputPopupSurfaceV2 => XX_INPUT_POPUP_SURFACE_V2_NAME,
            Self::XxInputPopupPositionerV1 => XX_INPUT_POPUP_POSITIONER_V1_NAME,
            Self::XxInputMethodManagerV2 => XX_INPUT_METHOD_MANAGER_V2_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxInputMethodV1 => XX_INPUT_METHOD_V1_MAX_VERSION,
            Self::XxInputPopupSurfaceV2 => XX_INPUT_POPUP_SURFACE_V2_MAX_VERSION,
            Self::XxInputPopupPositionerV1 => XX_INPUT_POPUP_POSITIONER_V1_MAX_VERSION,
            Self::XxInputMethodManagerV2 => XX_INPUT_METHOD_MANAGER_V2_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_INPUT_METHOD_V1_NAME => Self::XxInputMethodV1,
            XX_INPUT_POPUP_SURFACE_V2_NAME => Self::XxInputPopupSurfaceV2,
            XX_INPUT_POPUP_POSITIONER_V1_NAME => Self::XxInputPopupPositionerV1,
            XX_INPUT_METHOD_MANAGER_V2_NAME => Self::XxInputMethodManagerV2,
            _ => return None,
        };
        Some(interface)
    }
}
