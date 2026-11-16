//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpKeyboardShortcutsInhibitManagerV1,
    ZwpKeyboardShortcutsInhibitorV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpKeyboardShortcutsInhibitManagerV1 => {
                "zwp_keyboard_shortcuts_inhibit_manager_v1"
            }
            Self::ZwpKeyboardShortcutsInhibitorV1 => "zwp_keyboard_shortcuts_inhibitor_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpKeyboardShortcutsInhibitManagerV1 => 1,
            Self::ZwpKeyboardShortcutsInhibitorV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_keyboard_shortcuts_inhibit_manager_v1" => {
                Self::ZwpKeyboardShortcutsInhibitManagerV1
            }
            "zwp_keyboard_shortcuts_inhibitor_v1" => Self::ZwpKeyboardShortcutsInhibitorV1,
            _ => return None,
        };
        Some(interface)
    }
}
