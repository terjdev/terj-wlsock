//! Identifies WLR layer shell interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwlrLayerShellV1,
    ZwlrLayerSurfaceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwlrLayerShellV1 => "zwlr_layer_shell_v1",
            Self::ZwlrLayerSurfaceV1 => "zwlr_layer_surface_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwlrLayerShellV1 => 5,
            Self::ZwlrLayerSurfaceV1 => 5,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwlr_layer_shell_v1" => Self::ZwlrLayerShellV1,
            "zwlr_layer_surface_v1" => Self::ZwlrLayerSurfaceV1,
            _ => return None,
        };
        Some(interface)
    }
}
