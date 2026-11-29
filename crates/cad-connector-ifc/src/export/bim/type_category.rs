#![allow(unused_imports, unused_macros)]
use super::*;

/// The one writable category all users of a type agree on.
pub(crate) fn type_category(
    database: &DrawingDatabase,
    row: &TypeRow,
    users: &[usize],
    meshes: &[CollectedMesh],
) -> Option<&'static str> {
    let declared = match row.category.as_deref() {
        Some(raw) => Some(category_token(raw)?),
        None => None,
    };
    let mut agreed: Option<&'static str> = None;
    for index in users {
        let category = database
            .bim_element(meshes[*index].entity)
            .and_then(|element| element.category.as_deref())
            .and_then(category_token)?;
        match agreed {
            Some(previous) if previous != category => return None,
            Some(_) => {}
            None => agreed = Some(category),
        }
    }
    let users_category = agreed?;
    match declared {
        Some(declared) if declared != users_category => None,
        _ => Some(users_category),
    }
}
/// A definition's GlobalId: the source's own when it is a valid, unused id;
/// otherwise a deterministic id derived from the definition id.
pub(crate) fn definition_id(
    role: &str,
    definition_id: &str,
    source_id: Option<&str>,
    used: &mut BTreeSet<u128>,
    counts: &mut Counts,
) -> CadResult<GlobalId> {
    if let Some(token) = source_id {
        match decode_global_id(token) {
            Some(bits) if used.insert(bits) => return Ok(GlobalId(bits)),
            Some(_) => counts.global_id_collisions += 1,
            None => counts.global_id_invalid += 1,
        }
    }
    let global_id = stable_global_id(role, hash_text(definition_id));
    if !used.insert(global_id.0) {
        return Err(CadError::Invariant(format!(
            "IFC export GlobalId collision for BIM definition {definition_id:?}"
        )));
    }
    Ok(global_id)
}
/// An element's GlobalId: the source's when valid and unused, else the
/// deterministic mesh id.
pub(crate) fn element_id(
    source_id: Option<&str>,
    object: ObjectId,
    used: &mut BTreeSet<u128>,
    counts: &mut Counts,
) -> CadResult<GlobalId> {
    if let Some(token) = source_id {
        match decode_global_id(token) {
            Some(bits) if used.insert(bits) => return Ok(GlobalId(bits)),
            Some(_) => counts.global_id_collisions += 1,
            None => counts.global_id_invalid += 1,
        }
    }
    let global_id = mesh_global_id(object);
    if !used.insert(global_id.0) {
        return Err(CadError::Invariant(format!(
            "IFC export GlobalId collision for object #{}",
            object.0
        )));
    }
    Ok(global_id)
}
