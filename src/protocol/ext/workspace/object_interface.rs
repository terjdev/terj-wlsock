//! Identifies Workspace interface types.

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
            Self::ExtWorkspaceManagerV1 => "ext_workspace_manager_v1",
            Self::ExtWorkspaceGroupHandleV1 => "ext_workspace_group_handle_v1",
            Self::ExtWorkspaceHandleV1 => "ext_workspace_handle_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtWorkspaceManagerV1 => 1,
            Self::ExtWorkspaceGroupHandleV1 => 1,
            Self::ExtWorkspaceHandleV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_workspace_manager_v1" => Self::ExtWorkspaceManagerV1,
            "ext_workspace_group_handle_v1" => Self::ExtWorkspaceGroupHandleV1,
            "ext_workspace_handle_v1" => Self::ExtWorkspaceHandleV1,
            _ => return None,
        };
        Some(interface)
    }
}
