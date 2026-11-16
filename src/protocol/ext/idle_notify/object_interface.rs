//! Identifies Idle notify interface types.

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
            Self::ExtIdleNotifierV1 => "ext_idle_notifier_v1",
            Self::ExtIdleNotificationV1 => "ext_idle_notification_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtIdleNotifierV1 => 2,
            Self::ExtIdleNotificationV1 => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_idle_notifier_v1" => Self::ExtIdleNotifierV1,
            "ext_idle_notification_v1" => Self::ExtIdleNotificationV1,
            _ => return None,
        };
        Some(interface)
    }
}
