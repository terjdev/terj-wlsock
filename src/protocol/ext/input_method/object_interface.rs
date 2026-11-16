//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpInputMethodContextV1,
    ZwpInputMethodV1,
    ZwpInputPanelV1,
    ZwpInputPanelSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpInputMethodContextV1 => ZWP_INPUT_METHOD_CONTEXT_V1_NAME,
            Self::ZwpInputMethodV1 => ZWP_INPUT_METHOD_V1_NAME,
            Self::ZwpInputPanelV1 => ZWP_INPUT_PANEL_V1_NAME,
            Self::ZwpInputPanelSurfaceV1 => ZWP_INPUT_PANEL_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpInputMethodContextV1 => ZWP_INPUT_METHOD_CONTEXT_V1_MAX_VERSION,
            Self::ZwpInputMethodV1 => ZWP_INPUT_METHOD_V1_MAX_VERSION,
            Self::ZwpInputPanelV1 => ZWP_INPUT_PANEL_V1_MAX_VERSION,
            Self::ZwpInputPanelSurfaceV1 => ZWP_INPUT_PANEL_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_INPUT_METHOD_CONTEXT_V1_NAME => Self::ZwpInputMethodContextV1,
            ZWP_INPUT_METHOD_V1_NAME => Self::ZwpInputMethodV1,
            ZWP_INPUT_PANEL_V1_NAME => Self::ZwpInputPanelV1,
            ZWP_INPUT_PANEL_SURFACE_V1_NAME => Self::ZwpInputPanelSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
