//! Identifies Linux DMA-BUF interface types.

use super::constants::*;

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
            Self::ZwpLinuxDmabufV1 => ZWP_LINUX_DMABUF_V1_NAME,
            Self::ZwpLinuxBufferParamsV1 => ZWP_LINUX_BUFFER_PARAMS_V1_NAME,
            Self::ZwpLinuxDmabufFeedbackV1 => ZWP_LINUX_DMABUF_FEEDBACK_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZwpLinuxDmabufV1 => ZWP_LINUX_DMABUF_V1_MAX_VERSION,
            Self::ZwpLinuxBufferParamsV1 => ZWP_LINUX_BUFFER_PARAMS_V1_MAX_VERSION,
            Self::ZwpLinuxDmabufFeedbackV1 => ZWP_LINUX_DMABUF_FEEDBACK_V1_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZWP_LINUX_DMABUF_V1_NAME => Self::ZwpLinuxDmabufV1,
            ZWP_LINUX_BUFFER_PARAMS_V1_NAME => Self::ZwpLinuxBufferParamsV1,
            ZWP_LINUX_DMABUF_FEEDBACK_V1_NAME => Self::ZwpLinuxDmabufFeedbackV1,
            _ => return None,
        };
        Some(interface)
    }
}
