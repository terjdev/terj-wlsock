//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxSessionManagerV1,
    XxSessionV1,
    XxToplevelSessionV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxSessionManagerV1 => XX_SESSION_MANAGER_V1_NAME,
            Self::XxSessionV1 => XX_SESSION_V1_NAME,
            Self::XxToplevelSessionV1 => XX_TOPLEVEL_SESSION_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxSessionManagerV1 => XX_SESSION_MANAGER_V1_MAX_VERSION,
            Self::XxSessionV1 => XX_SESSION_V1_MAX_VERSION,
            Self::XxToplevelSessionV1 => XX_TOPLEVEL_SESSION_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XX_SESSION_MANAGER_V1_NAME => Self::XxSessionManagerV1,
            XX_SESSION_V1_NAME => Self::XxSessionV1,
            XX_TOPLEVEL_SESSION_V1_NAME => Self::XxToplevelSessionV1,
            _ => return None,
        };
        Some(interface)
    }
}
