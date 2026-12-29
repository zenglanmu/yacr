//! `CALLOUT <x1> <y1> <x2> <y2> [name]`: one rectangular callout boundary with
//! its bubble, label and leader, plus the named plan view it frames.
//!
//! The markers are model-space annotation entities at `z = 0` with no BIM
//! identity: a closed rectangular polyline, a bubble circle, a label text and a
//! leader line from the bubble centre to the rectangle's nearest corner. The
//! named view frames the rectangle on the current 2D plan with the existing
//! `NEWVIEW WINDOW` framing rule (the current viewport is not moved) and
//! captures the viewport's plan range and the document's session-hidden set,
//! exactly like `VIEW SAVE`.
//!
//! **Two document writes, two undo steps.** The marker entities are one
//! `insert_with_bim` write (one revision, one undo step) and the named-view row
//! is one `persist_named_view` write (a second revision, a second undo step).
//! The history step accepts only one kind of write per step, so the two are
//! not merged: the first `UNDO` removes the named view, the second removes the
//! markers, and `REDO` restores the markers first and the view second. The
//! reported `outcome.changes` is the marker write's change set only.
//!
//! Every refusal that depends on the command input is decided before either
//! write: payload, finite corners, a non-degenerate rectangle, the view name
//! (empty/over-long/control characters, or an existing name), the 2D
//! orthographic viewport, and a pre-plan of the named-view row (camera/range
//! validation and the named-view table cap). A refused `CALLOUT` leaves the
//! drawing, revision, undo stack and viewport untouched.

use super::*;

use crate::app_arch::{text_entry, ArchitectureEntry};
use crate::{ArchCommand, CommandPayload};
use cad_domain::SemanticGeometry;

