//! Identifies Security context interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpSecurityContextManagerV1,
    WpSecurityContextV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpSecurityContextManagerV1 => WP_SECURITY_CONTEXT_MANAGER_V1_NAME,
            Self::WpSecurityContextV1 => WP_SECURITY_CONTEXT_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpSecurityContextManagerV1 => WP_SECURITY_CONTEXT_MANAGER_V1_MAX_VERSION,
            Self::WpSecurityContextV1 => WP_SECURITY_CONTEXT_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_SECURITY_CONTEXT_MANAGER_V1_NAME => Self::WpSecurityContextManagerV1,
            WP_SECURITY_CONTEXT_V1_NAME => Self::WpSecurityContextV1,
            _ => return None,
        };
        Some(interface)
    }
}
