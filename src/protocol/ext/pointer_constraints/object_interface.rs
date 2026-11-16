//! Defines interface types for this protocol.
/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpPointerConstraintsV1,
    ZwpLockedPointerV1,
    ZwpConfinedPointerV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpPointerConstraintsV1 => "zwp_pointer_constraints_v1",
            Self::ZwpLockedPointerV1 => "zwp_locked_pointer_v1",
            Self::ZwpConfinedPointerV1 => "zwp_confined_pointer_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpPointerConstraintsV1 => 1,
            Self::ZwpLockedPointerV1 => 1,
            Self::ZwpConfinedPointerV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_pointer_constraints_v1" => Self::ZwpPointerConstraintsV1,
            "zwp_locked_pointer_v1" => Self::ZwpLockedPointerV1,
            "zwp_confined_pointer_v1" => Self::ZwpConfinedPointerV1,
            _ => return None,
        };
        Some(interface)
    }
}
