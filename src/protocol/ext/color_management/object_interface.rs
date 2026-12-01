//! Identifies Color management interface types.

use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    WpColorManagerV1,
    WpColorManagementOutputV1,
    WpColorManagementSurfaceV1,
    WpColorManagementSurfaceFeedbackV1,
    WpImageDescriptionCreatorIccV1,
    WpImageDescriptionCreatorParamsV1,
    WpImageDescriptionV1,
    WpImageDescriptionInfoV1,
    WpImageDescriptionReferenceV1,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpColorManagerV1 => WP_COLOR_MANAGER_V1_NAME,
            Self::WpColorManagementOutputV1 => WP_COLOR_MANAGEMENT_OUTPUT_V1_NAME,
            Self::WpColorManagementSurfaceV1 => WP_COLOR_MANAGEMENT_SURFACE_V1_NAME,
            Self::WpColorManagementSurfaceFeedbackV1 => {
                WP_COLOR_MANAGEMENT_SURFACE_FEEDBACK_V1_NAME
            }
            Self::WpImageDescriptionCreatorIccV1 => WP_IMAGE_DESCRIPTION_CREATOR_ICC_V1_NAME,
            Self::WpImageDescriptionCreatorParamsV1 => WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_NAME,
            Self::WpImageDescriptionV1 => WP_IMAGE_DESCRIPTION_V1_NAME,
            Self::WpImageDescriptionInfoV1 => WP_IMAGE_DESCRIPTION_INFO_V1_NAME,
            Self::WpImageDescriptionReferenceV1 => WP_IMAGE_DESCRIPTION_REFERENCE_V1_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpColorManagerV1 => WP_COLOR_MANAGER_V1_MAX_VERSION,
            Self::WpColorManagementOutputV1 => WP_COLOR_MANAGEMENT_OUTPUT_V1_MAX_VERSION,
            Self::WpColorManagementSurfaceV1 => WP_COLOR_MANAGEMENT_SURFACE_V1_MAX_VERSION,
            Self::WpColorManagementSurfaceFeedbackV1 => {
                WP_COLOR_MANAGEMENT_SURFACE_FEEDBACK_V1_MAX_VERSION
            }
            Self::WpImageDescriptionCreatorIccV1 => WP_IMAGE_DESCRIPTION_CREATOR_ICC_V1_MAX_VERSION,
            Self::WpImageDescriptionCreatorParamsV1 => {
                WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_MAX_VERSION
            }
            Self::WpImageDescriptionV1 => WP_IMAGE_DESCRIPTION_V1_MAX_VERSION,
            Self::WpImageDescriptionInfoV1 => WP_IMAGE_DESCRIPTION_INFO_V1_MAX_VERSION,
            Self::WpImageDescriptionReferenceV1 => WP_IMAGE_DESCRIPTION_REFERENCE_V1_FIXED_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            WP_COLOR_MANAGER_V1_NAME => Self::WpColorManagerV1,
            WP_COLOR_MANAGEMENT_OUTPUT_V1_NAME => Self::WpColorManagementOutputV1,
            WP_COLOR_MANAGEMENT_SURFACE_V1_NAME => Self::WpColorManagementSurfaceV1,
            WP_COLOR_MANAGEMENT_SURFACE_FEEDBACK_V1_NAME => {
                Self::WpColorManagementSurfaceFeedbackV1
            }
            WP_IMAGE_DESCRIPTION_CREATOR_ICC_V1_NAME => Self::WpImageDescriptionCreatorIccV1,
            WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_NAME => Self::WpImageDescriptionCreatorParamsV1,
            WP_IMAGE_DESCRIPTION_V1_NAME => Self::WpImageDescriptionV1,
            WP_IMAGE_DESCRIPTION_INFO_V1_NAME => Self::WpImageDescriptionInfoV1,
            WP_IMAGE_DESCRIPTION_REFERENCE_V1_NAME => Self::WpImageDescriptionReferenceV1,
            _ => return None,
        };
        Some(interface)
    }
}
