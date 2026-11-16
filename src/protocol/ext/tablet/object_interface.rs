//! Identifies Tablet interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpTabletManagerV2,
    ZwpTabletSeatV2,
    ZwpTabletToolV2,
    ZwpTabletV2,
    ZwpTabletPadRingV2,
    ZwpTabletPadStripV2,
    ZwpTabletPadGroupV2,
    ZwpTabletPadV2,
    ZwpTabletPadDialV2,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpTabletManagerV2 => ZWP_TABLET_MANAGER_V2_NAME,
            Self::ZwpTabletSeatV2 => ZWP_TABLET_SEAT_V2_NAME,
            Self::ZwpTabletToolV2 => ZWP_TABLET_TOOL_V2_NAME,
            Self::ZwpTabletV2 => ZWP_TABLET_V2_NAME,
            Self::ZwpTabletPadRingV2 => ZWP_TABLET_PAD_RING_V2_NAME,
            Self::ZwpTabletPadStripV2 => ZWP_TABLET_PAD_STRIP_V2_NAME,
            Self::ZwpTabletPadGroupV2 => ZWP_TABLET_PAD_GROUP_V2_NAME,
            Self::ZwpTabletPadV2 => ZWP_TABLET_PAD_V2_NAME,
            Self::ZwpTabletPadDialV2 => ZWP_TABLET_PAD_DIAL_V2_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpTabletManagerV2 => ZWP_TABLET_MANAGER_V2_MAX_VERSION,
            Self::ZwpTabletSeatV2 => ZWP_TABLET_SEAT_V2_MAX_VERSION,
            Self::ZwpTabletToolV2 => ZWP_TABLET_TOOL_V2_MAX_VERSION,
            Self::ZwpTabletV2 => ZWP_TABLET_V2_MAX_VERSION,
            Self::ZwpTabletPadRingV2 => ZWP_TABLET_PAD_RING_V2_MAX_VERSION,
            Self::ZwpTabletPadStripV2 => ZWP_TABLET_PAD_STRIP_V2_MAX_VERSION,
            Self::ZwpTabletPadGroupV2 => ZWP_TABLET_PAD_GROUP_V2_MAX_VERSION,
            Self::ZwpTabletPadV2 => ZWP_TABLET_PAD_V2_MAX_VERSION,
            Self::ZwpTabletPadDialV2 => ZWP_TABLET_PAD_DIAL_V2_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_TABLET_MANAGER_V2_NAME => Self::ZwpTabletManagerV2,
            ZWP_TABLET_SEAT_V2_NAME => Self::ZwpTabletSeatV2,
            ZWP_TABLET_TOOL_V2_NAME => Self::ZwpTabletToolV2,
            ZWP_TABLET_V2_NAME => Self::ZwpTabletV2,
            ZWP_TABLET_PAD_RING_V2_NAME => Self::ZwpTabletPadRingV2,
            ZWP_TABLET_PAD_STRIP_V2_NAME => Self::ZwpTabletPadStripV2,
            ZWP_TABLET_PAD_GROUP_V2_NAME => Self::ZwpTabletPadGroupV2,
            ZWP_TABLET_PAD_V2_NAME => Self::ZwpTabletPadV2,
            ZWP_TABLET_PAD_DIAL_V2_NAME => Self::ZwpTabletPadDialV2,
            _ => return None,
        };
        Some(interface)
    }
}
