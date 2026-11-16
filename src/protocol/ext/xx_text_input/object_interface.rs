//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XxTextInputV3,
    XxTextInputManagerV3,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XxTextInputV3 => "xx_text_input_v3",
            Self::XxTextInputManagerV3 => "xx_text_input_manager_v3",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XxTextInputV3 => 3,
            Self::XxTextInputManagerV3 => 3,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xx_text_input_v3" => Self::XxTextInputV3,
            "xx_text_input_manager_v3" => Self::XxTextInputManagerV3,
            _ => return None,
        };
        Some(interface)
    }
}
