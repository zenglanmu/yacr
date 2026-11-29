#![allow(unused_imports, unused_macros)]
use super::*;

/// [`write_png_for_frame`] for a path that must produce a file (the plot's
/// output, which always has a name), failing loudly instead of reporting zero
/// bytes if that ever stops being true.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_required_png(
    path: &Path,
    frame: Result<cad_render_wgpu::headless::RgbaImage, CliError>,
) -> Result<(cad_render_wgpu::headless::RgbaImage, WrittenPng), CliError> {
    let (image, written) = write_png_for_frame(Some(path), frame)?;
    match written {
        Some(written) => Ok((image, written)),
        None => Err(CliError::new(
            error_code::INVARIANT,
            "internal: an output path was given but no PNG was written",
        )),
    }
}
/// Paper millimetres → renderer pixel space (y-up), as a [`Transform3`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn paper_to_render_transform(page: &cad_representation::PlotPage) -> Transform3 {
    let m = page.paper_to_pixel;
    let height = page.height as f64;
    let mut out = Transform3::identity().matrix;
    out[0][0] = m[0];
    out[0][1] = m[2];
    out[0][3] = m[4];
    out[1][0] = -m[1];
    out[1][1] = -m[3];
    out[1][3] = height - m[5];
    Transform3 { matrix: out }
}
/// The stable `images` object of the `render`/`plot` result JSON.
///
/// `unresolved` merges the loader's logical misses with the uploader's
/// sanitized misses, so a key that never reached the GPU is visible exactly
/// once and never read as a silent drop.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn images_json(
    report: &cad_platform::images::ImageLoadReport,
    upload: &cad_render_wgpu::ImageUploadReport,
) -> serde_json::Value {
    let mut unresolved: Vec<String> = report.unresolved.clone();
    for key in &upload.unresolved {
        let key = key.as_str().to_string();
        if !unresolved.iter().any(|existing| existing == &key) {
            unresolved.push(key);
        }
    }
    serde_json::json!({
        "requested": report.requested,
        "loaded": report.loaded,
        "unresolved": unresolved,
        "failed": report.failed,
        "uploaded": upload.uploaded,
        "bytes": report.bytes,
    })
}
/// The stable `mesh_textures` object of the `render`/raster-`plot` result JSON.
///
/// A mesh base-colour texture is a fact about the **frame**, not an internal
/// detail: `requested` names every key the resident batches reference,
/// `uploaded` counts the ones that became device textures, and
/// `unresolved`/`fallbacks` name every key that did not (an unresolved key is
/// missing from the cache; a fallback key was wanted by a drawn batch but was
/// not resident, so that batch was drawn with its batch colour). The renderer
/// never binds a placeholder, so this object is the only place that degradation
/// is visible. `requested: []` is therefore the one shape that means "this
/// drawing has no mesh textures", and it costs no GPU work.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn mesh_textures_json(
    requested: &[cad_resources::ResourceKey],
    upload: &cad_render_wgpu::ImageUploadReport,
    fallbacks: &[cad_resources::ResourceKey],
) -> serde_json::Value {
    let keys = |items: &[cad_resources::ResourceKey]| {
        items
            .iter()
            .map(|key| key.as_str().to_string())
            .collect::<Vec<_>>()
    };
    serde_json::json!({
        "requested": keys(requested),
        "uploaded": upload.uploaded,
        "unresolved": keys(&upload.unresolved),
        "fallbacks": keys(fallbacks),
        "bytes": upload.bytes,
    })
}
/// Every base-colour texture key a paper-space representation names.
///
/// The CPU vector plot has no decoded-image cache and no GPU texture path, so a
/// textured mesh plot as paths: this is how the vector path notices the loss
/// instead of writing a document that is silently untextured.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn representation_texture_keys(
    representation: &cad_representation::DisplayRepresentation,
) -> Vec<String> {
    use cad_representation::DisplayPrimitive;

    let mut keys = std::collections::BTreeSet::new();
    for fragment in &representation.fragments {
        let mesh = match &fragment.primitive {
            DisplayPrimitive::Mesh(mesh)
            | DisplayPrimitive::MeshWithoutEdgeOverlay(mesh)
            | DisplayPrimitive::MeshWithStoredEdges { mesh, .. } => Some(mesh),
            _ => None,
        };
        if let Some(texture) = mesh.and_then(|mesh| mesh.texture.as_deref()) {
            keys.insert(texture.to_owned());
        }
    }
    keys.into_iter().collect()
}
