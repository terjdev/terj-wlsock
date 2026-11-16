//! Identifies Alpha modifier interface types.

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
            Self::WpAlphaModifierV1 => "wp_alpha_modifier_v1",
            Self::WpAlphaModifierSurfaceV1 => "wp_alpha_modifier_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpAlphaModifierV1 => 1,
            Self::WpAlphaModifierSurfaceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_alpha_modifier_v1" => Self::WpAlphaModifierV1,
            "wp_alpha_modifier_surface_v1" => Self::WpAlphaModifierSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
