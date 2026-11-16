//! Defines Presentation time object interface types.

/// Identifies a client object interface independently of its version.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    /// Object of interface `wp_presentation`; maximum supported version: 3.
    WpPresentation,
    /// Object of interface `wp_presentation_feedback`; maximum supported version: 3.
    WpPresentationFeedback,
}
impl ObjectInteface {
    /// Returns the interface name defined in XML.
    pub fn name(self) -> &'static str {
        match self {
            Self::WpPresentationFeedback => "wp_presentation_feedback",
            Self::WpPresentation => "wp_presentation",
        }
    }
    /// Returns the highest supported version of this interface.
    pub fn max_version(self) -> u32 {
        match self {
            Self::WpPresentationFeedback => 3,
            Self::WpPresentation => 3,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "wp_presentation_feedback" => Self::WpPresentationFeedback,
            "wp_presentation" => Self::WpPresentation,
            _ => return None,
        };
        Some(interface)
    }
}
