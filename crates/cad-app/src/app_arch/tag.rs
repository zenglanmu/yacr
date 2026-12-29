//! `TAG` and `SYMBOL`: static annotation elements on the model-space `z = 0`
//! plane.
//!
//! # `TAG`
//!
//! `TAG [<x> <y>]` adds one static annotation to **one selected top-level
//! model-space entity that carries a BIM identity**: a TEXT row holding the
//! component's `name` (or its `category` when the name is missing) and, unless
//! the placement coincides with the component anchor, a LINE leader from the
//! text anchor to that anchor. The TEXT carries a `tag` BIM element whose
//! `Identity Data` pset records the tagged entity id (`TaggedEntity`).
//!
//! * The component anchor is the centre of its XY bounds: a 3D body's XY
//!   extents come from its display bounding box, and a 2D row contributes its
//!   analytic bounds (LINE endpoints, POINT, CIRCLE/ARC centre ± radius,
//!   POLYLINE vertices). The anchor is taken at `z = 0`, the annotation plane.
//!   An entity with no such bounds (for example a body whose display mesh has
//!   no vertices, or an opaque proxy row) is refused with `tag.bounds` instead
//!   of being pinned to the origin.
//! * With an explicit position the TEXT anchor is `(x, y, 0)`. A bare `TAG`
//!   places the TEXT anchor at the component's right-top XY bounds corner plus
//!   `(+1, +1)` drawing units.
//! * Text height is 2.5 drawing units; the leader runs from the TEXT anchor
//!   (its left/bottom alignment point, matching the TEXT entity's stored
//!   position) to the component anchor. When the two points coincide (distance
//!   at most 1e-9) the leader is omitted and the outcome carries an extra
//!   `tag.leader_omitted` diagnostic instead of a zero-length LINE.
//! * The association is **static**: the tag stores the tagged entity id as
//!   text in its own pset; moving or deleting the component does not move or
//!   delete the tag, and the component holds no back-reference. One command
//!   tags one component; there are no family, type or material tag variants and
//!   no tag-category visibility or filter rule.
//!
//! Refusals (all before any write: zero revision, zero undo, zero new rows):
//! `tag.payload` (the command did not carry a `TagInput`), `tag.selection` (not
//! exactly one top-level whole-entity selection of this document in model
//! space), `tag.not_bim` (the selected entity has no BIM element),
//! `tag.no_identity` (the element has neither a non-blank name nor a non-blank
//! category), `tag.position` (a non-finite or out-of-range explicit position),
//! `tag.bounds` (no finite geometry bounds to anchor the tag).
//!
//! # `SYMBOL`
//!
//! `SYMBOL <x> <y> [label]` draws one generic annotation symbol on the
//! model-space `z = 0` plane at the origin: a CIRCLE of radius 2.0 (the main
//! row, carrying the `symbol` BIM element), a horizontal and a vertical LINE
//! through the centre spanning the full diameter (`-radius..=radius`), and,
//! when a non-blank label is given, a TEXT with height 2.5 whose left/bottom
//! anchor is at `(x, y - 3.0, 0)`.
//!
//! The label is display text, not an element name: it is kept verbatim
//! (non-ASCII allowed) and bounded by the shared tool text limit
//! (`MAX_TOOL_TEXT_CHARS` characters, no control characters). A blank label is
//! treated as absent (no TEXT row). The symbol element's `Name` is the label,
//! or `Symbol` when there is no label; its `Identity Data` pset records
//! `Category`, `Name` and, only when labelled, `Text`.
//!
//! Refusals: `symbol.payload`, `symbol.origin` (non-finite, outside the
//! architecture extent, or `z != 0`), `symbol.label`.
//!
//! This is a static generic symbol; there is no family symbol library, index
//! mark, detail mark, or view/sheet number association.

use super::*;

/// Height of the `TAG` and `SYMBOL` label TEXT rows (drawing units).
const ANNOTATION_TEXT_HEIGHT: f64 = 2.5;
/// Distance the bare `TAG` places the text beyond the component's XY max corner.
const TAG_AUTO_OFFSET: f64 = 1.0;
/// Shortest leader that is written; a shorter span is omitted.
const TAG_MIN_LEADER: f64 = 1e-9;
/// Radius of the generic `SYMBOL` circle (drawing units).
const SYMBOL_RADIUS: f64 = 2.0;
/// Vertical distance from the `SYMBOL` centre to its label's left/bottom anchor.
const SYMBOL_LABEL_OFFSET: f64 = 3.0;

