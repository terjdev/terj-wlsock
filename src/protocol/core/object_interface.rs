//! Defines core Wayland object interface types.

use super::constants::*;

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
            Self::WlDisplay => WL_DISPLAY_NAME,
            Self::WlRegistry => WL_REGISTRY_NAME,
            Self::WlCallback => WL_CALLBACK_NAME,
            Self::WlCompositor => WL_COMPOSITOR_NAME,
            Self::WlShmPool => WL_SHM_POOL_NAME,
            Self::WlShm => WL_SHM_NAME,
            Self::WlBuffer => WL_BUFFER_NAME,
            Self::WlDataOffer => WL_DATA_OFFER_NAME,
            Self::WlDataSource => WL_DATA_SOURCE_NAME,
            Self::WlDataDevice => WL_DATA_DEVICE_NAME,
            Self::WlDataDeviceManager => WL_DATA_DEVICE_MANAGER_NAME,
            Self::WlShell => WL_SHELL_NAME,
            Self::WlShellSurface => WL_SHELL_SURFACE_NAME,
            Self::WlSurface => WL_SURFACE_NAME,
            Self::WlSeat => WL_SEAT_NAME,
            Self::WlPointer => WL_POINTER_NAME,
            Self::WlKeyboard => WL_KEYBOARD_NAME,
            Self::WlTouch => WL_TOUCH_NAME,
            Self::WlOutput => WL_OUTPUT_NAME,
            Self::WlRegion => WL_REGION_NAME,
            Self::WlSubcompositor => WL_SUBCOMPOSITOR_NAME,
            Self::WlSubsurface => WL_SUBSURFACE_NAME,
            Self::WlFixes => WL_FIXES_NAME,
        }
    }
    /// Returns the highest supported version of this interface.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WlDisplay => WL_DISPLAY_FIXED_VERSION,
            Self::WlRegistry => WL_REGISTRY_MAX_VERSION,
            Self::WlCallback => WL_CALLBACK_FIXED_VERSION,
            Self::WlCompositor => WL_COMPOSITOR_MAX_VERSION,
            Self::WlShmPool => WL_SHM_POOL_MAX_VERSION,
            Self::WlShm => WL_SHM_MAX_VERSION,
            Self::WlBuffer => WL_BUFFER_FIXED_VERSION,
            Self::WlDataOffer => WL_DATA_OFFER_MAX_VERSION,
            Self::WlDataSource => WL_DATA_SOURCE_MAX_VERSION,
            Self::WlDataDevice => WL_DATA_DEVICE_MAX_VERSION,
            Self::WlDataDeviceManager => WL_DATA_DEVICE_MANAGER_MAX_VERSION,
            Self::WlShell => WL_SHELL_MAX_VERSION,
            Self::WlShellSurface => WL_SHELL_SURFACE_MAX_VERSION,
            Self::WlSurface => WL_SURFACE_MAX_VERSION,
            Self::WlSeat => WL_SEAT_MAX_VERSION,
            Self::WlPointer => WL_POINTER_MAX_VERSION,
            Self::WlKeyboard => WL_KEYBOARD_MAX_VERSION,
            Self::WlTouch => WL_TOUCH_MAX_VERSION,
            Self::WlOutput => WL_OUTPUT_MAX_VERSION,
            Self::WlRegion => WL_REGION_MAX_VERSION,
            Self::WlSubcompositor => WL_SUBCOMPOSITOR_MAX_VERSION,
            Self::WlSubsurface => WL_SUBSURFACE_MAX_VERSION,
            Self::WlFixes => WL_FIXES_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WL_DISPLAY_NAME => Self::WlDisplay,
            WL_REGISTRY_NAME => Self::WlRegistry,
            WL_CALLBACK_NAME => Self::WlCallback,
            WL_COMPOSITOR_NAME => Self::WlCompositor,
            WL_SHM_POOL_NAME => Self::WlShmPool,
            WL_SHM_NAME => Self::WlShm,
            WL_BUFFER_NAME => Self::WlBuffer,
            WL_DATA_OFFER_NAME => Self::WlDataOffer,
            WL_DATA_SOURCE_NAME => Self::WlDataSource,
            WL_DATA_DEVICE_NAME => Self::WlDataDevice,
            WL_DATA_DEVICE_MANAGER_NAME => Self::WlDataDeviceManager,
            WL_SHELL_NAME => Self::WlShell,
            WL_SHELL_SURFACE_NAME => Self::WlShellSurface,
            WL_SURFACE_NAME => Self::WlSurface,
            WL_SEAT_NAME => Self::WlSeat,
            WL_POINTER_NAME => Self::WlPointer,
            WL_KEYBOARD_NAME => Self::WlKeyboard,
            WL_TOUCH_NAME => Self::WlTouch,
            WL_OUTPUT_NAME => Self::WlOutput,
            WL_REGION_NAME => Self::WlRegion,
            WL_SUBCOMPOSITOR_NAME => Self::WlSubcompositor,
            WL_SUBSURFACE_NAME => Self::WlSubsurface,
            WL_FIXES_NAME => Self::WlFixes,
            _ => return None,
        };
        Some(interface)
    }
}
