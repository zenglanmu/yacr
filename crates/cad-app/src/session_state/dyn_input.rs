//! The dynamic-input projection (`cad_status.dynamicInput`) as its own
//! `impl SessionState` block.
//!
//! The near-cursor value fields need three facts from the session and nothing
//! else: which fields the pending capture step accepts
//! ([`DrawTool::dyn_fields`]), the **relative base point** of the current point
//! entry, and the live offset from that base to the input cursor. The base is
//! [`SessionState::ortho_previous_point`] — the same authority the polar and
//! `ORTHO` constraints start from — so the field readout and the committed point
//! can never use two different origins.
//!
//! # Why the delta is not the constraint
//!
//! The constraint pipeline is *object snap → grid snap → directional constraint*.
//! The field readout belongs to the first two steps: a click would commit the
//! snapped point, so the readout is measured on the **input** cursor
//! ([`SessionState::polar_input_point`], the grid-snapped form the polar hint
//! already uses). The directional constraint (polar tracking / `ORTHO`) is
//! deliberately **not** applied: it is what the committed point *additionally*
//! obeys, and folding it in would make the readout disagree with the cursor the
//! user is actually moving.
//!
//! # Scope
//!
//! Drawing captures only. A measurement capture has the same base rule
//! ([`SessionState::ortho_previous_point`] covers it) but no typed-value field, so
//! it reports no block; an idle/selecting/panning session reports none either.

use super::*;
use crate::dyn_input::{DynDelta, DynFieldKind, DynInputHint, DynLockEntry};

impl SessionState {
    /// The dynamic-input projection for the pending capture step, or `None`.
    ///
    /// `None` means "the near-cursor fields have nothing to show": no drawing
    /// capture is active (idle, selecting, panning, measuring), so no field, base
    /// or delta is invented for it.
    ///
    /// A live capture always reports a block, even when it carries no editable
    /// field: a ready capture (`press Enter to confirm`) and an entity-pick step
    /// both report `fields: []`, which is exactly what lets the chrome decline to
    /// own keys there instead of guessing. `pickOnly` stays reserved for the
    /// entity-pick step — a ready capture is not a pick.
    pub fn dyn_input_hint(&self) -> Option<DynInputHint> {
        let tool = match &self.tool {
            ToolState::Drawing(capture) => &capture.tool,
            _ => return None,
        };
        let base = self.ortho_previous_point();
        Some(DynInputHint {
            fields: tool.dyn_fields(),
            base,
            delta: self.dyn_pointer_delta(base),
            pick_only: tool.requires_entity_pick(),
            // A pick/fieldless step never reports a lock: the pointer path for
            // such a step refuses one on write, and this filter keeps a stale
            // lock from ever claiming a field the step does not offer.
            locked: if tool.requires_entity_pick() || tool.dyn_fields().is_empty() {
                Vec::new()
            } else {
                self.dyn_lock
                    .entries()
                    .into_iter()
                    .filter(|entry| {
                        let fields = tool.dyn_fields();
                        self.dyn_lock_applies(entry.field, &fields)
                            && (base.is_some()
                                || !matches!(
                                    entry.field,
                                    DynFieldKind::Distance | DynFieldKind::Angle
                                ))
                    })
                    .collect()
            },
        })
    }

    /// Whether one locked field is applicable to the pending step's field set
    /// and base.
    ///
    /// X/Y locks belong to the pointer-input pair only. Distance/angle locks
    /// need a base point and are offered by the dimensional pair, CIRCLE's lone
    /// distance prompt, or the polar form the field machine switches a pointer
    /// pair into (`<`) — the same rule [`Self::set_dyn_lock`] enforces on write.
    fn dyn_lock_applies(&self, field: DynFieldKind, fields: &[DynFieldKind]) -> bool {
        match field {
            DynFieldKind::X => fields.contains(&DynFieldKind::X),
            DynFieldKind::Y => fields.contains(&DynFieldKind::Y),
            DynFieldKind::Distance => {
                fields.contains(&DynFieldKind::Distance) || fields.contains(&DynFieldKind::X)
            }
            DynFieldKind::Angle => {
                fields.contains(&DynFieldKind::Angle) || fields.contains(&DynFieldKind::X)
            }
        }
    }

