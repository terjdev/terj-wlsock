//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxHotkeyManagerV1,
    XxHotkeyV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxHotkeyManagerV1 => "xx_hotkey_manager_v1",
            Self::XxHotkeyV1 => "xx_hotkey_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxHotkeyManagerV1 => 1,
            Self::XxHotkeyV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_hotkey_manager_v1" => Self::XxHotkeyManagerV1,
            "xx_hotkey_v1" => Self::XxHotkeyV1,
            _ => return None,
        };
        Some(interface)
    }
}
