//! `INSERT`: create a block reference from an **existing** block definition.
//!
//! This is the bounded v1 creation side: the command itself never writes the
//! block table (`WBLOCK` is not implemented; block creation is `BLOCK` and the
//! per-instance clone is `MAKEUNIQUE`). The command resolves the block by
//! name against the drawing's stored name/base-point metadata and inserts one
//! `SemanticGeometry::Insert` through the shared typed create funnel (one
//! transaction, one undo step, active layer, model space).
//!
//! The transform follows the importer's and exporter's own convention exactly:
//! a reference's transform is
//! `T(insertion) · Rz(rotation_deg) · S(scale) · T(−base_point)`, so the block
//! point `base_point` lands on `insertion`
//! (`transform.apply_point(base_point) == insertion`). The default payload
//! (`scale = [1, 1, 1]`, `rotation_deg = 0`) reduces to the original
//! `T(insertion) · T(−base_point)`.
//!
//! Refusals happen **before** any transaction and change nothing:
//! `insert.invalid_point`, `insert.invalid_name`, `insert.invalid_scale`
//! (zero, negative/reflection, non-finite), `insert.scale_too_large`,
//! `insert.invalid_rotation` (non-finite or beyond the declared bound),
//! `insert.degenerate_transform` and `insert.unknown_block` /
//! `insert.block_metadata_missing` (a block with no stored base point is never
//! given an invented zero base).

use super::*;

/// The largest accepted per-axis block scale. Beyond this the composed
/// reference transform stops being a useful drawing placement.
pub(crate) const INSERT_MAX_SCALE: f64 = 1.0e6;
/// The largest accepted absolute rotation angle, in degrees.
pub(crate) const INSERT_MAX_ROTATION_DEG: f64 = 1.0e6;
/// The smallest accepted linear-part determinant, matching the database's
/// insert validation floor (`MIN_GEOMETRY_EXTENT`).
const INSERT_MIN_DETERMINANT: f64 = 1e-12;

impl Application {
    /// Create one block reference at the picked insertion point.
    pub(crate) fn insert_block(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::InsertBlock {
            insertion,
            name,
            scale,
            rotation_deg,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "INSERT needs an InsertBlock { insertion, name, scale, rotation_deg } payload"
                    .into(),
            ));
        };
        if !is_finite_point(*insertion) {
            return Err(CadError::InvalidInput(
                "insert.invalid_point: INSERT insertion point must be finite".into(),
            ));
        }
        let name = name.trim();
        if name.is_empty() {
            return Err(CadError::InvalidInput(
                "insert.invalid_name: INSERT needs a non-empty block name".into(),
            ));
        }
        if name.contains('\r') || name.contains('\n') {
            return Err(CadError::InvalidInput(
                "insert.invalid_name: INSERT block name must be a single line".into(),
            ));
        }
        let characters = name.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(CadError::InvalidInput(format!(
                "insert.invalid_name: INSERT allows at most {MAX_TOOL_TEXT_CHARS} characters, \
                 got {characters}"
            )));
        }
        for (axis, value) in scale.iter().enumerate() {
            if !value.is_finite() || *value <= 0.0 {
                return Err(CadError::InvalidInput(format!(
                    "insert.invalid_scale: INSERT scale factors must be finite and positive, \
                     got {value} on axis {axis}"
                )));
            }
            if *value > INSERT_MAX_SCALE {
                return Err(CadError::InvalidInput(format!(
                    "insert.scale_too_large: INSERT scale factors must be at most \
                     {INSERT_MAX_SCALE}, got {value} on axis {axis}"
                )));
            }
        }
        if !rotation_deg.is_finite() || rotation_deg.abs() > INSERT_MAX_ROTATION_DEG {
            return Err(CadError::InvalidInput(format!(
                "insert.invalid_rotation: INSERT rotation must be finite and within \
                 ±{INSERT_MAX_ROTATION_DEG} degrees, got {rotation_deg}"
            )));
        }

        // Resolve the definition and its metadata from the authoritative drawing
        // and release the borrow before the create funnel mutates the document.
        let (block, block_name, base_point, attributes) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let drawing = document.drawing.as_ref();
            let definition = drawing.block_by_name(name).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "insert.unknown_block: no block named '{name}' in this drawing"
                ))
            })?;
            let metadata = drawing.block_metadata(definition.id).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "insert.block_metadata_missing: block {:?} has no stored name/base point",
                    definition.id
                ))
            })?;
            (
                definition.id,
                metadata.name.clone(),
                metadata.base_point,
                drawing.default_attribute_values(definition.id),
            )
        };

        // The importer/exporter convention is
        // `T(insertion) · Rz(rotation) · S(scale) · T(−base_point)`: scale in
        // block axes first, then the in-plane rotation, then move the base point
        // onto the insertion point.
        let mut scale_transform = Transform3::identity();
        scale_transform.matrix[0][0] = scale[0];
        scale_transform.matrix[1][1] = scale[1];
        scale_transform.matrix[2][2] = scale[2];
        let rotation = Transform3::rotation_axis(
            WorldAxis::Z,
            rotation_deg.to_radians(),
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        );
        let to_origin = Transform3::translation(Point3 {
            x: -base_point.x,
            y: -base_point.y,
            z: -base_point.z,
        });
        let transform = Transform3::translation(*insertion)
            .matrix_mul(&rotation)
            .matrix_mul(&scale_transform)
            .matrix_mul(&to_origin);
        let determinant = transform.determinant();
        if !transform
            .matrix
            .iter()
            .flatten()
            .all(|value| value.is_finite())
            || !determinant.is_finite()
            || determinant.abs() < INSERT_MIN_DETERMINANT
        {
            return Err(CadError::InvalidInput(
                "insert.degenerate_transform: the INSERT placement is not a finite invertible \
                 affine transform"
                    .into(),
            ));
        }
        let geometry = SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        };
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            geometry,
            "AcDbBlockReference",
            "insert block",
        )?;
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "drawing.insert".into(),
            message: format!(
                "INSERT: block {:?} '{}' placed at ({}, {}, {})",
                block, block_name, insertion.x, insertion.y, insertion.z
            ),
        });
        Ok(outcome)
    }
}
