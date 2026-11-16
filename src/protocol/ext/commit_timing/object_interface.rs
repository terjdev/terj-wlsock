//! Identifies Commit timing interface types.

use super::constants::*;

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
            Self::WpCommitTimingManagerV1 => WP_COMMIT_TIMING_MANAGER_V1_NAME,
            Self::WpCommitTimerV1 => WP_COMMIT_TIMER_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpCommitTimingManagerV1 => WP_COMMIT_TIMING_MANAGER_V1_MAX_VERSION,
            Self::WpCommitTimerV1 => WP_COMMIT_TIMER_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_COMMIT_TIMING_MANAGER_V1_NAME => Self::WpCommitTimingManagerV1,
            WP_COMMIT_TIMER_V1_NAME => Self::WpCommitTimerV1,
            _ => return None,
        };
        Some(interface)
    }
}
