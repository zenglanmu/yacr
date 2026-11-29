#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(feature = "formats-step")]
pub(crate) fn is_step(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Step)
}
/// The glTF lane asks the adapter's own sniffer: it already owns the exact GLB
/// header and JSON-object rules, so the registry cannot drift from the reader.
#[cfg(feature = "formats-gltf")]
pub(crate) fn is_gltf(bytes: &[u8]) -> bool {
    cad_connector_gltf::sniff(bytes)
}
#[cfg(feature = "formats-mesh")]
pub(crate) fn is_stl(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Stl)
}
#[cfg(feature = "formats-mesh")]
pub(crate) fn is_ply(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Ply)
}
#[cfg(feature = "formats-mesh")]
pub(crate) fn is_off(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Off)
}
#[cfg(feature = "formats-mesh")]
pub(crate) fn is_obj(bytes: &[u8]) -> bool {
    matches!(detect_format(bytes), DrawingFormat::Obj)
}
/// DXF through the shared contract.
pub(crate) fn export_dxf(
    format_id: &'static str,
    job: &ExportJob<'_>,
    settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    AcadrustExporter::new(
        ExportFormat::DxfText,
        settings.acis_version,
        settings.dxf_target,
    )
    .export(format_id, job)
}
/// DWG through the shared contract.
///
/// A DWG is always AC1032 by the upstream writer, whose version comes from the
/// document; the configured DXF container is a DXF-only choice, so the request
/// names `R2018` exactly as the host does today instead of asking the writer for
/// a version it would ignore.
pub(crate) fn export_dwg(
    format_id: &'static str,
    job: &ExportJob<'_>,
    settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    AcadrustExporter::new(ExportFormat::Dwg, settings.acis_version, DxfTarget::R2018)
        .export(format_id, job)
}
/// One neutral-mesh writer lane.
///
/// The exporter is built per call: it holds only the descriptor reference, so
/// there is no state to cache and no way to dispatch to the wrong container.
#[cfg(feature = "formats-mesh")]
pub(crate) fn export_mesh(
    format: MeshFormat,
    descriptor: &'static ConnectorDescriptor,
    format_id: &'static str,
    job: &ExportJob<'_>,
) -> CadResult<ExportOutput> {
    MeshExporter::new(format, descriptor).export(format_id, job)
}
/// Binary STL (`stl`).
#[cfg(feature = "formats-mesh")]
pub(crate) fn export_stl_binary(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_mesh(MeshFormat::StlBinary, &DESCRIPTOR_STL, format_id, job)
}
/// ASCII STL (`stl-ascii`, a second key of the STL descriptor).
#[cfg(feature = "formats-mesh")]
pub(crate) fn export_stl_ascii(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_mesh(MeshFormat::StlAscii, &DESCRIPTOR_STL, format_id, job)
}
/// Wavefront OBJ.
#[cfg(feature = "formats-mesh")]
pub(crate) fn export_obj(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_mesh(MeshFormat::Obj, &DESCRIPTOR_OBJ, format_id, job)
}
/// Binary little-endian PLY.
#[cfg(feature = "formats-mesh")]
pub(crate) fn export_ply(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_mesh(MeshFormat::Ply, &DESCRIPTOR_PLY, format_id, job)
}
/// ASCII OFF/COFF.
#[cfg(feature = "formats-mesh")]
pub(crate) fn export_off(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_mesh(MeshFormat::Off, &DESCRIPTOR_OFF, format_id, job)
}
/// IFC4 (`IfcTriangulatedFaceSet`) through the shared contract.
#[cfg(feature = "formats-ifc")]
pub(crate) fn export_ifc(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    IfcExporter::new(&DESCRIPTOR_IFC).export(format_id, job)
}
/// SketchUp 2026/2027 container through the shared contract.
#[cfg(feature = "formats-skp")]
pub(crate) fn export_skp(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    SkpExporter::new(&DESCRIPTOR_SKP).export(format_id, job)
}
/// Binary glTF (`glb`).
#[cfg(feature = "formats-gltf")]
pub(crate) fn export_glb(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_gltf_container(GltfContainer::Glb, format_id, job)
}
/// JSON glTF (`gltf`, buffer embedded as a base64 data URI).
#[cfg(feature = "formats-gltf")]
pub(crate) fn export_gltf(
    format_id: &'static str,
    job: &ExportJob<'_>,
    _settings: &ExportSettings,
) -> CadResult<ExportOutput> {
    export_gltf_container(GltfContainer::Gltf, format_id, job)
}
/// One glTF container lane. Built per call like the mesh writers: the exporter
/// holds only the container and the descriptor reference.
#[cfg(feature = "formats-gltf")]
pub(crate) fn export_gltf_container(
    container: GltfContainer,
    format_id: &'static str,
    job: &ExportJob<'_>,
) -> CadResult<ExportOutput> {
    GltfExporter::new(container, &DESCRIPTOR_GLTF).export(format_id, job)
}
