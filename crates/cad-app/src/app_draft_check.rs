//! `DRAFTCHECK`: bounded, read-only draft analysis of one exact body.
//!
//! Every **planar** B-Rep face is measured against the world pull direction:
//! `draft = 90° − acos(|n · pull|)`, so a vertical wall is `0°` and a face
//! perpendicular to the pull is `90°`. Faces below the typed minimum are listed.
//! Non-planar faces (and planar faces with no usable normal) are counted and
//! reported as unsupported; their draft is **not** guessed. Nothing is written.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::{BrepPlacement, BrepSurface, EntityId, ObjectId, Point3, SemanticGeometry};

/// Most per-face rows one run prints; the summary still carries the real count.
const MAX_FACE_ROWS: usize = 64;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn parse_axis(text: &str) -> CadResult<u8> {
    match text.trim().to_ascii_uppercase().as_str() {
        "X" | "0" => Ok(0),
        "Y" | "1" => Ok(1),
        "Z" | "2" => Ok(2),
        other => Err(invalid(
            "draftcheck.axis",
            format!("the pull direction must be X, Y or Z, got {other:?}"),
        )),
    }
}

fn axis_name(axis: u8) -> &'static str {
    ["X", "Y", "Z"][axis as usize]
}

fn axis_vector(axis: u8) -> Point3 {
    match axis {
        0 => Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        1 => Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        _ => Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    }
}

fn normalized(vector: Point3) -> Option<Point3> {
    let length = vector.x.hypot(vector.y).hypot(vector.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: vector.x / length,
        y: vector.y / length,
        z: vector.z / length,
    })
}

impl Application {
    /// `DRAFTCHECK <X|Y|Z> [<min-deg>]`: report faces below the minimum draft.
    pub(crate) fn draft_check(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (axis, min_angle) = match &command.payload {
            CommandPayload::DraftCheck(input) => (parse_axis(&input.axis)?, input.min_angle),
            CommandPayload::None => {
                let index = session
                    .tool_parameter(ToolParameter::DraftCheckAxis)
                    .number()
                    .ok_or_else(|| invalid("draftcheck.axis", "the pull direction is not set"))?;
                if !(index.is_finite() && index.fract() == 0.0 && (0.0..=2.0).contains(&index)) {
                    return Err(invalid(
                        "draftcheck.axis",
                        format!("the axis index must be 0, 1 or 2, got {index}"),
                    ));
                }
                let min_angle = session
                    .tool_parameter(ToolParameter::DraftCheckMinAngle)
                    .number()
                    .ok_or_else(|| invalid("draftcheck.angle", "the minimum draft is not set"))?;
                (index as u8, min_angle)
            }
            _ => {
                return Err(invalid(
                    "draftcheck.invalid_payload",
                    "DRAFTCHECK takes { axis, min_angle } or no payload",
                ))
            }
        };
        if !(min_angle.is_finite() && (0.0..=90.0).contains(&min_angle)) {
            return Err(invalid(
                "draftcheck.angle",
                format!(
                    "the minimum draft must be finite and within [0, 90] degrees, got {min_angle}"
                ),
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.len() != 1 {
            return Err(invalid(
                "draftcheck.selection",
                format!(
                    "DRAFTCHECK needs exactly one selected exact body, got {}",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(invalid(
                "draftcheck.foreign_document",
                "the selected body belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "draftcheck.not_addressable",
                "DRAFTCHECK reads a whole body row, never a block member or face/edge",
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "draftcheck.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            return Err(invalid(
                "draftcheck.not_body",
                format!("entity {} is not a 3D body", entity.id.0),
            ));
        };
        let brep = body.exact_brep().ok_or_else(|| {
            invalid(
                "draftcheck.no_exact",
                format!("body {} has no exact B-Rep to analyse", entity.id.0),
            )
        })?;
        let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
        let pull = axis_vector(axis);
        let mut faces = 0usize;
        let mut planar = 0usize;
        let mut unsupported = 0usize;
        let mut below = 0usize;
        let mut diagnostics = Vec::new();
        for shell in &brep.shells {
            for face in &shell.faces {
                faces += 1;
                let BrepSurface::Plane { normal, .. } = &face.surface else {
                    unsupported += 1;
                    continue;
                };
                let normal = if face.reversed {
                    Point3 {
                        x: -normal.x,
                        y: -normal.y,
                        z: -normal.z,
                    }
                } else {
                    *normal
                };
                let Some(world) = normalized(placement.apply_direction(normal)) else {
                    unsupported += 1;
                    continue;
                };
                planar += 1;
                let dot = (world.x * pull.x + world.y * pull.y + world.z * pull.z)
                    .abs()
                    .clamp(0.0, 1.0);
                let draft = 90.0 - dot.acos().to_degrees();
                if draft + 1e-9 >= min_angle {
                    continue;
                }
                below += 1;
                if diagnostics.len() < MAX_FACE_ROWS {
                    diagnostics.push(Diagnostic {
                        object: Some(ObjectId(entity.id.0)),
                        code: "draftcheck.face".into(),
                        message: format!(
                            "DRAFTCHECK: shell {} face {} draft={:.3} deg (< {:.3} deg) \
                             normal=({:.6}, {:.6}, {:.6})",
                            shell.id, face.id, draft, min_angle, world.x, world.y, world.z
                        ),
                    });
                }
            }
        }
        let truncated = if below > MAX_FACE_ROWS {
            format!(" (only the first {MAX_FACE_ROWS} face rows are shown)")
        } else {
            String::new()
        };
        diagnostics.push(Diagnostic {
            object: None,
            code: "draftcheck.summary".into(),
            message: format!(
                "DRAFTCHECK: pull={} min={:.3} deg faces={faces} planar={planar} \
                 non_planar={unsupported} below_min={below}{truncated}",
                axis_name(axis),
                min_angle
            ),
        });
        if unsupported > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "draftcheck.unsupported".into(),
                message: format!(
                    "DRAFTCHECK: {unsupported} face(s) are not planar or have no usable normal; \
                     their draft angle is NOT COMPUTED"
                ),
            });
        }
        Ok(CommandOutcome {
            objects: vec![ObjectId(entity.id.0)],
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
