//! Defines interface types for this protocol.
use super::constants::*;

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
                ZWP_KEYBOARD_SHORTCUTS_INHIBIT_MANAGER_V1_NAME
            }
            Self::ZwpKeyboardShortcutsInhibitorV1 => ZWP_KEYBOARD_SHORTCUTS_INHIBITOR_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpKeyboardShortcutsInhibitManagerV1 => {
                ZWP_KEYBOARD_SHORTCUTS_INHIBIT_MANAGER_V1_MAX_VERSION
            }
            Self::ZwpKeyboardShortcutsInhibitorV1 => {
                ZWP_KEYBOARD_SHORTCUTS_INHIBITOR_V1_MAX_VERSION
            }
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_KEYBOARD_SHORTCUTS_INHIBIT_MANAGER_V1_NAME => {
                Self::ZwpKeyboardShortcutsInhibitManagerV1
            }
            ZWP_KEYBOARD_SHORTCUTS_INHIBITOR_V1_NAME => Self::ZwpKeyboardShortcutsInhibitorV1,
            _ => return None,
        };
        Some(interface)
    }
}
