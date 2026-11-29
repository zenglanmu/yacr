#![allow(unused_imports, unused_macros)]
use super::*;

/// A `pedit.<code>: <detail>` refusal string (ASCII only).
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> String {
    format!("pedit.{code}: {detail}")
}
/// A named, non-capability refusal (bad input for a supported shape).
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(refusal(code, detail))
}
/// A named capability-gap refusal (nothing is written).
pub(crate) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(refusal(code, detail))
}
/// The named no-op outcome: no transaction, no revision bump, no undo entry.
pub(crate) fn unchanged(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
/// The one planned result of an option.
pub(crate) enum Plan {
    Noop {
        code: &'static str,
        message: String,
    },
    Write {
        geometry: Box<SemanticGeometry>,
        label: String,
        deleted: Vec<DbEntity>,
    },
}
pub(crate) fn v1_option(option: PeditOption) -> PeditEditOption {
    match option {
        PeditOption::Close => PeditEditOption::Close,
        PeditOption::Open => PeditEditOption::Open,
        PeditOption::Reverse => PeditEditOption::Reverse,
    }
}
/// Resolve the extra JOIN picks into chain pieces and deleted entities.
pub(crate) fn join_pieces(
    drawing: &DrawingDatabase,
    command: &Command,
    base: &DbEntity,
    refs: &[SelectionRef],
) -> CadResult<(PolylinePiece, Vec<DbEntity>, usize)> {
    let mut pieces = Vec::new();
    let mut deleted = Vec::new();
    let mut seen = vec![base.id];
    let mut tessellated = 0;
    for reference in refs.iter().skip(1) {
        if reference.document != command.document {
            return Err(invalid(
                "join.not_addressable",
                "a JOIN pick belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                "join.not_addressable",
                format!(
                    "entity {} is not directly addressable (block instance or sub-element)",
                    reference.entity.0
                ),
            ));
        }
        if seen.contains(&reference.entity) {
            continue;
        }
        seen.push(reference.entity);
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "join.not_addressable",
                format!("entity {} does not exist", reference.entity.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(unsupported(
                "join.not_addressable",
                format!("entity {} is not in model space", entity.id.0),
            ));
        }
        if entity.layer != base.layer {
            return Err(invalid(
                "join.layer",
                format!(
                    "entity {} is on layer {} but the base polyline is on layer {}",
                    entity.id.0, entity.layer.0, base.layer.0
                ),
            ));
        }
        if entity.space != base.space {
            return Err(unsupported(
                "join.space",
                format!("entity {} is in another space", entity.id.0),
            ));
        }
        // A SPLINE has no exact polyline form: tessellate it with the declared
        // `PEDITACCEPT` tolerance before chaining (the one approximating path).
        let geometry = if matches!(entity.geometry, SemanticGeometry::Spline { .. }) {
            tessellated += 1;
            convert_to_polyline(&entity.geometry)?
        } else {
            entity.geometry.clone()
        };
        pieces.push(super::super::join::piece_from_geometry(
            &geometry,
            "pedit.join",
        )?);
        deleted.push(entity);
    }
    if deleted.is_empty() {
        return Err(invalid(
            "join.selection",
            "PEDIT JOIN needs at least one additional touching selection",
        ));
    }
    let base_piece = super::super::join::piece_from_geometry(&base.geometry, "pedit.join")?;
    let mut all = Vec::with_capacity(pieces.len() + 1);
    all.push(base_piece);
    all.extend(pieces);
    let chain = super::super::join::chain_pieces(all, "pedit.join")?;
    Ok((chain, deleted, tessellated))
}
