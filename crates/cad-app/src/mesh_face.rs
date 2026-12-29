
/// The persisted face-source keys of a paintable mesh row, or `None`.
///
/// Only `SemanticGeometry::Mesh` and a display-only `Body3d` carry addressable
/// faces; an exact B-Rep has no `face_sources` here and is refused by name.
fn mesh_face_sources(entity: &cad_db::DbEntity) -> Option<&[Option<cad_domain::SubElementId>]> {
    match &entity.geometry {
        SemanticGeometry::Mesh(mesh) => Some(&mesh.face_sources),
        SemanticGeometry::Body3d(body)
            if body.kind == cad_domain::BodyKind::Unknown
                && body.exact_brep().is_none()
                && !body.display.mesh.triangles.is_empty() =>
        {
            Some(&body.display.mesh.face_sources)
        }
        _ => None,
    }
}

/// The built-in palette names, for the report and the unknown-material refusal.
fn builtin_names() -> String {
    cad_domain::material::BUILTIN_MATERIALS
        .iter()
        .map(|(name, _, _)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}
