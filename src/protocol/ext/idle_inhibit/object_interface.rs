//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpIdleInhibitManagerV1,
    ZwpIdleInhibitorV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpIdleInhibitManagerV1 => "zwp_idle_inhibit_manager_v1",
            Self::ZwpIdleInhibitorV1 => "zwp_idle_inhibitor_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpIdleInhibitManagerV1 => 1,
            Self::ZwpIdleInhibitorV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_idle_inhibit_manager_v1" => Self::ZwpIdleInhibitManagerV1,
            "zwp_idle_inhibitor_v1" => Self::ZwpIdleInhibitorV1,
            _ => return None,
        };
        Some(interface)
    }
}