    /// Lock one dynamic-input field to `value` for the pending drawing step.
    ///
    /// The field must be offered by the live step, the value must be finite (a
    /// distance strictly positive), and a lock from the other coordinate family
    /// is refused (`dynlock.conflict`) instead of silently overriding it. No
    /// document, revision or history is touched: the lock lives in session state
    /// until the step advances, the entry is cleared, or the tool ends.
    pub fn set_dyn_lock(&mut self, field: DynFieldKind, value: f64) -> CadResult<()> {
        let ToolState::Drawing(capture) = &self.tool else {
            return Err(CadError::InvalidInput(
                "dynlock.no_capture: a dynamic-input lock needs an active drawing capture".into(),
            ));
        };
        let fields = capture.tool.dyn_fields();
        if capture.tool.requires_entity_pick() || fields.is_empty() {
            return Err(CadError::Unsupported(format!(
                "dynlock.no_field: draw kind '{}' offers no dynamic-input field at this step",
                capture.tool.kind().key()
            )));
        }
        let base = self.ortho_previous_point();
        if !self.dyn_lock_applies(field, &fields) {
            return Err(CadError::Unsupported(format!(
                "dynlock.field_not_projected: field '{}' is not offered by this step",
                field.key()
            )));
        }
        if !value.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "dynlock.invalid_value: field '{}' needs a finite value",
                field.key()
            )));
        }
        if field == DynFieldKind::Distance && value <= 0.0 {
            return Err(CadError::InvalidInput(
                "dynlock.invalid_value: field 'distance' needs a finite positive length".into(),
            ));
        }
        if matches!(field, DynFieldKind::Distance | DynFieldKind::Angle) && base.is_none() {
            return Err(CadError::InvalidInput(format!(
                "dynlock.no_base: field '{}' needs a base point",
                field.key()
            )));
        }
        match field {
            DynFieldKind::X | DynFieldKind::Y => {
                if self.dyn_lock.has_polar() {
                    return Err(CadError::InvalidInput(
                        "dynlock.conflict: a pointer-field lock cannot be combined with a distance/angle lock"
                            .into(),
                    ));
                }
            }
            DynFieldKind::Distance | DynFieldKind::Angle => {
                if self.dyn_lock.has_xy() {
                    return Err(CadError::InvalidInput(
                        "dynlock.conflict: a distance/angle lock cannot be combined with a pointer-field lock"
                            .into(),
                    ));
                }
            }
        }
        self.dyn_lock.set(field, value);
        Ok(())
    }

    /// Drop every dynamic-input lock (Escape, an accepted entry, or a step/tool
    /// transition). A no-op when already empty.
    pub fn clear_dyn_locks(&mut self) {
        self.dyn_lock.clear();
    }

    /// The lock keys ride the one typed tool-parameter channel
    /// (`cad_set_tool_parameter`): `dynLockX`/`dynLockY`/`dynLockDistance`/
    /// `dynLockAngle` lock a value, `dynLockClear {flag:true}` drops them all.
    /// They are transient interaction keys, never stored in the retained
    /// [`ToolParameterStore`] (the matching `ToolParameter` members exist so the
    /// closed channel table stays the single vocabulary).
    pub(crate) fn apply_dyn_lock_parameter(
        &mut self,
        parameter: ToolParameter,
        value: ToolValue,
    ) -> CadResult<()> {
        if self.mode == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        if parameter == ToolParameter::DynLockClear {
            return match value {
                ToolValue::Flag(true) => {
                    self.clear_dyn_locks();
                    Ok(())
                }
                _ => Err(CadError::InvalidInput(
                    "dynlock.clear_invalid: dynLockClear takes flag true".into(),
                )),
            };
        }
        let field = parameter.dyn_lock_field().ok_or_else(|| {
            CadError::InvalidInput(
                "dynlock.unknown_key: not a dynamic-input lock parameter key".into(),
            )
        })?;
        match value {
            ToolValue::Number(number) => self.set_dyn_lock(field, number),
            ToolValue::Flag(_) => Err(CadError::InvalidInput(format!(
                "dynlock.value_kind: '{}' takes a number",
                parameter.key()
            ))),
        }
    }

    /// Apply the active lock set to one already-constrained point candidate.
    ///
    /// The caller ([`Self::constrained_point`]) has already applied object snap
    /// (host), grid snap and polar/`ORTHO`; the lock then pins its own component
    /// on top of that result, exactly like a typed value would. Preview and
    /// commit both go through [`Self::constrained_point`], so they can never
    /// disagree.
    ///
    /// * X/Y: an absolute ordinate before the first point; a **relative offset**
    ///   from the base point once one exists while `DYNPICOORDS` is `0`
    ///   (relative, the default), or an absolute ordinate while `DYNPICOORDS`
    ///   is `1` (the same convention the typed `x,y` pair uses). The unlocked
    ///   ordinate follows the constrained cursor.
    /// * distance: the planar length from the base; the direction follows the
    ///   constrained cursor (or the locked angle). A lone `distance` prompt
    ///   (CIRCLE's radius) falls back to `+X` when the cursor sits on the base,
    ///   exactly like the typed radius; a distance/angle pair with no direction
    ///   leaves the point at the base rather than inventing one.
    /// * angle: the direction from the base in degrees; the radius stays the
    ///   constrained cursor's planar distance (or the locked distance).
    pub(crate) fn apply_dyn_lock(&self, previous: Option<Point3>, constrained: Point3) -> Point3 {
        if self.dyn_lock.is_empty() || !matches!(&self.tool, ToolState::Drawing(_)) {
            return constrained;
        }
        let mut point = constrained;
        if self.dyn_lock.has_xy() {
            // `DYNPICOORDS` selects the second/next point convention: `0`
            // relative to the base, `1` absolute. The first point has no base,
            // so it is always absolute.
            let absolute = self.dyn_pi_coords() == 1;
            if let Some(x) = self.dyn_lock.x {
                point.x = match previous {
                    Some(base) if !absolute => base.x + x,
                    _ => x,
                };
            }
            if let Some(y) = self.dyn_lock.y {
                point.y = match previous {
                    Some(base) if !absolute => base.y + y,
                    _ => y,
                };
            }
            return point;
        }
        let Some(base) = previous else {
            // Validation refuses polar locks without a base; a stale lock after
            // the base disappears never invents a ray from the origin.
            return point;
        };
        let mut dx = point.x - base.x;
        let mut dy = point.y - base.y;
        let mut radius = dx.hypot(dy);
        if let Some(angle) = self.dyn_lock.angle_degrees {
            let radians = angle.to_radians();
            dx = radians.cos();
            dy = radians.sin();
        } else if radius > 0.0 {
            dx /= radius;
            dy /= radius;
        }
        if let Some(distance) = self.dyn_lock.distance {
            if self.dyn_lock.angle_degrees.is_some() || radius > 0.0 {
                radius = distance;
            } else if self.distance_only_prompt() {
                // CIRCLE's radius has no direction: a typed/locked radius still
                // places an honest edge on `+X`, exactly like the typed radius.
                dx = 1.0;
                dy = 0.0;
                radius = distance;
            } else {
                // A free point with no direction names no ray; the point stays
                // on the base and the commit's own validation decides.
                return point;
            }
        } else if self.dyn_lock.angle_degrees.is_none() && radius > 0.0 {
            // Only X/Y locks reach here handled above; no polar lock is active.
            return point;
        }
        point.x = base.x + dx * radius;
        point.y = base.y + dy * radius;
        point
    }

    /// Whether the pending step is the lone `distance` prompt (CIRCLE radius).
    fn distance_only_prompt(&self) -> bool {
        matches!(
            &self.tool,
            ToolState::Drawing(capture)
                if capture.tool.dyn_fields() == vec![DynFieldKind::Distance]
        )
    }

    /// The constraint-free live offset from `base` to the input cursor.
    ///
    /// `None` without a base point (the first entry has no relative readout),
    /// without a live cursor, or at zero distance: the direction of a zero-length
    /// offset is undefined, so an angle would have to be invented.
    pub(crate) fn dyn_pointer_delta(&self, base: Option<Point3>) -> Option<DynDelta> {
        let base = base?;
        // The input cursor is the same one the polar hint measures from: raw
        // cursor → PolarSnap bypass or grid snap. No directional constraint.
        let input = self.polar_input_point(self.tool_cursor_point()?);
        let dx = input.x - base.x;
        let dy = input.y - base.y;
        let distance = (dx * dx + dy * dy).sqrt();
        if !distance.is_finite() || distance <= 0.0 {
            return None;
        }
        let mut angle_degrees = dy.atan2(dx).to_degrees();
        if angle_degrees < 0.0 {
            angle_degrees += 360.0;
        }
        Some(DynDelta {
            distance,
            angle_degrees,
        })
    }

    /// The point a typed **direct distance** names: `distance` along the
    /// constrained preview direction from `base`.
    ///
    /// This is the "direct distance entry" the near-cursor fields offer: the user
    /// names a length and the *direction* stays whatever the live preview already
    /// is. The direction therefore comes from
    /// [`SessionState::constrained_point`] — grid snap **and** the active
    /// polar/`ORTHO` constraint — because the committed point must land on the same
    /// ray the rubber band shows; the length is then the typed one, exactly.
    ///
    /// `None` when there is no live cursor or when the constrained preview sits on
    /// the base point itself (a zero-length direction names no ray). Nothing is
    /// clamped: a non-finite or non-positive `distance` is the caller's refusal.
    pub(crate) fn dyn_distance_point(&self, base: Point3, distance: f64) -> Option<Point3> {
        if !distance.is_finite() || distance <= 0.0 {
            return None;
        }
        let preview = self.constrained_point(Some(base), self.tool_cursor_point()?);
        let dx = preview.x - base.x;
        let dy = preview.y - base.y;
        let dz = preview.z - base.z;
        let length = (dx * dx + dy * dy).sqrt();
        if !length.is_finite() || length <= 0.0 {
            return None;
        }
        let scale = distance / length;
        Some(Point3 {
            x: base.x + dx * scale,
            y: base.y + dy * scale,
            z: base.z + dz * scale,
        })
    }
}
