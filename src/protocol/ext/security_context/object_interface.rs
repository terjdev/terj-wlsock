//! Identifies Security context interface types.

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
            Self::WpSecurityContextManagerV1 => "wp_security_context_manager_v1",
            Self::WpSecurityContextV1 => "wp_security_context_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpSecurityContextManagerV1 => 1,
            Self::WpSecurityContextV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_security_context_manager_v1" => Self::WpSecurityContextManagerV1,
            "wp_security_context_v1" => Self::WpSecurityContextV1,
            _ => return None,
        };
        Some(interface)
    }
}
