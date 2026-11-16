//! Identifies Transient seat interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ExtTransientSeatManagerV1,
    ExtTransientSeatV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtTransientSeatManagerV1 => "ext_transient_seat_manager_v1",
            Self::ExtTransientSeatV1 => "ext_transient_seat_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ExtTransientSeatManagerV1 => 1,
            Self::ExtTransientSeatV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "ext_transient_seat_manager_v1" => Self::ExtTransientSeatManagerV1,
            "ext_transient_seat_v1" => Self::ExtTransientSeatV1,
            _ => return None,
        };
        Some(interface)
    }
}
