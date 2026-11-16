//! Identifies Xdg activation interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XdgActivationV1,
    XdgActivationTokenV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XdgActivationV1 => XDG_ACTIVATION_V1_NAME,
            Self::XdgActivationTokenV1 => XDG_ACTIVATION_TOKEN_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgActivationV1 => XDG_ACTIVATION_V1_MAX_VERSION,
            Self::XdgActivationTokenV1 => XDG_ACTIVATION_TOKEN_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            XDG_ACTIVATION_V1_NAME => Self::XdgActivationV1,
            XDG_ACTIVATION_TOKEN_V1_NAME => Self::XdgActivationTokenV1,
            _ => return None,
        };
        Some(interface)
    }
}