/// The XY bounds of the selected row: the body's display-mesh bounds when it
/// has a tessellated solid, otherwise the analytic bounds of its 2D geometry.
///
/// Returns `None` when no finite XY extent exists; the caller refuses with
/// `tag.bounds` instead of guessing an anchor.
fn tag_bounds(entity: &DbEntity) -> Option<(Point3, Point3)> {
    if let Some((min, max)) = crate::app_extrude::body_display_bounds(entity) {
        let finite = [min.x, min.y, max.x, max.y]
            .iter()
            .all(|value| value.is_finite());
        if finite {
            return Some((min, max));
        }
    }
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: 0.0,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: 0.0,
    };
    let mut include = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min.x = min.x.min(x);
            min.y = min.y.min(y);
            max.x = max.x.max(x);
            max.y = max.y.max(y);
        }
    };
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            include(start.x, start.y);
            include(end.x, end.y);
        }
        SemanticGeometry::Point(point) => include(point.x, point.y),
        SemanticGeometry::Circle { center, radius, .. }
        | SemanticGeometry::Arc { center, radius, .. } => {
            include(center.x - radius, center.y - radius);
            include(center.x + radius, center.y + radius);
        }
        SemanticGeometry::Polyline { points, .. } => {
            for point in points {
                include(point.x, point.y);
            }
        }
        _ => return None,
    }
    (min.x.is_finite() && min.y.is_finite() && max.x.is_finite() && max.y.is_finite())
        .then_some((min, max))
}

/// The tag text: the component's stored name when it has a non-blank one,
/// otherwise its category. `None` when both are missing or blank.
fn tag_text(element: &BimElement) -> Option<String> {
    let non_blank = |value: Option<&str>| {
        value
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string)
    };
    non_blank(element.name.as_deref())
        .or_else(|| non_blank(element.category.as_deref()))
}

