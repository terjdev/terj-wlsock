//! Identifies XDG shell interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    XdgWmBase,
    XdgPositioner,
    XdgSurface,
    XdgToplevel,
    XdgPopup,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::XdgWmBase => "xdg_wm_base",
            Self::XdgPositioner => "xdg_positioner",
            Self::XdgSurface => "xdg_surface",
            Self::XdgToplevel => "xdg_toplevel",
            Self::XdgPopup => "xdg_popup",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::XdgWmBase => 7,
            Self::XdgPositioner => 7,
            Self::XdgSurface => 7,
            Self::XdgToplevel => 7,
            Self::XdgPopup => 7,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "xdg_wm_base" => Self::XdgWmBase,
            "xdg_positioner" => Self::XdgPositioner,
            "xdg_surface" => Self::XdgSurface,
            "xdg_toplevel" => Self::XdgToplevel,
            "xdg_popup" => Self::XdgPopup,
            _ => return None,
        };
        Some(interface)
    }
}
