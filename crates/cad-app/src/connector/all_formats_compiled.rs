#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether this build compiled every format lane.
///
/// Hosts and contract tests read it to state capabilities; the shipped
/// `dom-canvas` artifact is the one build where it is `false`.
pub const ALL_FORMATS_COMPILED: bool = cfg!(feature = "formats-all");
/// The production acadrust reader. Not a `const`: it owns decode limits, so it
/// is built once on first use and shared for the process lifetime.
pub(crate) static ACADRUST: LazyLock<AcadrustImporter> = LazyLock::new(AcadrustImporter::new);
#[cfg(feature = "formats-skp")]
pub(crate) static SKP: SkpImporter = SkpImporter;
#[cfg(feature = "formats-dgn")]
pub(crate) static DGN: DgnImporter = DgnImporter;
#[cfg(feature = "formats-rvt")]
pub(crate) static RVT: RvtImporter = RvtImporter;
#[cfg(feature = "formats-step")]
pub(crate) static STEP: StepImporter = StepImporter;
#[cfg(feature = "formats-ifc")]
pub(crate) static IFC: IfcImporter = IfcImporter;
#[cfg(feature = "formats-gltf")]
pub(crate) static GLTF: GltfImporter = GltfImporter;
#[cfg(feature = "formats-mesh")]
pub(crate) static STL: StlImporter = StlImporter;
#[cfg(feature = "formats-mesh")]
pub(crate) static PLY: PlyImporter = PlyImporter;
#[cfg(feature = "formats-mesh")]
pub(crate) static OFF: OffImporter = OffImporter;
#[cfg(feature = "formats-mesh")]
pub(crate) static OBJ: ObjImporter = ObjImporter;
/// One import direction: the reader and the ordered probes that claim bytes for
/// it.
pub struct ImportLane {
    pub importer: &'static dyn Importer,
    /// `true` when this lane owns the bytes; an earlier probe's `true` shadows
    /// every later probe (across lanes, in connector order).
    ///
    /// Probes are bounded reads, not necessarily header-only: the DGN V8 probe
    /// reads the OLE compound-file directory, so callers of
    /// [`ConnectorRegistry::route`] must apply
    /// [`ImportRequest::limits`]`::max_file_bytes` first.
    pub probes: &'static [fn(&[u8]) -> bool],
}
/// One export direction: a registry key and its writer entry point.
pub struct ExportLane {
    /// The registry key (`"stl"` and `"stl-ascii"` are two keys of one
    /// descriptor), also the id the report is stamped with.
    pub format_id: &'static str,
    /// The writer, called with the concrete registry key so it can stamp the
    /// exact variant into its report instead of only the descriptor's default.
    pub export: fn(&'static str, &ExportJob<'_>, &ExportSettings) -> CadResult<ExportOutput>,
}
/// One format: its descriptor and the directions this build compiled for it.
///
/// `import` is `Some` **iff** the descriptor declares an import capability, and
/// `exports` is non-empty **iff** it declares an export capability. The registry
/// invariant tests pin both directions of that equivalence, so a lane cannot be
/// dropped or invented silently.
pub struct FormatConnector {
    pub descriptor: &'static ConnectorDescriptor,
    pub import: Option<ImportLane>,
    pub exports: &'static [ExportLane],
}
/// Every export key this product knows, whether or not this build compiles a
/// writer for it.
///
/// A slim build has no descriptor for a compiled-out format, but the key is
/// still a format the product supports elsewhere. Naming it here keeps STEP, DGN
/// and RVT from degrading to `export.unknown_format` when their writers are
/// compiled out.
pub const KNOWN_EXPORT_KEYS: &[&str] = &[
    "dxf",
    "dwg",
    "stl",
    "stl-ascii",
    "obj",
    "ply",
    "off",
    "ifc",
    "skp",
    "glb",
    "gltf",
    "step",
    "dgn",
    "rvt",
];
/// The stable refusal for an import format this build did not compile in.
///
/// `compiled` is the ids of the lanes the registry actually holds. The match is
/// exhaustive on purpose: a new [`DrawingFormat`] variant must fail to compile
/// here instead of silently falling through to a generic message. `Unknown` is
/// not a format, so it has no refusal.
pub fn absent_import_reason(format: DrawingFormat, compiled: &[&str]) -> Option<String> {
    let id = match format {
        DrawingFormat::Dwg => "dwg",
        DrawingFormat::Dxf => "dxf",
        DrawingFormat::Step => "step",
        DrawingFormat::Ifc => "ifc",
        DrawingFormat::Obj => "obj",
        DrawingFormat::Stl => "stl",
        DrawingFormat::Ply => "ply",
        DrawingFormat::Off => "off",
        DrawingFormat::Gltf => "gltf",
        DrawingFormat::Dgn => "dgn",
        DrawingFormat::Ole => "ole",
        DrawingFormat::Skp => "skp",
        DrawingFormat::Unknown => return None,
    };
    (!compiled.contains(&id)).then(|| format!("unsupported-runtime: import.{id}"))
}
/// The stable refusal for a known export key this build has no writer for.
///
/// A key in `compiled_keys` resolves to `None` (the lane is expected to run);
/// every other [`KNOWN_EXPORT_KEYS`] entry is `unsupported-runtime: export.<key>`.
/// An unknown key keeps the registry's `export.unknown_format` answer.
pub fn absent_export_reason(key: &str, compiled_keys: &[&str]) -> Option<String> {
    if compiled_keys.contains(&key) {
        return None;
    }
    KNOWN_EXPORT_KEYS
        .contains(&key)
        .then(|| format!("unsupported-runtime: export.{key}"))
}
/// The refusal for bytes no compiled lane claims.
///
/// A full build returns [`crate::import::UNSUPPORTED_INPUT`] verbatim, so the
/// message every carrier has always produced is unchanged. A slim build names
/// only the extensions it actually compiled in: telling a user about a format
/// this artifact cannot read would be a claim the build cannot honour.
pub fn unclaimed_input() -> &'static str {
    #[cfg(feature = "formats-all")]
    {
        crate::import::UNSUPPORTED_INPUT
    }
    #[cfg(not(feature = "formats-all"))]
    {
        static SLIM: LazyLock<String> = LazyLock::new(|| {
            let extensions: Vec<&str> = ConnectorRegistry::builtin()
                .descriptors()
                .flat_map(|descriptor| descriptor.extensions.iter().copied())
                .collect();
            format!(
                "input is not a supported drawing: this build reads only {}",
                extensions.join(", ")
            )
        });
        SLIM.as_str()
    }
}
/// Host-settable export choices.
///
/// This is `cad-app` state so the neutral contract never names an acadrust type.
/// The default is the pre-selector behaviour (`ACIS 7.0` in a `R2010` DXF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportSettings {
    pub acis_version: AcisVersion,
    pub dxf_target: DxfTarget,
}
/// The provenance of the connector that opened the current document (ADR-0041
/// D5), for the `cad_status.openedSource` notice.
///
/// Only a [`SpecVisibility::ReverseEngineered`] connector produces one: a
/// published-spec format has nothing to warn about, so the mapping in
/// [`ConnectorRegistry::opened_source`] returns `None` for it and the wire key
/// is omitted. `can_write`/`experimental` are the descriptor's own export
/// capability — never inferred from the file extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenedSource {
    /// The stable registry connector id (`"dwg"`, `"dgn"`, `"skp"`, `"rvt"`).
    pub connector: &'static str,
    /// The format's spec visibility (always ReverseEngineered for a `Some`).
    pub spec: SpecVisibility,
    /// Whether the connector declares an export direction (ADR-0041 D1).
    pub can_write: bool,
    /// Whether that writer is unverified/experimental (ADR-0041 D1).
    pub experimental: bool,
}
impl OpenedSource {
    /// Whether the format's specification is published (never `true` for a
    /// value this host produces: a public source yields no `openedSource`).
    ///
    /// Exposes the classification to the wire layer without making it depend on
    /// `cad-connector-core` just to name the enum.
    pub fn spec_is_public(&self) -> bool {
        matches!(self.spec, SpecVisibility::Public)
    }
}
/// The ordered connector table used by every carrier.
pub struct ConnectorRegistry {
    /// One entry per format, in the order imports are decided in.
    pub(crate) connectors: Vec<FormatConnector>,
}
