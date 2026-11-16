//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxKeyboardFilterV1,
    XxKeyboardFilterManagerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxKeyboardFilterV1 => "xx_keyboard_filter_v1",
            Self::XxKeyboardFilterManagerV1 => "xx_keyboard_filter_manager_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxKeyboardFilterV1 => 1,
            Self::XxKeyboardFilterManagerV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_keyboard_filter_v1" => Self::XxKeyboardFilterV1,
            "xx_keyboard_filter_manager_v1" => Self::XxKeyboardFilterManagerV1,
            _ => return None,
        };
        Some(interface)
    }
}
