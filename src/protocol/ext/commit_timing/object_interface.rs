//! Identifies Commit timing interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpCommitTimingManagerV1,
    WpCommitTimerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpCommitTimingManagerV1 => "wp_commit_timing_manager_v1",
            Self::WpCommitTimerV1 => "wp_commit_timer_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpCommitTimingManagerV1 => 1,
            Self::WpCommitTimerV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_commit_timing_manager_v1" => Self::WpCommitTimingManagerV1,
            "wp_commit_timer_v1" => Self::WpCommitTimerV1,
            _ => return None,
        };
        Some(interface)
    }
}