impl Application {
    /// `CALLOUT <x1> <y1> <x2> <y2> [name]`.
    pub(crate) fn build_callout(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Callout(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "callout.payload",
                    "CALLOUT takes <x1> <y1> <x2> <y2> [name]",
                ))
            }
        };
        for (label, point) in [("first", input.first), ("second", input.second)] {
            if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
                return Err(invalid(
                    "callout.point",
                    format!("the {label} corner is not finite"),
                ));
            }
        }
        let min = Point3 {
            x: input.first.x.min(input.second.x),
            y: input.first.y.min(input.second.y),
            z: 0.0,
        };
        let max = Point3 {
            x: input.first.x.max(input.second.x),
            y: input.first.y.max(input.second.y),
            z: 0.0,
        };
        if !(max.x > min.x && max.y > min.y)
            || !((max.x - min.x).is_finite() && (max.y - min.y).is_finite())
        {
            return Err(invalid(
                "callout.rect",
                "the callout rectangle must have a finite extent on both axes",
            ));
        }
        // `window_view_snapshot` refuses a non-2D viewport with its own
        // `newview.window.requires_2d` marker; check here first so CALLOUT
        // reports its own stable `callout.requires_2d` refusal.
        {
            let viewport = self
                .workspace
                .viewports
                .get(&command.viewport)
                .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
            if viewport.view_mode.kind() != ProjectionKind::TwoD
                || !viewport.camera.projection.is_orthographic()
            {
                return Err(invalid(
                    "callout.requires_2d",
                    "CALLOUT is only defined in the 2D plan view; switch back to 2D first",
                ));
            }
        }
        let name = {
            let drawing = self.drawing(command.document)?;
            match input.name.as_deref() {
                Some(name) => {
                    let name = callout_name(name)?;
                    if drawing.named_views().resolve(&name).is_some() {
                        return Err(invalid(
                            "callout.exists",
                            format!("a named view `{name}` already exists in this drawing"),
                        ));
                    }
                    name
                }
                None => {
                    // Deterministic auto-name: start at one past the stored row
                    // count and take the first `Callout N` the table does not
                    // already hold (case-insensitively, the table's own rule).
                    let mut index = drawing.named_views().len() + 1;
                    loop {
                        let candidate = format!("Callout {index}");
                        if drawing.named_views().resolve(&candidate).is_none() {
                            break candidate;
                        }
                        index += 1;
                    }
                }
            }
        };
        let snapshot = self.window_view_snapshot(command, min, max)?;
        // Pre-plan the named-view row before the marker write: the named-view
        // table cap and the row's camera/range validation then refuse before
        // any entity is inserted, not after.
        {
            let drawing = self.drawing(command.document)?;
            let view_range = self
                .workspace
                .viewports
                .get(&command.viewport)
                .and_then(|viewport| viewport.view_range);
            let hidden = crate::app_scene::capture_scene_hidden(&*session, command.document);
            let named = crate::view_persist::named_view_from_snapshot(
                name.clone(),
                &snapshot,
                session.active_space.clone(),
                view_range,
                Some(hidden),
            );
            if drawing.plan_save_named_view(named)?.is_none() {
                return Err(invalid(
                    "callout.exists",
                    format!("a named view `{name}` already stores this exact view"),
                ));
            }
        }
        let bubble = Point3 {
            x: min.x - 1.5,
            y: max.y + 1.5,
            z: 0.0,
        };
        let near_corner = Point3 {
            x: min.x,
            y: max.y,
            z: 0.0,
        };
        let leader_gap = ((bubble.x - near_corner.x).powi(2)
            + (bubble.y - near_corner.y).powi(2)
            + (bubble.z - near_corner.z).powi(2))
        .sqrt();
        let leader_omitted = leader_gap <= 1e-9;
        let mut entries = vec![
            ArchitectureEntry::new(SemanticGeometry::Polyline {
                points: vec![
                    Point3 {
                        x: min.x,
                        y: min.y,
                        z: 0.0,
                    },
                    Point3 {
                        x: max.x,
                        y: min.y,
                        z: 0.0,
                    },
                    Point3 {
                        x: max.x,
                        y: max.y,
                        z: 0.0,
                    },
                    Point3 {
                        x: min.x,
                        y: max.y,
                        z: 0.0,
                    },
                ],
                bulges: Vec::new(),
                closed: true,
                width: 0.0,
            }),
            ArchitectureEntry::new(SemanticGeometry::Circle {
                center: bubble,
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius: 1.0,
            }),
            text_entry(
                Point3 {
                    x: bubble.x - 0.35,
                    y: bubble.y - 0.4,
                    z: 0.0,
                },
                name.clone(),
                1.0,
            ),
        ];
        if !leader_omitted {
            entries.push(ArchitectureEntry::new(SemanticGeometry::Line {
                start: bubble,
                end: near_corner,
            }));
        }
        // Write one: the marker entities (first undo step).
        let mut outcome = self.insert_with_bim(&*session, command, entries, "callout")?;
        // Write two: the named-view row (second undo step). Its outcome is the
        // base for the merged diagnostics below.
        let view_outcome = self.persist_named_view(
            &*session,
            command,
            &name,
            snapshot,
            "callout.view_created",
            &format!("CALLOUT {name}"),
        )?;
        let marker_count = outcome.objects.len();
        let mut diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "callout.created".into(),
            message: format!(
                "CALLOUT: created `{name}` with {marker_count} annotation entities and saved \
                 named view `{name}`"
            ),
        }];
        if leader_omitted {
            diagnostics.push(Diagnostic {
                object: None,
                code: "callout.leader_omitted".into(),
                message: format!(
                    "CALLOUT: the leader endpoint coincides with the bubble centre; omitted the \
                     leader for `{name}`"
                ),
            });
        }
        diagnostics.extend(view_outcome.diagnostics);
        outcome.diagnostics = diagnostics;
        Ok(outcome)
    }
}

/// A trimmed, non-empty, bounded, control-character-free callout name.
fn callout_name(name: &str) -> CadResult<String> {
    let name = checked_view_name(name).map_err(|_| {
        invalid(
            "callout.name",
            "the callout name must be a non-empty view name",
        )
    })?;
    if name.chars().count() > cad_domain::MAX_NAMED_VIEW_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            "callout.name",
            format!(
                "`{name}` must be at most {} characters without control characters",
                cad_domain::MAX_NAMED_VIEW_NAME_CHARS
            ),
        ));
    }
    Ok(name)
}
