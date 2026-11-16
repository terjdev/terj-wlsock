//! Identifies Background effect interface types.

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
            Self::ExtBackgroundEffectManagerV1 => "ext_background_effect_manager_v1",
            Self::ExtBackgroundEffectSurfaceV1 => "ext_background_effect_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtBackgroundEffectManagerV1 => 1,
            Self::ExtBackgroundEffectSurfaceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_background_effect_manager_v1" => Self::ExtBackgroundEffectManagerV1,
            "ext_background_effect_surface_v1" => Self::ExtBackgroundEffectSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
