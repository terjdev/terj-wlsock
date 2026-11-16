//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrInputInhibitManagerV1,
    ZwlrInputInhibitorV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrInputInhibitManagerV1 => ZWLR_INPUT_INHIBIT_MANAGER_V1_NAME,
            Self::ZwlrInputInhibitorV1 => ZWLR_INPUT_INHIBITOR_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrInputInhibitManagerV1 => ZWLR_INPUT_INHIBIT_MANAGER_V1_MAX_VERSION,
            Self::ZwlrInputInhibitorV1 => ZWLR_INPUT_INHIBITOR_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWLR_INPUT_INHIBIT_MANAGER_V1_NAME => Self::ZwlrInputInhibitManagerV1,
            ZWLR_INPUT_INHIBITOR_V1_NAME => Self::ZwlrInputInhibitorV1,
            _ => return None,
        };
        Some(interface)
    }
}
