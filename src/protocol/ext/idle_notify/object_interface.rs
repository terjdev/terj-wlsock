//! Identifies Idle notify interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtIdleNotifierV1,
    ExtIdleNotificationV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtIdleNotifierV1 => EXT_IDLE_NOTIFIER_V1_NAME,
            Self::ExtIdleNotificationV1 => EXT_IDLE_NOTIFICATION_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtIdleNotifierV1 => EXT_IDLE_NOTIFIER_V1_MAX_VERSION,
            Self::ExtIdleNotificationV1 => EXT_IDLE_NOTIFICATION_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_IDLE_NOTIFIER_V1_NAME => Self::ExtIdleNotifierV1,
            EXT_IDLE_NOTIFICATION_V1_NAME => Self::ExtIdleNotificationV1,
            _ => return None,
        };
        Some(interface)
    }
}
