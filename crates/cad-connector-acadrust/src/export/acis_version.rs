#![allow(unused_imports, unused_macros)]
use super::*;

/// The ACIS payload version this exporter writes.
///
/// `V7_0` (SAT/SAB version number 700) is the historical default and the only
/// payload version this exporter wrote before the selector existed. `V21_0`
/// (21800) is ShapeManager's ASM encoding: `SabWriter` switches its terminator
/// and ShapeManager flag bits, and a DXF can only carry it as a binary SAB blob
/// in `ACDSDATA` (AC1027 / R2013 or later).
///
/// The version changes the **encoding** of the payload, never which bodies are
/// writable: the planar single-shell subset and every `acis.*` refusal code are
/// the same for both versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AcisVersion {
    /// ACIS 7.0 / SAT version 700 (inline SAT text before R2013, SAB after).
    #[default]
    #[serde(rename = "7.0")]
    V7_0,
    /// ACIS 21.0 / ASM version 21800 (SAB only, `ACDSDATA` in a DXF).
    #[serde(rename = "21.0")]
    V21_0,
}
impl AcisVersion {
    /// The `acadrust` SAT version this choice writes.
    ///
    /// ACIS 21.0's header number is `21800`, i.e. `SatVersion` fields
    /// `(218, 0, 0)`. Upstream's `SatVersion::V21_0` constant is `(21, 0, 0)`
    /// whose `sat_version_number()` is `2100` — below the `>= 21800` threshold
    /// `SabWriter` uses to select the ASM encoding — so the ASM header is built
    /// from the documented number instead of that constant.
    pub fn sat_version(self) -> SatVersion {
        match self {
            AcisVersion::V7_0 => SatVersion::V7_0,
            AcisVersion::V21_0 => SatVersion::from_sat_number(21800),
        }
    }

    /// The SAT/SAB header version number (700 / 21800).
    pub fn number(self) -> u32 {
        self.sat_version().sat_version_number()
    }

    /// The wire/UI label (`"7.0"` / `"21.0"`): also the persisted token.
    pub fn label(self) -> &'static str {
        match self {
            AcisVersion::V7_0 => "7.0",
            AcisVersion::V21_0 => "21.0",
        }
    }
}
/// The DXF container version the exporter writes (`$ACADVER`).
///
/// AC1024 (R2010) is the historical default and carries an ACIS 7.0 payload as
/// inline SAT text. AC1027 (R2013) and AC1032 (R2018) carry **any** ACIS payload
/// as a binary SAB blob in the `ACDSDATA` section, which is what makes an ASM
/// 21800 payload expressible at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DxfTarget {
    /// R2010 / AC1024.
    #[default]
    #[serde(rename = "2010")]
    R2010,
    /// R2013 / AC1027.
    #[serde(rename = "2013")]
    R2013,
    /// R2018 / AC1032.
    #[serde(rename = "2018")]
    R2018,
}
impl DxfTarget {
    /// The `acadrust` DXF version this choice writes.
    pub fn dxf_version(self) -> DxfVersion {
        match self {
            DxfTarget::R2010 => DxfVersion::AC1024,
            DxfTarget::R2013 => DxfVersion::AC1027,
            DxfTarget::R2018 => DxfVersion::AC1032,
        }
    }

    /// The wire/UI label (`"2010"` / `"2013"` / `"2018"`): also the persisted
    /// token.
    pub fn label(self) -> &'static str {
        match self {
            DxfTarget::R2010 => "2010",
            DxfTarget::R2013 => "2013",
            DxfTarget::R2018 => "2018",
        }
    }

    /// Whether this container stores ACIS modeler geometry as a binary SAB blob
    /// in `ACDSDATA` (`AC1027`/R2013 and later) instead of inline SAT text.
    pub fn stores_sab(self) -> bool {
        self != DxfTarget::R2010
    }
}
/// The host-settable export choices (ACIS payload version + DXF container).
///
/// Deliberately **not** document state: this is a Save-As option, so it never
/// touches `cad-db`, has no revision and no history record. The default is the
/// pre-selector behaviour (`ACIS 7.0` in a `R2010` DXF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportOptions {
    pub acis_version: AcisVersion,
    pub dxf_target: DxfTarget,
}
/// A lossy Save As export request.
///
/// v1 exports model space only. The bytes are ASCII DXF text
/// ([`ExportFormat::DxfText`]) or experimental binary DWG
/// ([`ExportFormat::Dwg`]).
pub struct ExportRequest<'a> {
    pub database: &'a DrawingDatabase,
    pub document_id: DocumentId,
    pub space: ExportSpace,
    pub format: ExportFormat,
    pub limits: ExportLimits,
    /// The source unit context (from the host `Document`). `None` leaves
    /// `$INSUNITS` at Unitless and adds a note; coordinates are never rescaled.
    pub units: Option<UnitContext>,
    /// The ACIS payload version to write (SAT/SAB header version 700 / 21800).
    pub acis_version: AcisVersion,
    /// The DXF container version (`$ACADVER`). A DWG is always AC1032 because
    /// the DWG writer derives its version from the document; a `Dwg` request
    /// with any other target is refused with `export.dwg_version_fixed`.
    pub dxf_target: DxfTarget,
}
/// Reverse-map `request.database` to DXF or DWG bytes plus an explicit report.
pub fn export(request: &ExportRequest<'_>) -> CadResult<(Vec<u8>, ExportReport)> {
    export_with_constraints(request, &[])
}
