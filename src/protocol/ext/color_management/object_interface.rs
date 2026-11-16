//! Identifies Color management interface types.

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
            Self::WpColorManagerV1 => "wp_color_manager_v1",
            Self::WpColorManagementOutputV1 => "wp_color_management_output_v1",
            Self::WpColorManagementSurfaceV1 => "wp_color_management_surface_v1",
            Self::WpColorManagementSurfaceFeedbackV1 => "wp_color_management_surface_feedback_v1",
            Self::WpImageDescriptionCreatorIccV1 => "wp_image_description_creator_icc_v1",
            Self::WpImageDescriptionCreatorParamsV1 => "wp_image_description_creator_params_v1",
            Self::WpImageDescriptionV1 => "wp_image_description_v1",
            Self::WpImageDescriptionInfoV1 => "wp_image_description_info_v1",
            Self::WpImageDescriptionReferenceV1 => "wp_image_description_reference_v1",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpColorManagerV1 => 3,
            Self::WpColorManagementOutputV1 => 3,
            Self::WpColorManagementSurfaceV1 => 3,
            Self::WpColorManagementSurfaceFeedbackV1 => 3,
            Self::WpImageDescriptionCreatorIccV1 => 3,
            Self::WpImageDescriptionCreatorParamsV1 => 3,
            Self::WpImageDescriptionV1 => 3,
            Self::WpImageDescriptionInfoV1 => 3,
            Self::WpImageDescriptionReferenceV1 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_color_manager_v1" => Self::WpColorManagerV1,
            "wp_color_management_output_v1" => Self::WpColorManagementOutputV1,
            "wp_color_management_surface_v1" => Self::WpColorManagementSurfaceV1,
            "wp_color_management_surface_feedback_v1" => Self::WpColorManagementSurfaceFeedbackV1,
            "wp_image_description_creator_icc_v1" => Self::WpImageDescriptionCreatorIccV1,
            "wp_image_description_creator_params_v1" => Self::WpImageDescriptionCreatorParamsV1,
            "wp_image_description_v1" => Self::WpImageDescriptionV1,
            "wp_image_description_info_v1" => Self::WpImageDescriptionInfoV1,
            "wp_image_description_reference_v1" => Self::WpImageDescriptionReferenceV1,
            _ => return None,
        };
        Some(interface)
    }
}
