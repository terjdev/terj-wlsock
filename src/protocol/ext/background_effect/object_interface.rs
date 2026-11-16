//! Identifies Background effect interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtBackgroundEffectManagerV1,
    ExtBackgroundEffectSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtBackgroundEffectManagerV1 => EXT_BACKGROUND_EFFECT_MANAGER_V1_NAME,
            Self::ExtBackgroundEffectSurfaceV1 => EXT_BACKGROUND_EFFECT_SURFACE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtBackgroundEffectManagerV1 => EXT_BACKGROUND_EFFECT_MANAGER_V1_MAX_VERSION,
            Self::ExtBackgroundEffectSurfaceV1 => EXT_BACKGROUND_EFFECT_SURFACE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_BACKGROUND_EFFECT_MANAGER_V1_NAME => Self::ExtBackgroundEffectManagerV1,
            EXT_BACKGROUND_EFFECT_SURFACE_V1_NAME => Self::ExtBackgroundEffectSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
