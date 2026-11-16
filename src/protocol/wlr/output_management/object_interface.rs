//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrOutputManagerV1,
    ZwlrOutputHeadV1,
    ZwlrOutputModeV1,
    ZwlrOutputConfigurationV1,
    ZwlrOutputConfigurationHeadV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrOutputManagerV1 => "zwlr_output_manager_v1",
            Self::ZwlrOutputHeadV1 => "zwlr_output_head_v1",
            Self::ZwlrOutputModeV1 => "zwlr_output_mode_v1",
            Self::ZwlrOutputConfigurationV1 => "zwlr_output_configuration_v1",
            Self::ZwlrOutputConfigurationHeadV1 => "zwlr_output_configuration_head_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrOutputManagerV1 => 4,
            Self::ZwlrOutputHeadV1 => 4,
            Self::ZwlrOutputModeV1 => 3,
            Self::ZwlrOutputConfigurationV1 => 4,
            Self::ZwlrOutputConfigurationHeadV1 => 4,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_output_manager_v1" => Self::ZwlrOutputManagerV1,
            "zwlr_output_head_v1" => Self::ZwlrOutputHeadV1,
            "zwlr_output_mode_v1" => Self::ZwlrOutputModeV1,
            "zwlr_output_configuration_v1" => Self::ZwlrOutputConfigurationV1,
            "zwlr_output_configuration_head_v1" => Self::ZwlrOutputConfigurationHeadV1,
            _ => return None,
        };
        Some(interface)
    }
}
