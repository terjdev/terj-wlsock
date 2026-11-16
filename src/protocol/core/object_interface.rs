//! Defines core Wayland object interface types.

/// Identifies a client object interface independently of its version.
///
/// Variants correspond to the interfaces defined in [Wayland XML](https://gitlab.freedesktop.org/wayland/wayland/-/blob/main/protocol/wayland.xml).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    /// Object of interface wl_display; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_display" version="1" />
    /// ```
    WlDisplay,
    /// Object of interface wl_registry; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_registry" version="1" />
    /// ```
    WlRegistry,
    /// Object of interface wl_callback; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_callback" version="1" frozen="true" />
    /// ```
    WlCallback,
    /// Object of interface wl_compositor; maximum supported version: 7.
    /// ```xml
    /// <interface name="wl_compositor" version="7" />
    /// ```
    WlCompositor,
    /// Object of interface wl_shm_pool; maximum supported version: 3.
    /// ```xml
    /// <interface name="wl_shm_pool" version="3" />
    /// ```
    WlShmPool,
    /// Object of interface wl_shm; maximum supported version: 3.
    /// ```xml
    /// <interface name="wl_shm" version="3" />
    /// ```
    WlShm,
    /// Object of interface wl_buffer; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_buffer" version="1" frozen="true" />
    /// ```
    WlBuffer,
    /// Object of interface wl_data_offer; maximum supported version: 4.
    /// ```xml
    /// <interface name="wl_data_offer" version="4" />
    /// ```
    WlDataOffer,
    /// Object of interface wl_data_source; maximum supported version: 4.
    /// ```xml
    /// <interface name="wl_data_source" version="4" />
    /// ```
    WlDataSource,
    /// Object of interface wl_data_device; maximum supported version: 4.
    /// ```xml
    /// <interface name="wl_data_device" version="4" />
    /// ```
    WlDataDevice,
    /// Object of interface wl_data_device_manager; maximum supported version: 4.
    /// ```xml
    /// <interface name="wl_data_device_manager" version="4" />
    /// ```
    WlDataDeviceManager,
    /// Object of interface wl_shell; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_shell" version="1" />
    /// ```
    WlShell,
    /// Object of interface wl_shell_surface; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_shell_surface" version="1" />
    /// ```
    WlShellSurface,
    /// Object of interface wl_surface; maximum supported version: 7.
    /// ```xml
    /// <interface name="wl_surface" version="7" />
    /// ```
    WlSurface,
    /// Object of interface wl_seat; maximum supported version: 11.
    /// ```xml
    /// <interface name="wl_seat" version="11" />
    /// ```
    WlSeat,
    /// Object of interface wl_pointer; maximum supported version: 11.
    /// ```xml
    /// <interface name="wl_pointer" version="11" />
    /// ```
    WlPointer,
    /// Object of interface wl_keyboard; maximum supported version: 11.
    /// ```xml
    /// <interface name="wl_keyboard" version="11" />
    /// ```
    WlKeyboard,
    /// Object of interface wl_touch; maximum supported version: 11.
    /// ```xml
    /// <interface name="wl_touch" version="11" />
    /// ```
    WlTouch,
    /// Object of interface wl_output; maximum supported version: 4.
    /// ```xml
    /// <interface name="wl_output" version="4" />
    /// ```
    WlOutput,
    /// Object of interface wl_region; maximum supported version: 7.
    /// ```xml
    /// <interface name="wl_region" version="7" />
    /// ```
    WlRegion,
    /// Object of interface wl_subcompositor; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_subcompositor" version="1" />
    /// ```
    WlSubcompositor,
    /// Object of interface wl_subsurface; maximum supported version: 1.
    /// ```xml
    /// <interface name="wl_subsurface" version="1" />
    /// ```
    WlSubsurface,
    /// Object of interface wl_fixes; maximum supported version: 2.
    /// ```xml
    /// <interface name="wl_fixes" version="2" />
    /// ```
    WlFixes,
}
impl ObjectInteface {
    /// Returns the interface name defined in XML.
    pub fn name(self) -> &'static str {
        match self {
            Self::WlDisplay => "wl_display",
            Self::WlRegistry => "wl_registry",
            Self::WlCallback => "wl_callback",
            Self::WlCompositor => "wl_compositor",
            Self::WlShmPool => "wl_shm_pool",
            Self::WlShm => "wl_shm",
            Self::WlBuffer => "wl_buffer",
            Self::WlDataOffer => "wl_data_offer",
            Self::WlDataSource => "wl_data_source",
            Self::WlDataDevice => "wl_data_device",
            Self::WlDataDeviceManager => "wl_data_device_manager",
            Self::WlShell => "wl_shell",
            Self::WlShellSurface => "wl_shell_surface",
            Self::WlSurface => "wl_surface",
            Self::WlSeat => "wl_seat",
            Self::WlPointer => "wl_pointer",
            Self::WlKeyboard => "wl_keyboard",
            Self::WlTouch => "wl_touch",
            Self::WlOutput => "wl_output",
            Self::WlRegion => "wl_region",
            Self::WlSubcompositor => "wl_subcompositor",
            Self::WlSubsurface => "wl_subsurface",
            Self::WlFixes => "wl_fixes",
        }
    }
    /// Returns the highest supported version of this interface.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WlDisplay => 1,
            Self::WlRegistry => 1,
            Self::WlCallback => 1,
            Self::WlCompositor => 7,
            Self::WlShmPool => 3,
            Self::WlShm => 3,
            Self::WlBuffer => 1,
            Self::WlDataOffer => 4,
            Self::WlDataSource => 4,
            Self::WlDataDevice => 4,
            Self::WlDataDeviceManager => 4,
            Self::WlShell => 1,
            Self::WlShellSurface => 1,
            Self::WlSurface => 7,
            Self::WlSeat => 11,
            Self::WlPointer => 11,
            Self::WlKeyboard => 11,
            Self::WlTouch => 11,
            Self::WlOutput => 4,
            Self::WlRegion => 7,
            Self::WlSubcompositor => 1,
            Self::WlSubsurface => 1,
            Self::WlFixes => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wl_display" => Self::WlDisplay,
            "wl_registry" => Self::WlRegistry,
            "wl_callback" => Self::WlCallback,
            "wl_compositor" => Self::WlCompositor,
            "wl_shm_pool" => Self::WlShmPool,
            "wl_shm" => Self::WlShm,
            "wl_buffer" => Self::WlBuffer,
            "wl_data_offer" => Self::WlDataOffer,
            "wl_data_source" => Self::WlDataSource,
            "wl_data_device" => Self::WlDataDevice,
            "wl_data_device_manager" => Self::WlDataDeviceManager,
            "wl_shell" => Self::WlShell,
            "wl_shell_surface" => Self::WlShellSurface,
            "wl_surface" => Self::WlSurface,
            "wl_seat" => Self::WlSeat,
            "wl_pointer" => Self::WlPointer,
            "wl_keyboard" => Self::WlKeyboard,
            "wl_touch" => Self::WlTouch,
            "wl_output" => Self::WlOutput,
            "wl_region" => Self::WlRegion,
            "wl_subcompositor" => Self::WlSubcompositor,
            "wl_subsurface" => Self::WlSubsurface,
            "wl_fixes" => Self::WlFixes,
            _ => return None,
        };
        Some(interface)
    }
}
