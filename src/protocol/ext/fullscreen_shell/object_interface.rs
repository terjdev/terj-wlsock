//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpFullscreenShellV1,
    ZwpFullscreenShellModeFeedbackV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpFullscreenShellV1 => "zwp_fullscreen_shell_v1",
            Self::ZwpFullscreenShellModeFeedbackV1 => "zwp_fullscreen_shell_mode_feedback_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpFullscreenShellV1 => 1,
            Self::ZwpFullscreenShellModeFeedbackV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_fullscreen_shell_v1" => Self::ZwpFullscreenShellV1,
            "zwp_fullscreen_shell_mode_feedback_v1" => Self::ZwpFullscreenShellModeFeedbackV1,
            _ => return None,
        };
        Some(interface)
    }
}
