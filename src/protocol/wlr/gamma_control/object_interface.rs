//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrGammaControlManagerV1,
    ZwlrGammaControlV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrGammaControlManagerV1 => "zwlr_gamma_control_manager_v1",
            Self::ZwlrGammaControlV1 => "zwlr_gamma_control_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrGammaControlManagerV1 => 1,
            Self::ZwlrGammaControlV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_gamma_control_manager_v1" => Self::ZwlrGammaControlManagerV1,
            "zwlr_gamma_control_v1" => Self::ZwlrGammaControlV1,
            _ => return None,
        };
        Some(interface)
    }
}
