//! Defines interface types for this protocol.
use super::constants::*;

/// Identifies an interface independently of its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectInteface {
    ZxdgExporterV1,
    ZxdgImporterV1,
    ZxdgExportedV1,
    ZxdgImportedV1,
    ZxdgExporterV2,
    ZxdgImporterV2,
    ZxdgExportedV2,
    ZxdgImportedV2,
}
impl ObjectInteface {
    /// Returns the wire interface name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ZxdgExporterV1 => ZXDG_EXPORTER_V1_NAME,
            Self::ZxdgImporterV1 => ZXDG_IMPORTER_V1_NAME,
            Self::ZxdgExportedV1 => ZXDG_EXPORTED_V1_NAME,
            Self::ZxdgImportedV1 => ZXDG_IMPORTED_V1_NAME,
            Self::ZxdgExporterV2 => ZXDG_EXPORTER_V2_NAME,
            Self::ZxdgImporterV2 => ZXDG_IMPORTER_V2_NAME,
            Self::ZxdgExportedV2 => ZXDG_EXPORTED_V2_NAME,
            Self::ZxdgImportedV2 => ZXDG_IMPORTED_V2_NAME,
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZxdgExporterV1 => ZXDG_EXPORTER_V1_MAX_VERSION,
            Self::ZxdgImporterV1 => ZXDG_IMPORTER_V1_MAX_VERSION,
            Self::ZxdgExportedV1 => ZXDG_EXPORTED_V1_MAX_VERSION,
            Self::ZxdgImportedV1 => ZXDG_IMPORTED_V1_MAX_VERSION,
            Self::ZxdgExporterV2 => ZXDG_EXPORTER_V2_MAX_VERSION,
            Self::ZxdgImporterV2 => ZXDG_IMPORTER_V2_MAX_VERSION,
            Self::ZxdgExportedV2 => ZXDG_EXPORTED_V2_MAX_VERSION,
            Self::ZxdgImportedV2 => ZXDG_IMPORTED_V2_MAX_VERSION,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            ZXDG_EXPORTER_V1_NAME => Self::ZxdgExporterV1,
            ZXDG_IMPORTER_V1_NAME => Self::ZxdgImporterV1,
            ZXDG_EXPORTED_V1_NAME => Self::ZxdgExportedV1,
            ZXDG_IMPORTED_V1_NAME => Self::ZxdgImportedV1,
            ZXDG_EXPORTER_V2_NAME => Self::ZxdgExporterV2,
            ZXDG_IMPORTER_V2_NAME => Self::ZxdgImporterV2,
            ZXDG_EXPORTED_V2_NAME => Self::ZxdgExportedV2,
            ZXDG_IMPORTED_V2_NAME => Self::ZxdgImportedV2,
            _ => return None,
        };
        Some(interface)
    }
}
