//! Identifies Xdg activation interface types.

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
            Self::XdgActivationV1 => "xdg_activation_v1",
            Self::XdgActivationTokenV1 => "xdg_activation_token_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgActivationV1 => 1,
            Self::XdgActivationTokenV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xdg_activation_v1" => Self::XdgActivationV1,
            "xdg_activation_token_v1" => Self::XdgActivationTokenV1,
            _ => return None,
        };
        Some(interface)
    }
}
