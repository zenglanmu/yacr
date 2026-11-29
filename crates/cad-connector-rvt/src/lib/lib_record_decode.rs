#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn record_decode(import: &mut MeshImport, decoded: &RvtDecode) {
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_RELEASE_STATUS.into(),
            message: format!(
                "Revit release {:?} has rvt 0.25.0 status {:?} (capability {:?}); read, render \
                 and pick are capped at that status, and measure stays Unsupported",
                decoded.revit_version, decoded.release_status, decoded.release_capability
            ),
        },
        None,
    );
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_CONFIDENCE.into(),
            message: format!(
                "rvt export confidence: level {:?}, score {:.2}, {} building element(s), {} with \
                 geometry, {} stream(s) left unread",
                decoded.confidence_level,
                decoded.confidence_score,
                decoded.building_elements,
                decoded.geometry_elements,
                decoded.unread_streams
            ),
        },
        None,
    );

    import.record(
        Diagnostic {
            object: None,
            code: DIAG_COVERAGE.into(),
            message: format!(
                "rvt source coverage is {:?} (decoded {:?}, exported {:?}, with geometry {:?}){}",
                decoded.coverage_status,
                decoded.coverage_decoded,
                decoded.coverage_exported,
                decoded.coverage_geometry,
                decoded
                    .coverage_notes
                    .as_deref()
                    .map(|notes| format!("; {notes}"))
                    .unwrap_or_default()
            ),
        },
        None,
    );

    if decoded.unread_streams > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_UNREAD_STREAMS.into(),
                message: format!(
                    "{} Revit stream(s) were not read whole because a resource limit was hit; the \
                     model is missing what they hold",
                    decoded.unread_streams
                ),
            },
            Some(format!(
                "{} Revit stream(s) were left unread by rvt's resource limits",
                decoded.unread_streams
            )),
        );
    }
    if !decoded.skipped.is_empty() {
        let total: usize = decoded.skipped.iter().map(|(_, count)| count).sum();
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_SKIPPED_ELEMENTS.into(),
                message: format!(
                    "rvt left {total} element record(s) out of the export by reason: {}",
                    summarize(
                        &decoded
                            .skipped
                            .iter()
                            .map(|(reason, count)| format!("{reason}={count}"))
                            .collect::<Vec<_>>()
                    )
                ),
            },
            Some(format!(
                "{total} Revit element record(s) were not exported by rvt"
            )),
        );
    }
    if !decoded.unsupported_features.is_empty() {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_UNSUPPORTED_FEATURES.into(),
                message: format!(
                    "rvt listed {} unsupported feature(s): {}",
                    decoded.unsupported_features.len(),
                    summarize(&decoded.unsupported_features)
                ),
            },
            None,
        );
    }
    if decoded.warning_count > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_EXPORT_WARNINGS.into(),
                message: format!(
                    "rvt emitted {} export warning(s); see the export notes for the steps it ran",
                    decoded.warning_count
                ),
            },
            None,
        );
    }
    if !decoded.notes.is_empty() {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_EXPORT_NOTES.into(),
                message: format!("rvt export steps: {}", summarize(&decoded.notes)),
            },
            None,
        );
    }
}
pub(crate) fn record_scene(import: &mut MeshImport, scene: &GlbScene) {
    if scene.degenerate_triangles > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_DEGENERATE_TRIANGLE.into(),
                message: format!(
                    "{} degenerate triangle(s) (repeated index or zero area) were dropped from \
                     the intermediate glTF meshes",
                    scene.degenerate_triangles
                ),
            },
            Some(format!(
                "{} degenerate Revit preview triangle(s) were dropped",
                scene.degenerate_triangles
            )),
        );
    }
    if scene.normals_dropped > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_NORMALS_DROPPED.into(),
                message: format!(
                    "{} node mesh(es) carried a missing, short or non-finite normal list; they \
                     were stored without normals",
                    scene.normals_dropped
                ),
            },
            None,
        );
    }
    if scene.primitives_skipped > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_PRIMITIVE_MODE_SKIPPED.into(),
                message: format!(
                    "{} glTF primitive(s) were not TRIANGLES and were skipped; rvt 0.25.0 only \
                     emits triangle lists, so this is unexpected input",
                    scene.primitives_skipped
                ),
            },
            Some(format!(
                "{} non-triangle glTF primitive(s) were skipped",
                scene.primitives_skipped
            )),
        );
    }
    if scene.empty_nodes > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_EMPTY_NODE.into(),
                message: format!(
                    "{} glTF node(s) had a mesh but no triangle; they were not inserted",
                    scene.empty_nodes
                ),
            },
            None,
        );
    }
    record_material_losses(import, &scene.material_losses);
    if scene.texture_references > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_TEXTURE_NOT_IMPORTED.into(),
                message: format!(
                    "the intermediate GLB declares {} texture reference(s) (a `TEXCOORD_*` \
                     attribute, an `images` entry or a `textures` entry); rvt 0.25.0 emits no \
                     textures, so this means the vendored glTF writer changed — no UVs or texture \
                     were imported",
                    scene.texture_references
                ),
            },
            Some(format!(
                "{} texture reference(s) in the rvt glTF were not imported; rvt 0.25.0 does not \
                 emit textures, so this is unexpected input",
                scene.texture_references
            )),
        );
    }
    if scene.alpha_chosen > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_ALPHA_CHOSEN.into(),
                message: format!(
                    "{} imported mesh(es) store an opacity the exporter chose \
                     (`extras.alphaSource = \"rvt-rs\"`), not the body's own single \
                     material: a category's default alpha, or a body drawn whole (one \
                     box) taking its most transparent constituent material's opacity",
                    scene.alpha_chosen
                ),
            },
            None,
        );
    }
    if scene.pbr_meshes > 0 {
        // ADR-0039 D4: read, but named as what it is. `rvt` 0.25.0 derives both
        // values from the material name alone; its `extras` mark only colour and
        // alpha provenance, so nothing here is Revit-authored PBR.
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_PBR_HEURISTIC.into(),
                message: format!(
                    "{} imported mesh(es) carry a metallic/roughness factor from the intermediate \
                     glTF; rvt 0.25.0 derives both heuristically from the material name \
                     (`src/ifc/pbr.rs`), not from Revit-authored material data, so they approximate \
                     a plausible surface rather than the file's own PBR values (only colour and \
                     alpha provenance are marked in the material extras)",
                    scene.pbr_meshes
                ),
            },
            None,
        );
    }
    if scene.pbr_ignored > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_PBR_IGNORED.into(),
                message: format!(
                    "{} glTF primitive(s) named a metallicFactor/roughnessFactor that is \
                     non-finite or outside glTF's [0, 1] range; no PBR channel was stored for \
                     them; the factors were dropped rather than clamped into a plausible surface",
                    scene.pbr_ignored
                ),
            },
            Some(format!(
                "{} metallic/roughness factor(s) in the rvt glTF were unusable and not imported",
                scene.pbr_ignored
            )),
        );
    }
}
/// One diagnostic per material-loss reason; all of them leave faces `ByLayer`.
pub(crate) fn record_material_losses(import: &mut MeshImport, losses: &MaterialLosses) {
    let reasons = [
        (
            losses.index_out_of_range,
            "reference a material index outside the document's material list",
        ),
        (
            losses.non_finite,
            "carry a non-finite linear baseColorFactor (a usable metallic/roughness pair on the \
             same material is dropped with it, since the material as a whole is unusable)",
        ),
        (
            losses.out_of_range,
            "carry a baseColorFactor component outside glTF's [0, 1] range (a usable \
             metallic/roughness pair on the same material is dropped with it, since the material \
             as a whole is unusable)",
        ),
        (
            losses.conflicting,
            "are one node mesh whose triangle primitives name different materials, so the \
             merged entity would have to pick one",
        ),
    ];
    for (count, reason) in reasons {
        if count == 0 {
            continue;
        }
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_MATERIAL_IGNORED.into(),
                message: format!(
                    "{count} glTF primitive(s)/node mesh(es) {reason}; they kept the layer \
                     colour instead of an invented one"
                ),
            },
            None,
        );
    }
}
/// Join a list for a diagnostic message, naming the elided tail by count.
pub(crate) fn summarize(items: &[String]) -> String {
    const LIMIT: usize = 6;
    if items.len() <= LIMIT {
        return items.join(", ");
    }
    format!(
        "{} and {} more",
        items[..LIMIT].join(", "),
        items.len() - LIMIT
    )
}
/// The Autodesk Revit connector descriptor (preview geometry).
///
/// Owned by this crate: read-only in this build, so `export` is `None` and an
/// export attempt is the registry's named `export.rvt.not_implemented`
/// refusal.
///
/// `spec` is [`SpecVisibility::ReverseEngineered`]: `rvt` is a clean-room reader
/// recovering element records (`THIRD_PARTY_NOTICES.md`:54-55;
/// `vendor/rvt/README.md`:116 and :159 name the published reverse-engineering
/// work it rests on).
pub const DESCRIPTOR_RVT: ConnectorDescriptor = ConnectorDescriptor {
    id: "rvt",
    name_key: "connector.rvt.name",
    extensions: &["rvt", "rte"],
    spec: SpecVisibility::ReverseEngineered,
    import: Some(ImportCapability {
        versions: "Revit 2008-2027 (preview meshes; per-release status ceiling)",
        container: "ole",
    }),
    export: None,
    declared_classes: &[],
};
