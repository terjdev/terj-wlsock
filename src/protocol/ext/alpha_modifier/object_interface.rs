//! Identifies Alpha modifier interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpAlphaModifierV1,
    WpAlphaModifierSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpAlphaModifierV1 => WP_ALPHA_MODIFIER_V1_NAME,
            Self::WpAlphaModifierSurfaceV1 => WP_ALPHA_MODIFIER_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpAlphaModifierV1 => WP_ALPHA_MODIFIER_V1_MAX_VERSION,
            Self::WpAlphaModifierSurfaceV1 => WP_ALPHA_MODIFIER_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_ALPHA_MODIFIER_V1_NAME => Self::WpAlphaModifierV1,
            WP_ALPHA_MODIFIER_SURFACE_V1_NAME => Self::WpAlphaModifierSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
