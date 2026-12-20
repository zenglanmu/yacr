#![allow(unused_imports, unused_macros)]
use super::*;

/// The relative tolerance for coincidence and coplanarity tests.
pub(crate) const MLEADER_EDIT_EPS: f64 = 1e-9;
/// A named invalid-input refusal (`<prefix>.<code>: …`).
pub(crate) fn invalid(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}
/// A named capability/subset refusal (`<prefix>.<code>: …`).
pub(crate) fn unsupported(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{prefix}.{code}: {detail}"))
}
/// One selected leader, re-read from the drawing.
pub(crate) struct ResolvedLeader {
    pub(crate) entity: DbEntity,
    pub(crate) leader: MultiLeaderGeometry,
}
impl Application {
    /// `MLEADERALIGN`: align / space the selected MULTILEADERs' annotation text.
    ///
    /// Refusals (named, nothing written): `mleaderalign.payload`,
    /// `mleaderalign.selection`, `mleaderalign.not_addressable`,
    /// `mleaderalign.target_missing`, `mleaderalign.space`,
    /// `mleaderalign.not_mleader`, `mleaderalign.content`,
    /// `mleaderalign.reserved_breaks`, `mleaderalign.plane`,
    /// `mleaderalign.spacing`. No-op: `mleaderalign.unchanged` (no transaction).
    pub(crate) fn mleader_align(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::MLeaderAlign(payload) = &command.payload else {
            return Err(invalid(
                "mleaderalign",
                "payload",
                "MLEADERALIGN needs a MLeaderAlign { mode, spacing } payload; the current \
                 selection is the object input",
            ));
        };
        let leaders = self.resolve_selected_leaders(session, command, "mleaderalign")?;
        if leaders.len() < 2 {
            return Err(invalid(
                "mleaderalign",
                "selection",
                format!(
                    "MLEADERALIGN needs at least two selected MULTILEADERs, got {}",
                    leaders.len()
                ),
            ));
        }
        for resolved in &leaders {
            if resolved.leader.content().kind() != MLeaderContentKind::Text {
                return Err(unsupported(
                    "mleaderalign",
                    "content",
                    format!(
                        "entity {} carries {} content, not text, so it has no annotation text to                          align",
                        resolved.entity.id.0,
                        resolved.leader.content().kind().token()
                    ),
                ));
            }
            if has_reserved_breaks(&resolved.leader) {
                return Err(unsupported(
                    "mleaderalign",
                    "reserved_breaks",
                    format!(
                        "entity {} carries stored leader break pairs; reshapng the annotation \
                         would leave them stale",
                        resolved.entity.id.0
                    ),
                ));
            }
        }
        // A professional column lives on one drawing plane; mixing elevations
        // would align X/Y across planes, which the plane frame cannot express.
        let plane_z = leaders[0].leader.text().location.z;
        for resolved in &leaders[1..] {
            let z = resolved.leader.text().location.z;
            if (z - plane_z).abs() > MLEADER_EDIT_EPS * (1.0 + plane_z.abs()) {
                return Err(unsupported(
                    "mleaderalign",
                    "plane",
                    format!(
                        "entity {} sits at Z {z}, not at the selection's Z {plane_z}; aligning \
                         across planes is not representable",
                        resolved.entity.id.0
                    ),
                ));
            }
        }
        let target_x = match payload.mode {
            MLeaderAlignMode::Left => leaders
                .iter()
                .map(|resolved| resolved.leader.text().location.x)
                .fold(f64::INFINITY, f64::min),
            MLeaderAlignMode::Right => leaders
                .iter()
                .map(|resolved| resolved.leader.text().location.x)
                .fold(f64::NEG_INFINITY, f64::max),
            MLeaderAlignMode::Center => {
                let min = leaders
                    .iter()
                    .map(|resolved| resolved.leader.text().location.x)
                    .fold(f64::INFINITY, f64::min);
                let max = leaders
                    .iter()
                    .map(|resolved| resolved.leader.text().location.x)
                    .fold(f64::NEG_INFINITY, f64::max);
                (min + max) * 0.5
            }
        };
        if !target_x.is_finite() {
            return Err(invalid(
                "mleaderalign",
                "spacing",
                "the selected text positions do not define a finite alignment column",
            ));
        }
        // Top-to-bottom order for spacing; ties keep selection order.
        let mut order: Vec<usize> = (0..leaders.len()).collect();
        order.sort_by(|&left, &right| {
            leaders[right]
                .leader
                .text()
                .location
                .y
                .total_cmp(&leaders[left].leader.text().location.y)
        });
        let spacing = match payload.spacing {
            Some(value) => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(invalid(
                        "mleaderalign",
                        "spacing",
                        format!("the vertical spacing must be finite and positive, got {value}"),
                    ));
                }
                Some(value)
            }
            None => None,
        };
        let anchor_y = leaders[order[0]].leader.text().location.y;
        let mut row_y = vec![f64::NAN; leaders.len()];
        for (rank, &index) in order.iter().enumerate() {
            row_y[index] = match spacing {
                Some(pitch) => anchor_y - pitch * rank as f64,
                None => leaders[index].leader.text().location.y,
            };
        }

        let mut targets: Vec<(DbEntity, DbEntity)> = Vec::new();
        for (index, resolved) in leaders.iter().enumerate() {
            let current = resolved.leader.text().location;
            let target = Point3 {
                x: target_x,
                y: row_y[index],
                z: current.z,
            };
            if (target.x - current.x).abs() <= MLEADER_EDIT_EPS
                && (target.y - current.y).abs() <= MLEADER_EDIT_EPS
            {
                continue;
            }
            let leader = move_annotation(&resolved.leader, target)?;
            let mut after = resolved.entity.clone();
            after.geometry = SemanticGeometry::MultiLeader(Box::new(leader));
            targets.push((resolved.entity.clone(), after));
        }
        if targets.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "mleaderalign.unchanged".into(),
                    message: format!(
                        "MLEADERALIGN {}: every selected leader already sits on the {} column; \
                         no transaction",
                        payload.mode.token(),
                        target_x
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let count = targets.len();
        let mut outcome = self.update_entities(command, targets, "mleaderalign")?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mleaderalign.applied".into(),
            message: format!(
                "MLEADERALIGN {}: aligned {count} leader(s) on X {target_x}{}",
                payload.mode.token(),
                match spacing {
                    Some(pitch) => format!(" and re-spaced them at pitch {pitch}"),
                    None => String::new(),
                }
            ),
        });
        Ok(outcome)
    }

    /// `MLEADEREDIT`: add, remove or re-override one leader line, or replace
    /// the annotation text, on every selected leader.
    ///
    /// Refusals (named, nothing written): `mleaderedit.payload`,
    /// `mleaderedit.selection`, `mleaderedit.not_addressable`,
    /// `mleaderedit.target_missing`, `mleaderedit.space`,
    /// `mleaderedit.not_mleader`, `mleaderedit.arrow`, `mleaderedit.degenerate`,
    /// `mleaderedit.path_type`, `mleaderedit.index`, `mleaderedit.last_line`,
    /// `mleaderedit.arrowhead_size`, `mleaderedit.content`, `mleaderedit.text`,
    /// `mleaderedit.text_too_long`. No-op: `mleaderedit.unchanged` (no
    /// transaction).
    pub(crate) fn mleader_edit(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::MLeaderEdit(payload) = &command.payload else {
            return Err(invalid(
                "mleaderedit",
                "payload",
                "MLEADEREDIT needs an MLeaderEdit { action } payload; the current selection is \
                 the object input",
            ));
        };
        let leaders = self.resolve_selected_leaders(session, command, "mleaderedit")?;
        if leaders.is_empty() {
            return Err(invalid(
                "mleaderedit",
                "selection",
                "MLEADEREDIT needs at least one selected MULTILEADER",
            ));
        }
        let mut targets: Vec<(DbEntity, DbEntity)> = Vec::with_capacity(leaders.len());
        let mut unchanged = 0usize;
        for resolved in &leaders {
            // `None` is the declared no-op: the stored line already carries
            // exactly the requested state, so staging it would bump the revision
            // and the undo stack for nothing.
            let Some(leader) = edit_leader_lines(&resolved.leader, &payload.action)? else {
                unchanged += 1;
                continue;
            };
            let mut after = resolved.entity.clone();
            after.geometry = SemanticGeometry::MultiLeader(Box::new(leader));
            targets.push((resolved.entity.clone(), after));
        }
        if targets.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "mleaderedit.unchanged".into(),
                    message: format!(
                        "MLEADEREDIT {}: every selected leader already stores that value; no \
                         transaction",
                        payload.action.token()
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let rewritten = targets.len();
        let mut outcome = self.update_entities(command, targets, "mleaderedit")?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mleaderedit.applied".into(),
            message: format!(
                "MLEADEREDIT {}: rewritten {rewritten} leader(s){}",
                payload.action.token(),
                if unchanged > 0 {
                    format!("; {unchanged} already stored that value")
                } else {
                    String::new()
                }
            ),
        });
        Ok(outcome)
    }
}
