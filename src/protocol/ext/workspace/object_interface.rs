//! Identifies Workspace interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtWorkspaceManagerV1,
    ExtWorkspaceGroupHandleV1,
    ExtWorkspaceHandleV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtWorkspaceManagerV1 => EXT_WORKSPACE_MANAGER_V1_NAME,
            Self::ExtWorkspaceGroupHandleV1 => EXT_WORKSPACE_GROUP_HANDLE_V1_NAME,
            Self::ExtWorkspaceHandleV1 => EXT_WORKSPACE_HANDLE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtWorkspaceManagerV1 => EXT_WORKSPACE_MANAGER_V1_MAX_VERSION,
            Self::ExtWorkspaceGroupHandleV1 => EXT_WORKSPACE_GROUP_HANDLE_V1_MAX_VERSION,
            Self::ExtWorkspaceHandleV1 => EXT_WORKSPACE_HANDLE_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            EXT_WORKSPACE_MANAGER_V1_NAME => Self::ExtWorkspaceManagerV1,
            EXT_WORKSPACE_GROUP_HANDLE_V1_NAME => Self::ExtWorkspaceGroupHandleV1,
            EXT_WORKSPACE_HANDLE_V1_NAME => Self::ExtWorkspaceHandleV1,
            _ => return None,
        };
        Some(interface)
    }
}
