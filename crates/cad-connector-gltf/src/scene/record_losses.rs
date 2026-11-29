#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn record_losses(
    import: &mut MeshImport,
    object: Option<ObjectId>,
    label: &str,
    build: &PrimitiveBuild,
) {
    if build.degenerate > 0 {
        import.record(
            Diagnostic {
                object,
                code: DIAG_DEGENERATE_TRIANGLE.into(),
                message: format!(
                    "{label}: {} degenerate triangle(s) (repeated vertex or zero area) were \
                     dropped",
                    build.degenerate
                ),
            },
            Some(format!(
                "{label}: {} degenerate triangle(s) were dropped",
                build.degenerate
            )),
        );
    }
    if build.normals_dropped > 0 {
        import.record(
            Diagnostic {
                object,
                code: DIAG_NORMALS_DROPPED.into(),
                message: format!(
                    "{label}: the vertex-normal set was unusable after its world transform and \
                     was dropped as a whole"
                ),
            },
            Some(format!("{label}: the vertex-normal set was dropped")),
        );
    }
    if build.colors_dropped > 0 {
        import.record(
            Diagnostic {
                object,
                code: DIAG_COLORS_DROPPED.into(),
                message: format!(
                    "{label}: the vertex-colour set did not match the vertex count or carried \
                     non-finite values and was dropped"
                ),
            },
            Some(format!("{label}: the vertex-colour set was dropped")),
        );
    }
    if build.alpha_dropped > 0 {
        import.record(
            Diagnostic {
                object,
                code: DIAG_VERTEX_ALPHA_DROPPED.into(),
                message: format!(
                    "{label}: {} vertex colour(s) carry alpha below 1.0; the neutral mesh stores \
                     RGB only, so that alpha was dropped",
                    build.alpha_dropped
                ),
            },
            Some(format!(
                "{label}: translucent vertex alpha was dropped ({} vertices)",
                build.alpha_dropped
            )),
        );
    }
    if build.uvs_dropped > 0 {
        import.record(
            Diagnostic {
                object,
                code: DIAG_UVS_DROPPED.into(),
                message: format!(
                    "{label}: the UV set the material's base-color texture names did not have \
                     one finite pair per vertex and was dropped as a whole; the primitive keeps \
                     its geometry and no texture is referenced"
                ),
            },
            Some(format!("{label}: the base-colour UV set was dropped")),
        );
    }
    if build.texture_not_imported {
        import.record(
            Diagnostic {
                object,
                code: DIAG_TEXTURE_NOT_IMPORTED.into(),
                message: format!(
                    "{label}: the material has a base-color texture whose bytes are not inside \
                     the document; the primitive keeps its UVs, the base-color factor is used \
                     instead"
                ),
            },
            Some(format!(
                "{label}: a base-colour texture's bytes were unavailable"
            )),
        );
    }
    if let Some(uri) = &build.texture_unavailable {
        import.record(
            Diagnostic {
                object,
                code: DIAG_EXTERNAL_IMAGE.into(),
                message: format!(
                    "{label}: the base-color image is `{uri}`, which this bytes-only import \
                     cannot read; the UVs are kept and no texture is referenced"
                ),
            },
            Some(format!("{label}: a base-colour image is an external file")),
        );
    }
    if let Some((code, message)) = &build.texture_refused {
        import.record(
            Diagnostic {
                object,
                code: code.clone(),
                message: format!("{label}: {message}"),
            },
            Some(format!("{label}: a base-colour texture was refused")),
        );
    }
    if build.texture_transform_not_imported {
        import.record(
            Diagnostic {
                object,
                code: DIAG_TEXTURE_TRANSFORM_NOT_IMPORTED.into(),
                message: format!(
                    "{label}: the base-color texture info carries KHR_texture_transform; the \
                     transform is not applied and the UVs are stored as authored"
                ),
            },
            Some(format!(
                "{label}: a base-colour KHR_texture_transform was not applied"
            )),
        );
    }
    if build.material_invalid {
        import.record(
            Diagnostic {
                object,
                code: DIAG_MATERIAL_IGNORED.into(),
                message: format!(
                    "{label}: the material baseColorFactor is non-finite or outside [0, 1]; the \
                     entity keeps ByLayer colour and opacity"
                ),
            },
            Some(format!("{label}: an unusable material colour was ignored")),
        );
    }
    if build.alpha_mask_not_imported {
        import.record(
            Diagnostic {
                object,
                code: DIAG_ALPHA_MASK_NOT_IMPORTED.into(),
                message: format!(
                    "{label}: the material uses alphaMode MASK; cutout masks are not \
                     representable, so the primitive was imported opaque"
                ),
            },
            Some(format!(
                "{label}: an alphaMode MASK cutout was imported opaque"
            )),
        );
    }
    build.pbr.record(import, object, label);
    build
        .sampler_wraps
        .record_diagnostics(import, object, label);
}