impl Application {
    /// `TAG [<x> <y>]`.
    pub(crate) fn build_tag(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Tag(input)) => input.clone(),
            _ => return Err(invalid("tag.payload", "TAG takes no payload or <x> <y>")),
        };
        let refs = session.selection.refs().to_vec();
        if refs.len() != 1 {
            return Err(invalid(
                "tag.selection",
                format!(
                    "select exactly one BIM component to tag; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let reference = &refs[0];
        if reference.document != command.document
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(invalid(
                "tag.selection",
                "TAG reads one top-level whole-entity selection of this document",
            ));
        }
        let explicit_position = match input.position {
            Some([x, y]) => {
                let point = Point3 { x, y, z: 0.0 };
                require_point(point, "tag.position", "TAG placement")?;
                Some(point)
            }
            None => None,
        };
        let (text, target, auto_position) = {
            let drawing = self.drawing(command.document)?;
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "tag.selection",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "tag.selection",
                    format!("entity {} is not a model-space row", reference.entity.0),
                ));
            }
            let element = drawing.bim_element(reference.entity).ok_or_else(|| {
                invalid(
                    "tag.not_bim",
                    format!(
                        "entity {} carries no BIM identity to tag",
                        reference.entity.0
                    ),
                )
            })?;
            let text = tag_text(element).ok_or_else(|| {
                invalid(
                    "tag.no_identity",
                    format!(
                        "entity {} has neither a BIM name nor a category to display",
                        reference.entity.0
                    ),
                )
            })?;
            let (min, max) = tag_bounds(entity).ok_or_else(|| {
                invalid(
                    "tag.bounds",
                    format!(
                        "entity {} has no finite geometry bounds to anchor the tag",
                        reference.entity.0
                    ),
                )
            })?;
            let target = Point3 {
                x: (min.x + max.x) * 0.5,
                y: (min.y + max.y) * 0.5,
                z: 0.0,
            };
            if !(target.x.is_finite() && target.y.is_finite()) {
                return Err(invalid(
                    "tag.bounds",
                    format!("entity {} bounds centre is not finite", reference.entity.0),
                ));
            }
            let auto_position = Point3 {
                x: max.x + TAG_AUTO_OFFSET,
                y: max.y + TAG_AUTO_OFFSET,
                z: 0.0,
            };
            if !(auto_position.x.is_finite() && auto_position.y.is_finite()) {
                return Err(invalid(
                    "tag.bounds",
                    format!("entity {} bounds corner is not finite", reference.entity.0),
                ));
            }
            (text, target, auto_position)
        };
        let text_position = explicit_position.unwrap_or(auto_position);
        let leader_span =
            ((text_position.x - target.x).powi(2) + (text_position.y - target.y).powi(2)).sqrt();
        let leader = if leader_span > TAG_MIN_LEADER {
            Some(ArchitectureEntry::new(SemanticGeometry::Line {
                start: text_position,
                end: target,
            }))
        } else {
            None
        };
        let tagged = reference.entity.0.to_string();
        let element = native_element(
            "tag",
            &text,
            vec![
                pset(
                    "Identity Data",
                    vec![
                        text_property("Category", "tag"),
                        text_property("Name", &text),
                        text_property("TaggedEntity", &tagged),
                        text_property("Text", &text),
                    ],
                ),
                pset(
                    "Dimensions",
                    vec![real_property("TextHeight", ANNOTATION_TEXT_HEIGHT)],
                ),
            ],
        );
        let mut entries = vec![
            text_entry(text_position, text.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element),
        ];
        let leader_omitted = leader.is_none();
        if let Some(leader) = leader {
            entries.push(leader);
        }
        let mut outcome = self.insert_with_bim(session, command, entries, "tag")?;
        let text_id = outcome.objects.first().copied();
        outcome.diagnostics = vec![Diagnostic {
            object: text_id,
            code: "tag.created".into(),
            message: format!(
                "TAG: created annotation `{text}` for entity {}",
                reference.entity.0
            ),
        }];
        if leader_omitted {
            outcome.diagnostics.push(Diagnostic {
                object: text_id,
                code: "tag.leader_omitted".into(),
                message: "TAG: the tag position coincides with the component anchor; only the \
                          text was created"
                    .into(),
            });
        }
        Ok(outcome)
    }

    /// `SYMBOL <x> <y> [label]`.
    pub(crate) fn build_symbol(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Symbol(input)) => input.clone(),
            _ => return Err(invalid("symbol.payload", "SYMBOL takes <x> <y> [label]")),
        };
        require_point(input.origin, "symbol.origin", "SYMBOL origin")?;
        if input.origin.z != 0.0 {
            return Err(invalid(
                "symbol.origin",
                format!(
                    "SYMBOL places its annotation on the z=0 plane; the origin z is {}",
                    input.origin.z
                ),
            ));
        }
        let label = match input.label {
            Some(label) if label.trim().is_empty() => None,
            Some(label) => {
                let characters = label.chars().count();
                if characters > crate::MAX_TOOL_TEXT_CHARS {
                    return Err(invalid(
                        "symbol.label",
                        format!(
                            "SYMBOL allows at most {} label characters, got {characters}",
                            crate::MAX_TOOL_TEXT_CHARS
                        ),
                    ));
                }
                if label.chars().any(char::is_control) {
                    return Err(invalid(
                        "symbol.label",
                        "the SYMBOL label must not contain control characters",
                    ));
                }
                Some(label)
            }
            None => None,
        };
        let origin = Point3 {
            x: input.origin.x,
            y: input.origin.y,
            z: 0.0,
        };
        let name = label.clone().unwrap_or_else(|| "Symbol".to_string());
        let mut identity = vec![
            text_property("Category", "symbol"),
            text_property("Name", &name),
        ];
        if let Some(label) = &label {
            identity.push(text_property("Text", label));
        }
        let element = native_element(
            "symbol",
            &name,
            vec![
                pset("Identity Data", identity),
                pset(
                    "Dimensions",
                    vec![real_property("Radius", SYMBOL_RADIUS)],
                ),
            ],
        );
        let mut entries = vec![
            ArchitectureEntry::new(SemanticGeometry::Circle {
                center: origin,
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius: SYMBOL_RADIUS,
            })
            .with_element(element),
            ArchitectureEntry::new(SemanticGeometry::Line {
                start: Point3 {
                    x: origin.x - SYMBOL_RADIUS,
                    y: origin.y,
                    z: 0.0,
                },
                end: Point3 {
                    x: origin.x + SYMBOL_RADIUS,
                    y: origin.y,
                    z: 0.0,
                },
            }),
            ArchitectureEntry::new(SemanticGeometry::Line {
                start: Point3 {
                    x: origin.x,
                    y: origin.y - SYMBOL_RADIUS,
                    z: 0.0,
                },
                end: Point3 {
                    x: origin.x,
                    y: origin.y + SYMBOL_RADIUS,
                    z: 0.0,
                },
            }),
        ];
        if let Some(label) = &label {
            entries.push(text_entry(
                Point3 {
                    x: origin.x,
                    y: origin.y - SYMBOL_LABEL_OFFSET,
                    z: 0.0,
                },
                label.clone(),
                ANNOTATION_TEXT_HEIGHT,
            ));
        }
        let mut outcome = self.insert_with_bim(session, command, entries, "symbol")?;
        let message = match &label {
            Some(label) => format!(
                "SYMBOL: created a symbol at ({}, {}) labelled `{label}`",
                origin.x, origin.y
            ),
            None => format!("SYMBOL: created a symbol at ({}, {})", origin.x, origin.y),
        };
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "symbol.created".into(),
            message,
        }];
        Ok(outcome)
    }
}
