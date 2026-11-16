//! Identifies Fifo interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpFifoManagerV1,
    WpFifoV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpFifoManagerV1 => "wp_fifo_manager_v1",
            Self::WpFifoV1 => "wp_fifo_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpFifoManagerV1 => 1,
            Self::WpFifoV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_fifo_manager_v1" => Self::WpFifoManagerV1,
            "wp_fifo_v1" => Self::WpFifoV1,
            _ => return None,
        };
        Some(interface)
    }
}
