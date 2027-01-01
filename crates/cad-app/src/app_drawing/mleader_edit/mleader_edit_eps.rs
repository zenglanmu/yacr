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
    /// `MLEADERALIGN`: align, distribute or column-arrange the selected
    /// MULTILEADERs' annotation text.
    ///
    /// Refusals (named, nothing written): `mleaderalign.payload`,
    /// `mleaderalign.selection`, `mleaderalign.not_addressable`,
    /// `mleaderalign.target_missing`, `mleaderalign.space`,
    /// `mleaderalign.not_mleader`, `mleaderalign.content`,
    /// `mleaderalign.reserved_breaks`, `mleaderalign.plane`,
    /// `mleaderalign.spacing`, `mleaderalign.column_count`. No-op:
    /// `mleaderalign.unchanged` (no transaction).
    pub(crate) fn mleader_align(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::MLeaderAlign(payload) = &command.payload else {
            return Err(invalid(
                "mleaderalign",
                "payload",
                "MLEADERALIGN needs an MLeaderAlign { mode, spacing, columns } payload; the \
                 current selection is the object input",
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
        // The pitch is validated once for every mode: finite and strictly
        // positive when the payload carries one.
        let spacing = match payload.spacing {
            Some(value) => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(invalid(
                        "mleaderalign",
                        "spacing",
                        format!("the spacing must be finite and positive, got {value}"),
                    ));
                }
                Some(value)
            }
            None => None,
        };
        // `COLUMN <count> <spacing>` is the only mode that takes a column count:
        // a count without COLUMN, or a COLUMN without a valid count/pitch, is a
        // payload-integrity refusal, never a silent default.
        let column_count: usize = match payload.mode {
            MLeaderAlignMode::Column => {
                let Some(count) = payload.columns else {
                    return Err(invalid(
                        "mleaderalign",
                        "column_count",
                        "MLEADERALIGN COLUMN needs a column count (a positive whole number of \
                         columns)",
                    ));
                };
                if count == 0 || count > leaders.len() {
                    return Err(invalid(
                        "mleaderalign",
                        "column_count",
                        format!(
                            "MLEADERALIGN COLUMN needs between 1 and {} columns for {} selected \
                             leader(s), got {count}",
                            leaders.len(),
                            leaders.len()
                        ),
                    ));
                }
                if spacing.is_none() {
                    return Err(invalid(
                        "mleaderalign",
                        "spacing",
                        "MLEADERALIGN COLUMN needs a finite positive column pitch",
                    ));
                }
                count
            }
            _ => {
                if payload.columns.is_some() {
                    return Err(invalid(
                        "mleaderalign",
                        "payload",
                        format!(
                            "MLEADERALIGN {} does not take a column count; only COLUMN does",
                            payload.mode.token()
                        ),
                    ));
                }
                0
            }
        };
        let leader_count = leaders.len();
        // The current text locations; every entry is replaced by its target.
        let mut target_xy: Vec<(f64, f64)> = leaders
            .iter()
            .map(|resolved| {
                let location = resolved.leader.text().location;
                (location.x, location.y)
            })
            .collect();
        match payload.mode {
            MLeaderAlignMode::Left | MLeaderAlignMode::Right | MLeaderAlignMode::Center => {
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
                    _ => unreachable!("the outer arm selects the three alignment modes"),
                };
                if !target_x.is_finite() {
                    return Err(invalid(
                        "mleaderalign",
                        "spacing",
                        "the selected text positions do not define a finite alignment column",
                    ));
                }
                // Top-to-bottom order for spacing; ties keep selection order.
                let mut order: Vec<usize> = (0..leader_count).collect();
                order.sort_by(|&left, &right| {
                    leaders[right]
                        .leader
                        .text()
                        .location
                        .y
                        .total_cmp(&leaders[left].leader.text().location.y)
                });
                let anchor_y = leaders[order[0]].leader.text().location.y;
                for (rank, &index) in order.iter().enumerate() {
                    let y = match spacing {
                        Some(pitch) => anchor_y - pitch * rank as f64,
                        None => target_xy[index].1,
                    };
                    target_xy[index] = (target_x, y);
                }
            }
            MLeaderAlignMode::Distribute => {
                // Left-to-right order, ties keep the selection order. Without a
                // typed pitch the current span is divided into `n - 1` equal
                // gaps; with one, the leftmost text anchors and every rank steps
                // by that pitch. Y is kept.
                let mut order: Vec<usize> = (0..leader_count).collect();
                order.sort_by(|&left, &right| {
                    let a = leaders[left].leader.text().location.x;
                    let b = leaders[right].leader.text().location.x;
                    a.total_cmp(&b).then_with(|| left.cmp(&right))
                });
                let min_x = leaders[order[0]].leader.text().location.x;
                let max_x = leaders[order[leader_count - 1]].leader.text().location.x;
                let step = match spacing {
                    Some(pitch) => pitch,
                    None => (max_x - min_x) / (leader_count - 1) as f64,
                };
                for (rank, &index) in order.iter().enumerate() {
                    let x = min_x + step * rank as f64;
                    if !x.is_finite() {
                        return Err(invalid(
                            "mleaderalign",
                            "spacing",
                            format!(
                                "the distributed text X for entity {} is not finite (leftmost X \
                                 {min_x}, pitch {step})",
                                leaders[index].entity.id.0
                            ),
                        ));
                    }
                    target_xy[index] = (x, target_xy[index].1);
                }
            }
            MLeaderAlignMode::Column => {
                let Some(pitch) = spacing else {
                    unreachable!("COLUMN validated a pitch above")
                };
                // Top-to-bottom order, ties keep the selection order. The grid's
                // top-left cell is (minimum text X, maximum text Y) and rank
                // fills the rows row-major: `rank % columns` is the column,
                // `rank / columns` the row, `pitch` apart in both directions.
                let mut order: Vec<usize> = (0..leader_count).collect();
                order.sort_by(|&left, &right| {
                    leaders[right]
                        .leader
                        .text()
                        .location
                        .y
                        .total_cmp(&leaders[left].leader.text().location.y)
                });
                let anchor_x = target_xy
                    .iter()
                    .map(|&(x, _)| x)
                    .fold(f64::INFINITY, f64::min);
                let anchor_y = target_xy
                    .iter()
                    .map(|&(_, y)| y)
                    .fold(f64::NEG_INFINITY, f64::max);
                if !anchor_x.is_finite() || !anchor_y.is_finite() {
                    return Err(invalid(
                        "mleaderalign",
                        "spacing",
                        "the selected text positions do not define a finite grid anchor",
                    ));
                }
                for (rank, &index) in order.iter().enumerate() {
                    let column = rank % column_count;
                    let row = rank / column_count;
                    let x = anchor_x + pitch * column as f64;
                    let y = anchor_y - pitch * row as f64;
                    if !x.is_finite() || !y.is_finite() {
                        return Err(invalid(
                            "mleaderalign",
                            "spacing",
                            format!(
                                "the grid position for entity {} is not finite (anchor \
                                 ({anchor_x}, {anchor_y}), pitch {pitch})",
                                leaders[index].entity.id.0
                            ),
                        ));
                    }
                    target_xy[index] = (x, y);
                }
            }
        }

        let mut targets: Vec<(DbEntity, DbEntity)> = Vec::new();
        for (index, resolved) in leaders.iter().enumerate() {
            let current = resolved.leader.text().location;
            let (x, y) = target_xy[index];
            let target = Point3 { x, y, z: current.z };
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
            let message = match payload.mode {
                MLeaderAlignMode::Left | MLeaderAlignMode::Right | MLeaderAlignMode::Center => {
                    format!(
                        "MLEADERALIGN {}: every selected leader already sits on the {} column; no \
                     transaction",
                        payload.mode.token(),
                        target_xy[0].0
                    )
                }
                MLeaderAlignMode::Distribute => format!(
                    "MLEADERALIGN DISTRIBUTE: every selected leader already sits at the \
                     distributed text X positions{}; no transaction",
                    match spacing {
                        Some(pitch) => format!(" at pitch {pitch}"),
                        None => String::new(),
                    }
                ),
                MLeaderAlignMode::Column => format!(
                    "MLEADERALIGN COLUMN: every selected leader already sits on the \
                     {column_count}-column grid; no transaction"
                ),
            };
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "mleaderalign.unchanged".into(),
                    message,
                }],
                measurement: None,
                point_report: None,
            });
        }
        let count = targets.len();
        let applied = match payload.mode {
            MLeaderAlignMode::Left | MLeaderAlignMode::Right | MLeaderAlignMode::Center => format!(
                "MLEADERALIGN {}: aligned {count} leader(s) on X {}{}",
                payload.mode.token(),
                target_xy[0].0,
                match spacing {
                    Some(pitch) => format!(" and re-spaced them at pitch {pitch}"),
                    None => String::new(),
                }
            ),
            MLeaderAlignMode::Distribute => {
                let min_x = leaders
                    .iter()
                    .map(|resolved| resolved.leader.text().location.x)
                    .fold(f64::INFINITY, f64::min);
                let max_x = leaders
                    .iter()
                    .map(|resolved| resolved.leader.text().location.x)
                    .fold(f64::NEG_INFINITY, f64::max);
                format!(
                    "MLEADERALIGN DISTRIBUTE: distributed {count} leader(s) along X \
                     {min_x}..{max_x}{}",
                    match spacing {
                        Some(pitch) => format!(" at pitch {pitch}"),
                        None => String::new(),
                    }
                )
            }
            MLeaderAlignMode::Column => format!(
                "MLEADERALIGN COLUMN: arranged {count} leader(s) into {column_count} column(s) \
                 at pitch {}",
                spacing.unwrap_or(0.0)
            ),
        };
        let mut outcome = self.update_entities(command, targets, "mleaderalign")?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mleaderalign.applied".into(),
            message: applied,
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
