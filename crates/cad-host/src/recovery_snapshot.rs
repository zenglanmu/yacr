
/// The snapshot a recovery write stores: the document **without** its bundled
/// external resources (ADR-0040 D11).
///
/// Returns the snapshot plus whether anything was dropped, so the caller can
/// publish `recovery.resources_omitted` rather than dropping it silently. The
/// self-containment flag is cleared too: the snapshot packs nothing, and a
/// `true` there would claim otherwise (and would force a minor-5 archive for a
/// file with no resources, D12).
///
/// The mapping table is removed with the payloads: leaving its rows behind would
/// name `resources/<kind>/<key>` entries the archive no longer carries, which the
/// reader refuses as `ymodel.invalid_document`.
#[cfg(not(target_arch = "wasm32"))]
fn recovery_snapshot(mut snapshot: cad_db::DocumentSnapshot) -> (cad_db::DocumentSnapshot, bool) {
    let omitted = snapshot.header.embed_resources || !snapshot.resources.is_empty();
    snapshot.header.embed_resources = false;
    snapshot.resources.clear();
    snapshot.resource_names.clear();
    snapshot.resource_sources.clear();
    snapshot.tables.rows.remove(&cad_db::TableKind::Resources);
    (snapshot, omitted)
}
