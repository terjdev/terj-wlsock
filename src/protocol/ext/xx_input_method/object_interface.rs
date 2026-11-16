//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxInputMethodV1,
    XxInputPopupSurfaceV2,
    XxInputPopupPositionerV1,
    XxInputMethodManagerV2,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxInputMethodV1 => "xx_input_method_v1",
            Self::XxInputPopupSurfaceV2 => "xx_input_popup_surface_v2",
            Self::XxInputPopupPositionerV1 => "xx_input_popup_positioner_v1",
            Self::XxInputMethodManagerV2 => "xx_input_method_manager_v2",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxInputMethodV1 => 4,
            Self::XxInputPopupSurfaceV2 => 1,
            Self::XxInputPopupPositionerV1 => 1,
            Self::XxInputMethodManagerV2 => 4,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_input_method_v1" => Self::XxInputMethodV1,
            "xx_input_popup_surface_v2" => Self::XxInputPopupSurfaceV2,
            "xx_input_popup_positioner_v1" => Self::XxInputPopupPositionerV1,
            "xx_input_method_manager_v2" => Self::XxInputMethodManagerV2,
            _ => return None,
        };
        Some(interface)
    }
}
