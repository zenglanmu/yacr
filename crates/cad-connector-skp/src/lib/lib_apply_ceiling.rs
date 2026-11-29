#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn apply_ceiling(capabilities: &mut [EntityCapability], ceiling: SupportStatus) {
    for capability in capabilities {
        capability.read = weaker(capability.read, ceiling);
        capability.semantic = weaker(capability.semantic, ceiling);
        capability.render = weaker(capability.render, ceiling);
        capability.pick = weaker(capability.pick, ceiling);
        // Never force the MEASURE claim to a fixed status: the import has
        // already decided it (Unsupported for triangle-only carriers, Partial
        // for stored display edges), and the release ceiling can only narrow
        // it (Partial + Unverified → Unverified). Unsupported stays Unsupported.
        capability.measure = weaker(capability.measure, ceiling);
    }
}
pub(crate) fn weaker(left: SupportStatus, right: SupportStatus) -> SupportStatus {
    let rank = |status: &SupportStatus| match status {
        SupportStatus::Verified => 4,
        SupportStatus::Partial => 3,
        SupportStatus::Unverified => 2,
        SupportStatus::Unsupported => 1,
        SupportStatus::NotImplemented => 0,
    };
    if rank(&left) <= rank(&right) {
        left
    } else {
        right
    }
}
pub(crate) fn record_version(import: &mut MeshImport, model: &skpwright::Model) {
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_VERSION.into(),
            message: format!(
                "SketchUp {} ({:?} container){}; coordinates in metres, +Z up",
                model.version,
                model.container,
                model
                    .model_guid
                    .as_ref()
                    .map(|guid| format!(", model GUID {guid}"))
                    .unwrap_or_default()
            ),
        },
        None,
    );
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_UNITS_METRES.into(),
            message: "skpwright reports run vertices and node translations in metres; the \
                      drawing unit context is derived from the metre."
                .into(),
        },
        None,
    );
}
pub(crate) fn record_document(import: &mut MeshImport, stats: &SkpStats) {
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_DOCUMENT.into(),
            message: format!(
                "{} run(s), {} placed, {} scene node(s), {} face(s) emitted ({} textured), {} \
                 edge record(s) with {} stored segment(s) ({} face boundary, {} standalone wire, \
                 {} skipped, {} stored on a preview body, {} drawn by a mesh's derived boundary), \
                 {} material(s), {} tag(s) ({} textured), {} textured group(s)",
                stats.runs,
                stats.placed_runs,
                stats.nodes,
                stats.faces_emitted,
                stats.textured_faces,
                stats.edges.records,
                stats.edges.emitted,
                stats.edges.boundary,
                stats.edges.wire,
                stats.edges.skipped(),
                stats.edges.covered_by_body,
                stats.edges.covered_by_mesh,
                stats.materials,
                stats.layers,
                stats.textured_materials,
                stats.textured_groups
            ),
        },
        None,
    );
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_LAYERS_FLATTENED.into(),
            message: format!(
                "{} SketchUp tag(s) are flattened onto layer 0; tag visibility is honoured, tag \
                 names and colours are not carried.",
                stats.layers
            ),
        },
        None,
    );
    if stats.hidden_instances_pruned
        + stats.layer_instances_pruned
        + stats.hidden_faces_skipped
        + stats.invisible_layer_faces_skipped
        + stats.edges.hidden_skipped
        + stats.edges.soft_skipped
        + stats.edges.invisible_layer_skipped
        > 0
    {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_HIDDEN_PRUNED.into(),
                message: format!(
                    "WYSIWYG pruning: {} hidden instance(s), {} instance(s) on invisible tags, \
                     {} hidden face(s), {} face(s) on invisible tags, {} hidden edge(s), {} soft \
                     edge(s), {} edge(s) on invisible tags",
                    stats.hidden_instances_pruned,
                    stats.layer_instances_pruned,
                    stats.hidden_faces_skipped,
                    stats.invisible_layer_faces_skipped,
                    stats.edges.hidden_skipped,
                    stats.edges.soft_skipped,
                    stats.edges.invisible_layer_skipped
                ),
            },
            None,
        );
    }
}
/// Edge records: what was stored, what the flags mean, and what is not modelled.
pub(crate) fn record_edges(import: &mut MeshImport, stats: &SkpStats) {
    let edges = &stats.edges;
    if edges.records == 0 {
        return;
    }
    // A plain visible record has no story to tell: the note is emitted only when
    // a record really carried a flag this preview cannot model, or when malformed
    // records were dropped (zero-length/collapsed and unresolved-index). The
    // document totals stay in `import.skp.document`; this note explains them.
    if edges.flag_records > 0 || edges.zero_length_skipped > 0 || edges.index_skipped > 0 {
        let mut message = if edges.flag_records > 0 {
            format!(
                "{} of {} edge record(s) carry a flag or semantic this preview does not \
                 model: soft/hidden/invisible-tag edges are pruned ({} pruned here); `smooth` \
                 edges keep no smoothed normals; a per-edge material selects the wire group \
                 colour only (a face-boundary edge keeps its group's colour); edge layer \
                 colour and cast/receive-shadow flags are not carried.",
                edges.flag_records,
                edges.records,
                edges.hidden_skipped + edges.soft_skipped + edges.invisible_layer_skipped,
            )
        } else {
            "Malformed edge records are dropped, not approximated.".to_string()
        };
        message.push_str(&format!(
            " {} zero-length or collapsed and {} unresolved-index record(s) are dropped.",
            edges.zero_length_skipped, edges.index_skipped
        ));
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_EDGE_FLAGS_NOT_MODELED.into(),
                message,
            },
            None,
        );
    }
    if edges.curves_flattened > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_EDGE_CURVES_FLATTENED.into(),
                message: format!(
                    "{} stored edge segment(s) belong to a SketchUp curve; each is stored as the \
                     chord between its two endpoints, not as an arc.",
                    edges.curves_flattened
                ),
            },
            None,
        );
    }
    if edges.groups_without_records > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_GROUPS_WITHOUT_EDGE_RECORDS.into(),
                message: format!(
                    "{} material group(s) kept the plain mesh carrier because {} visible face-ring \
                     segment(s) have no MeshEdge record; their wireframe is the triangulated \
                     surface boundary (ADR-0045), not the source's own edges.",
                    edges.groups_without_records, edges.unrecorded_boundary_segments
                ),
            },
            None,
        );
    }
    if edges.groups_empty_boundary > 0 {
        // Complete records, empty visible set: the group fell back to the mesh
        // carrier. That is a real loss of the source's edges, not a silent
        // degradation, so it is named and marks the import Partial.
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_EDGES_HIDDEN_FALLBACK.into(),
                message: format!(
                    "{} material group(s) had a complete MeshEdge record set but every boundary \
                     record was hidden, soft or on an invisible tag, so they kept the plain mesh \
                     carrier; their wireframe is the triangulated surface boundary (ADR-0045), \
                     not the source's own hidden edges.",
                    edges.groups_empty_boundary
                ),
            },
            Some(
                "some SketchUp groups fell back to the mesh carrier because every boundary \
                 edge record was hidden, soft or on an invisible tag"
                    .into(),
            ),
        );
    }
}
pub(crate) fn record_losses(import: &mut MeshImport, stats: &SkpStats) {
    if stats.external_textures > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_TEXTURE_UNAVAILABLE.into(),
                message: format!(
                    "{} textured material(s) reference an image file outside the model; those \
                     images are not in the .skp, so the affected faces keep the material's \
                     average colour.",
                    stats.external_textures
                ),
            },
            Some("a SketchUp texture references an external image file".into()),
        );
    }
    if let Some(refusal) = &stats.texture_refusal {
        // The marker is the code: `import.texture.too_large`,
        // `import.texture.budget_exceeded`, `import.texture.too_many` or
        // `import.texture.unsupported_format`.
        let code = refusal
            .split(':')
            .next()
            .map(str::trim)
            .filter(|marker| marker.starts_with("import."))
            .unwrap_or("import.texture.refused")
            .to_string();
        import.record(
            Diagnostic {
                object: None,
                code,
                message: format!(
                    "a SketchUp texture could not be stored as a document asset ({refusal}); the \
                     affected faces keep the material's average colour."
                ),
            },
            Some("a SketchUp texture was refused and its faces keep the average colour".into()),
        );
    }
    if stats.uv_unavailable > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_UV_UNAVAILABLE.into(),
                message: format!(
                    "{} face(s) paint a textured material but have no §4v texture placement (or \
                     their material declares no applied size), so their group stays untextured \
                     instead of guessing a mapping.",
                    stats.uv_unavailable
                ),
            },
            Some("some textured SketchUp faces have no texture placement".into()),
        );
    }
    if stats.back_textured_faces > 0 {
        // A note, not a loss of the front-side texture that was imported.
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_BACK_TEXTURE_NOT_IMPORTED.into(),
                message: format!(
                    "{} face(s) carry a textured back-face material; back faces are not \
                     imported, only the front side is.",
                    stats.back_textured_faces
                ),
            },
            None,
        );
    }
    if stats.untextured_textured_groups > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_TEXTURES_NOT_SAMPLED.into(),
                message: format!(
                    "{} textured material group(s) could not be given their image, so they keep \
                     the material's average colour as the face colour.",
                    stats.untextured_textured_groups
                ),
            },
            Some("some SketchUp textured material groups fall back to their average colour".into()),
        );
    }
}
/// The SketchUp connector descriptor.
///
/// Owned by this crate (one declaration per format): the reader is this preview
/// importer and the writer is the [`export`] module, which authors the
/// 2026/2027 container at L1 (lossy: triangles, tags/materials flattened).
///
/// `spec` is [`cad_connector_core::SpecVisibility::ReverseEngineered`]:
/// `skpwright` is a clean-room reader with no Trimble SDK or SDK-derived
/// knowledge (this module's header, lines 3-6, and
/// `THIRD_PARTY_NOTICES.md`:87), and the 2026/2027 writer is NOT VERIFIED
/// against SketchUp itself, so its export is `experimental`.
pub const DESCRIPTOR_SKP: ConnectorDescriptor = ConnectorDescriptor {
    id: "skp",
    name_key: "connector.skp.name",
    extensions: &["skp"],
    spec: cad_connector_core::SpecVisibility::ReverseEngineered,
    import: Some(ImportCapability {
        versions: "3-8, 2013-2020, 2026, 2027 (2021-2025 read as container-equivalent, unverified)",
        container: "skp",
    }),
    export: Some(cad_connector_core::ExportCapability {
        versions: "SketchUp 2026/2027 (written container)",
        level: cad_connector_core::FidelityLevel::L1,
        lossy: true,
        experimental: true,
    }),
    declared_classes: &[],
};
