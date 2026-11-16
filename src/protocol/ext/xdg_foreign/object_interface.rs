//! Defines interface types for this protocol.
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
            Self::ZxdgExporterV1 => "zxdg_exporter_v1",
            Self::ZxdgImporterV1 => "zxdg_importer_v1",
            Self::ZxdgExportedV1 => "zxdg_exported_v1",
            Self::ZxdgImportedV1 => "zxdg_imported_v1",
            Self::ZxdgExporterV2 => "zxdg_exporter_v2",
            Self::ZxdgImporterV2 => "zxdg_importer_v2",
            Self::ZxdgExportedV2 => "zxdg_exported_v2",
            Self::ZxdgImportedV2 => "zxdg_imported_v2",
        }
    }
    /// Returns the highest interface version supported by this library.
    pub fn max_version(self) -> u32 {
        match self {
            Self::ZxdgExporterV1 => 1,
            Self::ZxdgImporterV1 => 1,
            Self::ZxdgExportedV1 => 1,
            Self::ZxdgImportedV1 => 1,
            Self::ZxdgExporterV2 => 1,
            Self::ZxdgImporterV2 => 1,
            Self::ZxdgExportedV2 => 1,
            Self::ZxdgImportedV2 => 1,
        }
    }
    /// Resolves a known interface by its wire name.
    pub fn from_name(name: &str) -> Option<Self> {
        let interface = match name {
            "zxdg_exporter_v1" => Self::ZxdgExporterV1,
            "zxdg_importer_v1" => Self::ZxdgImporterV1,
            "zxdg_exported_v1" => Self::ZxdgExportedV1,
            "zxdg_imported_v1" => Self::ZxdgImportedV1,
            "zxdg_exporter_v2" => Self::ZxdgExporterV2,
            "zxdg_importer_v2" => Self::ZxdgImporterV2,
            "zxdg_exported_v2" => Self::ZxdgExportedV2,
            "zxdg_imported_v2" => Self::ZxdgImportedV2,
            _ => return None,
        };
        Some(interface)
    }
}
