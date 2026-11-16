//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpInputMethodContextV1,
    ZwpInputMethodV1,
    ZwpInputPanelV1,
    ZwpInputPanelSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpInputMethodContextV1 => "zwp_input_method_context_v1",
            Self::ZwpInputMethodV1 => "zwp_input_method_v1",
            Self::ZwpInputPanelV1 => "zwp_input_panel_v1",
            Self::ZwpInputPanelSurfaceV1 => "zwp_input_panel_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpInputMethodContextV1 => 1,
            Self::ZwpInputMethodV1 => 1,
            Self::ZwpInputPanelV1 => 1,
            Self::ZwpInputPanelSurfaceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_input_method_context_v1" => Self::ZwpInputMethodContextV1,
            "zwp_input_method_v1" => Self::ZwpInputMethodV1,
            "zwp_input_panel_v1" => Self::ZwpInputPanelV1,
            "zwp_input_panel_surface_v1" => Self::ZwpInputPanelSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
