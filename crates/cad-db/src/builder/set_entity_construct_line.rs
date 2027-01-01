//! Builder setter for the retained `XLINE` / `RAY` construct record.
//!
//! The record lives beside the entity row (`entity_construct_lines`), keyed by
//! the entity id. This is the validated write path shared by the importer and
//! the snapshot hydration path; the database exposes no other setter.
#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabaseBuilder {
    /// Attach the retained construct-line record to an existing
    /// `AcDbXline` / `AcDbRay` entity.
    ///
    /// Validation (all before any write):
    /// * the entity must exist;
    /// * its stored `type_key` must agree with `construct.ray`
    ///   (`AcDbRay` ↔ `ray == true`, `AcDbXline` ↔ `ray == false`), and it must
    ///   be one of those two classes;
    /// * the base must be finite and the direction finite with a length above
    ///   `1e-12` — [`ConstructLine`] itself enforces this and normalizes the
    ///   direction to a unit vector.
    ///
    /// Refusals name the mismatch explicitly; the record is never silently
    /// dropped or coerced to the other construct-line kind.
    pub fn set_entity_construct_line(
        &mut self,
        id: EntityId,
        construct: ConstructLine,
    ) -> CadResult<()> {
        // Re-validate at the storage boundary: `ConstructLine` fields are public
        // (`base`, `direction`, `ray`), so a caller could otherwise hand in a
        // non-finite base or a non-unit/zero direction. This also normalizes the
        // direction to the unit-vector storage rule.
        let construct =
            ConstructLine::from_base_direction(construct.base, construct.direction, construct.ray)?;
        let Some(entity) = self.database.entities.get(&id) else {
            return Err(CadError::InvalidInput(format!(
                "construct_line.unknown_entity: entity {} does not exist",
                id.0
            )));
        };
        let type_key = entity.object.type_key.as_str();
        if !ConstructLine::is_construct_line_type_key(type_key) {
            return Err(CadError::InvalidInput(format!(
                "construct_line.type_key_mismatch: entity {} has type_key {type_key:?}; a \
                 construct record belongs only to AcDbXline or AcDbRay",
                id.0
            )));
        }
        if !construct.matches_type_key(type_key) {
            return Err(CadError::InvalidInput(format!(
                "construct_line.type_key_mismatch: entity {} is {type_key:?} but the record is \
                 marked ray={} (expected {})",
                id.0,
                construct.ray,
                construct.type_key()
            )));
        }
        self.database.entity_construct_lines.insert(id, construct);
        Ok(())
    }
}
