//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrInputInhibitManagerV1,
    ZwlrInputInhibitorV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrInputInhibitManagerV1 => "zwlr_input_inhibit_manager_v1",
            Self::ZwlrInputInhibitorV1 => "zwlr_input_inhibitor_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrInputInhibitManagerV1 => 1,
            Self::ZwlrInputInhibitorV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_input_inhibit_manager_v1" => Self::ZwlrInputInhibitManagerV1,
            "zwlr_input_inhibitor_v1" => Self::ZwlrInputInhibitorV1,
            _ => return None,
        };
        Some(interface)
    }
}
