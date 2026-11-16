//! Identifies Tablet interface types.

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
            Self::ZwpTabletManagerV2 => "zwp_tablet_manager_v2",
            Self::ZwpTabletSeatV2 => "zwp_tablet_seat_v2",
            Self::ZwpTabletToolV2 => "zwp_tablet_tool_v2",
            Self::ZwpTabletV2 => "zwp_tablet_v2",
            Self::ZwpTabletPadRingV2 => "zwp_tablet_pad_ring_v2",
            Self::ZwpTabletPadStripV2 => "zwp_tablet_pad_strip_v2",
            Self::ZwpTabletPadGroupV2 => "zwp_tablet_pad_group_v2",
            Self::ZwpTabletPadV2 => "zwp_tablet_pad_v2",
            Self::ZwpTabletPadDialV2 => "zwp_tablet_pad_dial_v2",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpTabletManagerV2 => 2,
            Self::ZwpTabletSeatV2 => 2,
            Self::ZwpTabletToolV2 => 2,
            Self::ZwpTabletV2 => 2,
            Self::ZwpTabletPadRingV2 => 2,
            Self::ZwpTabletPadStripV2 => 2,
            Self::ZwpTabletPadGroupV2 => 2,
            Self::ZwpTabletPadV2 => 2,
            Self::ZwpTabletPadDialV2 => 2,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_tablet_manager_v2" => Self::ZwpTabletManagerV2,
            "zwp_tablet_seat_v2" => Self::ZwpTabletSeatV2,
            "zwp_tablet_tool_v2" => Self::ZwpTabletToolV2,
            "zwp_tablet_v2" => Self::ZwpTabletV2,
            "zwp_tablet_pad_ring_v2" => Self::ZwpTabletPadRingV2,
            "zwp_tablet_pad_strip_v2" => Self::ZwpTabletPadStripV2,
            "zwp_tablet_pad_group_v2" => Self::ZwpTabletPadGroupV2,
            "zwp_tablet_pad_v2" => Self::ZwpTabletPadV2,
            "zwp_tablet_pad_dial_v2" => Self::ZwpTabletPadDialV2,
            _ => return None,
        };
        Some(interface)
    }
}
