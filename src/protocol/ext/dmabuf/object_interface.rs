//! Identifies Linux DMA-BUF interface types.

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZwpLinuxDmabufV1,
    ZwpLinuxBufferParamsV1,
    ZwpLinuxDmabufFeedbackV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZwpLinuxDmabufV1 => "zwp_linux_dmabuf_v1",
            Self::ZwpLinuxBufferParamsV1 => "zwp_linux_buffer_params_v1",
            Self::ZwpLinuxDmabufFeedbackV1 => "zwp_linux_dmabuf_feedback_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpLinuxDmabufV1 => 6,
            Self::ZwpLinuxBufferParamsV1 => 6,
            Self::ZwpLinuxDmabufFeedbackV1 => 6,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zwp_linux_dmabuf_v1" => Self::ZwpLinuxDmabufV1,
            "zwp_linux_buffer_params_v1" => Self::ZwpLinuxBufferParamsV1,
            "zwp_linux_dmabuf_feedback_v1" => Self::ZwpLinuxDmabufFeedbackV1,
            _ => return None,
        };
        Some(interface)
    }
}
