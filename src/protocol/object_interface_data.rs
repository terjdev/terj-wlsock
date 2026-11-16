//! Associates a protocol interface with a supported negotiated version.

use super::{ObjectInteface, core};

/// Stores an interface type and its supported negotiated version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectIntefaceData {
    version: u32,
    interface_type: ObjectInteface,
}

impl ObjectIntefaceData {
    /// Initial metadata for the display object on every connection.
    pub(crate) const DISPLAY: Self = Self {
        version: 1,
        interface_type: ObjectInteface::Core(core::ObjectInteface::WlDisplay),
    };

    /// Creates metadata, rejecting zero or unsupported interface versions.
    pub fn new(interface: ObjectInteface, version: u32) -> Option<Self> {
        (version > 0 && version <= interface.max_version()).then_some(Self {
            version,
            interface_type: interface,
        })
    }

    /// Returns the interface type without its negotiated version.
    pub fn interface_type(self) -> ObjectInteface {
        self.interface_type
    }

    /// Returns the interface's wire name.
    pub fn name(self) -> &'static str {
        self.interface_type.name()
    }

    /// Returns the negotiated object version.
    pub fn version(self) -> u32 {
        self.version
    }

    /// Returns the highest supported version of this interface.
    pub fn max_version(self) -> u32 {
        self.interface_type.max_version()
    }

    /// Resolves an interface name and validates its negotiated version.
    ///
    /// Returns `None` for unknown or disabled interfaces, zero versions, or
    /// versions above the interface's supported maximum.
    pub fn from_name(name: &str, version: u32) -> Option<Self> {
        Self::new(ObjectInteface::from_name(name)?, version)
    }
}
