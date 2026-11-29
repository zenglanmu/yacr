#![allow(unused_imports, unused_macros)]
use super::*;

/// The registry may only advertise a writer it can actually run.
///
/// A key is in `exports` **iff** its descriptor declares an export
/// capability and the call produces real bytes; a refusal key's descriptor
/// declares none, and no key is both.
#[test]
pub(crate) fn every_export_key_matches_its_descriptor_capability() {
    let registry = ConnectorRegistry::builtin();
    let database = triangle_db();
    // IFC and SKP require a known source length unit; the other writers
    // accept `None`, so the shared job carries one metre.
    let units = cad_domain::UnitContext::from_meter();
    let job = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: Some(&units),
        space: cad_connector_core::ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    let settings = ExportSettings::default();
    let lanes = export_lanes(&registry);
    assert!(
        !lanes.is_empty(),
        "the production registry must wire at least one writer"
    );
    for (key, _) in &lanes {
        let descriptor = registry
            .descriptor(key)
            .expect("a registered lane has a descriptor");
        assert!(
            descriptor.export.is_some(),
            "{key} is a lane but its descriptor has no export capability"
        );
        let output = registry
            .export(key, &job, &settings)
            .unwrap_or_else(|error| panic!("{key} lane failed: {error:?}"));
        assert!(
            !output.bytes.is_empty(),
            "{key} advertised a writer but wrote no bytes"
        );
        // The report names the *descriptor* id, so the ASCII STL variant
        // (`stl-ascii`) reports `stl` like the binary key does.
        assert_eq!(output.report.connector, descriptor.id);
    }
    // Conversely, a declared capability must have a lane; a descriptor may
    // not advertise a writer nothing can dispatch to.
    for connector in &registry.connectors {
        if connector.descriptor.export.is_some() {
            assert!(
                !connector.exports.is_empty(),
                "{} declares an export capability but has no export lane",
                connector.descriptor.id
            );
        }
    }
}
/// Every writer lane must produce real bytes and a report naming its
/// descriptor. The byte prefixes are the container signatures this build's
/// readers recognise, so the smoke test would catch a lane wired to the wrong
/// exporter (for example `stl-ascii` writing binary STL).
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn every_writer_lane_writes_real_bytes_and_names_its_connector() {
    let registry = ConnectorRegistry::builtin();
    let database = triangle_db();
    let units = cad_domain::UnitContext::from_meter();
    let job = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: Some(&units),
        space: cad_connector_core::ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    let settings = ExportSettings::default();
    // (registry key, expected byte prefix)
    let cases: &[(&str, Option<&[u8]>)] = &[
        ("stl", None),
        ("stl-ascii", Some(b"solid ")),
        ("obj", None),
        ("ply", Some(b"ply")),
        ("off", Some(b"OFF")),
        ("ifc", Some(b"ISO-10303-21;")),
        ("skp", Some(&[0xFF, 0xFE, 0xFF])),
        // The two glTF containers are one connector: `glb` is the binary
        // `glTF` container, `gltf` the JSON object.
        ("glb", Some(b"glTF")),
        ("gltf", Some(b"{")),
    ];
    for (id, prefix) in cases {
        let descriptor = registry
            .descriptor(id)
            .unwrap_or_else(|| panic!("{id} has no descriptor"));
        let output = registry
            .export(id, &job, &settings)
            .unwrap_or_else(|error| panic!("{id} lane failed: {error:?}"));
        assert!(!output.bytes.is_empty(), "{id} wrote no bytes");
        assert_eq!(
            output.report.connector, descriptor.id,
            "{id} report must name the descriptor id"
        );
        assert_eq!(
            output.report.direction,
            cad_connector_core::ReportDirection::Export,
            "{id} must be an export report"
        );
        if let Some(prefix) = prefix {
            assert!(
                output.bytes.starts_with(prefix),
                "{id}: bytes must start with {prefix:?}"
            );
        }
    }
    // `stl-ascii` is a second key of the STL descriptor, not a descriptor.
    assert_eq!(registry.descriptor("stl-ascii").map(|d| d.id), Some("stl"));
}
#[cfg(feature = "formats-gltf")]
#[test]
pub(crate) fn a_glb_export_round_trips_through_the_registry_import() {
    // The writer and the reader are two lanes of one connector: the GLB it
    // writes must be claimed by the glTF import probe and come back as the
    // same single-triangle mesh (the frame rotation is applied once in each
    // direction).
    let registry = ConnectorRegistry::builtin();
    let database = triangle_db();
    let units = cad_domain::UnitContext::from_meter();
    let job = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: Some(&units),
        space: cad_connector_core::ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    let output = registry
        .export("glb", &job, &ExportSettings::default())
        .expect("the GLB writer is wired");
    assert_eq!(output.report.connector, "gltf");
    assert_eq!(registry.route(&output.bytes).map(|d| d.id), Some("gltf"));

    let drawing = registry
        .import(
            &request(output.bytes),
            &|| false,
            &cad_connector_core::NoopProgress,
        )
        .expect("the glTF lane imports the bytes it wrote");
    assert_eq!(
        drawing.database.entity_count(),
        1,
        "one triangle in, one mesh entity out"
    );
    let triangles: Vec<usize> = drawing
        .database
        .entities()
        .map(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::Mesh(mesh) => mesh.triangles.len(),
            other => panic!("expected a mesh, got {other:?}"),
        })
        .collect();
    assert_eq!(triangles, vec![1]);
}
#[cfg(feature = "formats-mesh")]
#[test]
pub(crate) fn registry_import_matches_the_probe_decision() {
    // The registry delegates to `Importer::import_with_progress`, so a
    // registry import and a direct adapter import agree on the fixture.
    let registry = ConnectorRegistry::builtin();
    let bytes = fixture("stl/synthetic-quad.stl");
    assert_eq!(registry.route(&bytes).map(|d| d.id), Some("stl"));
    let drawing = registry
        .import(
            &request(bytes),
            &|| false,
            &cad_connector_core::NoopProgress,
        )
        .expect("the STL lane imports");
    assert_eq!(drawing.database.entity_count(), 1);
}
#[test]
pub(crate) fn a_connector_descriptor_is_available_through_the_trait() {
    let exporter = AcadrustExporter::new(
        ExportFormat::DxfText,
        AcisVersion::default(),
        DxfTarget::default(),
    );
    // `descriptor` exists on both `Connector` and `Exporter`; the test names
    // the trait it is exercising.
    assert_eq!(Exporter::descriptor(&exporter).id, "dxf");
    assert_eq!(
        cad_connector_core::Connector::descriptor(&exporter).id,
        "dxf"
    );
    assert_eq!(exporter.format_id(), "dxf");
    let descriptor = Exporter::descriptor(&exporter);
    assert!(descriptor.extensions.contains(&"dxf"));
    let export = descriptor.export.expect("DXF declares an export direction");
    assert_eq!(export.level, FidelityLevel::L1);
    assert!(export.lossy, "a Save As is lossy");
    assert_eq!(
        descriptor
            .import
            .expect("DXF declares an import direction")
            .container,
        "dxf"
    );
    assert_eq!(descriptor.name_key, "connector.dxf.name");
}
/// Every registered descriptor must declare one of the two spec visibilities.
///
/// `cad-connector-core` owns the vocabulary but cannot depend on the format crates,
/// so the registry (this crate) is the only place the whole descriptor set can
/// be enumerated. The match is exhaustive on purpose: a third
/// [`cad_connector_core::SpecVisibility`] variant fails to compile here instead of
/// silently defaulting to "public".
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn every_registry_descriptor_declares_a_spec_visibility() {
    let registry = ConnectorRegistry::builtin();
    let mut seen = 0;
    for descriptor in registry.descriptors() {
        match descriptor.spec {
            cad_connector_core::SpecVisibility::Public => {}
            cad_connector_core::SpecVisibility::ReverseEngineered => {}
        }
        seen += 1;
    }
    assert_eq!(seen, 12, "every registered format is covered exactly once");
}
/// Pin the classification so a future edit cannot silently flip a format.
///
/// Reverse-engineered evidence (all in-repo):
/// * DWG — independent `acadrust` reader (`THIRD_PARTY_NOTICES.md`:3-5); writer
///   `docs/compatibility.md`:138 vendor/AutoCAD NOT VERIFIED;
/// * DGN — `cadkit-dgn` clean-room reader (`THIRD_PARTY_NOTICES.md`:11-12);
/// * SKP — `skpwright` clean-room reader (`cad-connector-skp/src/lib.rs`:3-6,
///   `THIRD_PARTY_NOTICES.md`:87);
/// * RVT — `rvt` clean-room reader (`THIRD_PARTY_NOTICES.md`:54-55,
///   `vendor/rvt/README.md`:116).
///
/// DXF stays public because the repository settles its ambiguities against
/// Autodesk's published DXF reference (`docs/adr/0017-dimension-family.md`:349,
/// `docs/hatch-gradient.md`:46).
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn spec_visibility_is_pinned_per_format() {
    use cad_connector_core::SpecVisibility;
    let registry = ConnectorRegistry::builtin();
    let expected = [
        ("dwg", SpecVisibility::ReverseEngineered),
        ("dgn", SpecVisibility::ReverseEngineered),
        ("skp", SpecVisibility::ReverseEngineered),
        ("rvt", SpecVisibility::ReverseEngineered),
        ("dxf", SpecVisibility::Public),
        ("step", SpecVisibility::Public),
        ("ifc", SpecVisibility::Public),
        ("gltf", SpecVisibility::Public),
        ("stl", SpecVisibility::Public),
        ("ply", SpecVisibility::Public),
        ("off", SpecVisibility::Public),
        ("obj", SpecVisibility::Public),
    ];
    for (id, spec) in expected {
        let descriptor = registry
            .descriptor(id)
            .unwrap_or_else(|| panic!("{id} is registered"));
        assert_eq!(descriptor.spec, spec, "{id} spec visibility");
    }

    let mut reverse: Vec<&str> = registry
        .descriptors()
        .filter(|descriptor| descriptor.spec == SpecVisibility::ReverseEngineered)
        .map(|descriptor| descriptor.id)
        .collect();
    reverse.sort_unstable();
    assert_eq!(reverse, ["dgn", "dwg", "rvt", "skp"]);
}
/// Only writers whose output no vendor producer has accepted are experimental.
#[test]
pub(crate) fn only_the_unverified_writers_are_experimental() {
    let registry = ConnectorRegistry::builtin();
    for descriptor in registry.descriptors() {
        let experimental = descriptor
            .export
            .map(|export| export.experimental)
            .unwrap_or(false);
        assert_eq!(
            experimental,
            matches!(descriptor.id, "dwg" | "skp"),
            "{} experimental export",
            descriptor.id
        );
    }
}
/// The `openedSource` projection (ADR-0041 D5): only a reverse-engineered
/// source produces an object, with the descriptor's own export capability.
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn the_opened_source_projection_names_the_connector_and_its_writer() {
    let registry = ConnectorRegistry::builtin();

    // A public-spec format never produces the wire object.
    for public in ["dxf", "step", "ifc", "gltf", "stl", "ply", "off", "obj"] {
        assert_eq!(
            registry.opened_source(Some(public)),
            None,
            "{public} is a published spec: no openedSource object"
        );
    }

    // Reverse-engineered readers without a writer.
    for read_only in ["dgn", "rvt"] {
        let source = registry
            .opened_source(Some(read_only))
            .unwrap_or_else(|| panic!("{read_only} is reverse engineered"));
        assert_eq!(source.connector, read_only);
        assert!(!source.can_write, "{read_only} has no writer in this build");
        assert!(
            !source.experimental,
            "{read_only} has no writer to be experimental"
        );
    }

    // DWG and SKP write, and both writers are unverified (experimental).
    for experimental in ["dwg", "skp"] {
        let source = registry
            .opened_source(Some(experimental))
            .unwrap_or_else(|| panic!("{experimental} is reverse engineered"));
        assert!(
            source.can_write,
            "{experimental} declares an export direction"
        );
        assert!(
            source.experimental,
            "{experimental}'s writer is not vendor-verified"
        );
        assert!(!source.spec_is_public());
    }

    // No connector (blank/New, `.ymodel`, direct adapter call) is absent.
    assert_eq!(registry.opened_source(None), None);
    // An id the registry does not know is never guessed into a provenance.
    assert_eq!(registry.opened_source(Some("unknown-format")), None);
}
