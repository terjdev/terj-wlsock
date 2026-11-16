//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrOutputManagerV1,
    ZwlrOutputHeadV1,
    ZwlrOutputModeV1,
    ZwlrOutputConfigurationV1,
    ZwlrOutputConfigurationHeadV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrOutputManagerV1 => ZWLR_OUTPUT_MANAGER_V1_NAME,
            Self::ZwlrOutputHeadV1 => ZWLR_OUTPUT_HEAD_V1_NAME,
            Self::ZwlrOutputModeV1 => ZWLR_OUTPUT_MODE_V1_NAME,
            Self::ZwlrOutputConfigurationV1 => ZWLR_OUTPUT_CONFIGURATION_V1_NAME,
            Self::ZwlrOutputConfigurationHeadV1 => ZWLR_OUTPUT_CONFIGURATION_HEAD_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrOutputManagerV1 => ZWLR_OUTPUT_MANAGER_V1_MAX_VERSION,
            Self::ZwlrOutputHeadV1 => ZWLR_OUTPUT_HEAD_V1_MAX_VERSION,
            Self::ZwlrOutputModeV1 => ZWLR_OUTPUT_MODE_V1_MAX_VERSION,
            Self::ZwlrOutputConfigurationV1 => ZWLR_OUTPUT_CONFIGURATION_V1_MAX_VERSION,
            Self::ZwlrOutputConfigurationHeadV1 => ZWLR_OUTPUT_CONFIGURATION_HEAD_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWLR_OUTPUT_MANAGER_V1_NAME => Self::ZwlrOutputManagerV1,
            ZWLR_OUTPUT_HEAD_V1_NAME => Self::ZwlrOutputHeadV1,
            ZWLR_OUTPUT_MODE_V1_NAME => Self::ZwlrOutputModeV1,
            ZWLR_OUTPUT_CONFIGURATION_V1_NAME => Self::ZwlrOutputConfigurationV1,
            ZWLR_OUTPUT_CONFIGURATION_HEAD_V1_NAME => Self::ZwlrOutputConfigurationHeadV1,
            _ => return None,
        };
        Some(interface)
    }
}
