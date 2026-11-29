#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `TEXTALIGN <mode>`: move the selected text to one common
    /// edge/centre measured from the estimated extents.
    pub(crate) fn text_align(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let edge = match &command.payload {
            CommandPayload::TextAlignEdges(request) => request.edge,
            CommandPayload::TextAlignSpacing(request) => {
                return self.text_align_spacing(session, command, request.spacing);
            }
            _ => {
                return Err(refusal(
                    "textalign.invalid_payload",
                    "TEXTALIGN needs a TextAlignEdges { edge } or TextAlignSpacing { spacing } \
                     payload (type `TEXTALIGN LEFT|RIGHT|CENTER|TOP|MIDDLE|BOTTOM|TOPLEFT|…` or \
                     `TEXTALIGN DISTRIBUTE [X|Y]`)",
                ));
            }
        };
        let document_id = command.document;
        let (candidate, targets) = self.text_align_targets(session, document_id, "textalign")?;
        if targets.len() < 2 {
            return Err(refusal(
                "textalign.needs_two",
                format!(
                    "TEXTALIGN needs at least two Text/MText targets, got {}",
                    targets.len()
                ),
            ));
        }
        let min_x = targets
            .iter()
            .map(|(_, bounds)| bounds.min_x)
            .fold(f64::INFINITY, f64::min);
        let max_x = targets
            .iter()
            .map(|(_, bounds)| bounds.max_x)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = targets
            .iter()
            .map(|(_, bounds)| bounds.min_y)
            .fold(f64::INFINITY, f64::min);
        let max_y = targets
            .iter()
            .map(|(_, bounds)| bounds.max_y)
            .fold(f64::NEG_INFINITY, f64::max);
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for (source, bounds) in targets {
            let mut after = source.clone();
            let mut moved = false;
            if let Some((current, target)) = align_x(edge, &bounds, min_x, max_x) {
                moved |= shift_text(&mut after, current, target, 0.0);
            }
            if let Some((current, target)) = align_y(edge, &bounds, min_y, max_y) {
                moved |= shift_text(&mut after, current, target, 1.0);
            }
            if moved {
                planned.push((source, after));
            }
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "textalign.unchanged",
                format!(
                    "TEXTALIGN {:?}: every target already lies on the common edge/centre; \
                     nothing was written",
                    edge
                ),
                Vec::new(),
            ));
        }
        let (objects, change_set) = commit_text_updates(
            self,
            document_id,
            candidate,
            &planned,
            "text align",
            "text align",
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.textalign".into(),
                message: format!(
                    "TEXTALIGN {:?}: moved {} of the selected text entities using the \
                     estimated bounds (width = height × character count, height = glyph \
                     height; rotation ignored)",
                    edge,
                    planned.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `TEXTALIGN DISTRIBUTE [X|Y]`: equal gaps between consecutive estimated
    /// extents; the first and last extents stay fixed.
    ///
    /// `SETSPACING [<distance> [X|Y]]` lays the extents out at a fixed gap with
    /// only the first extent fixed, `CURRENTVERTICAL`/`CURRENTHORIZONTAL` align
    /// every text by its own stored justification against the first target's
    /// corresponding edge/centre.
    fn text_align_spacing(
        &mut self,
        session: &SessionState,
        command: &Command,
        spacing: TextAlignSpacing,
    ) -> CadResult<CommandOutcome> {
        let axis = match spacing {
            TextAlignSpacing::Distribute(axis) => axis,
            TextAlignSpacing::SetSpacing { distance, axis } => {
                let Some(distance) = distance else {
                    return Err(refusal(
                        "textalign.set_spacing_needs_value",
                        "TEXTALIGN SETSPACING needs a numeric spacing value \
                         (`TEXTALIGN SETSPACING <distance> [X|Y]`); nothing was written",
                    ));
                };
                return self.text_align_set_spacing(session, command, distance, axis);
            }
            TextAlignSpacing::CurrentVertical => {
                return self.text_align_current(session, command, TextAlignAxis::Y);
            }
            TextAlignSpacing::CurrentHorizontal => {
                return self.text_align_current(session, command, TextAlignAxis::X);
            }
        };
        let document_id = command.document;
        let (candidate, targets) = self.text_align_targets(session, document_id, "textalign")?;
        if targets.len() < 3 {
            return Err(refusal(
                "textalign.distribute_needs_three",
                format!(
                    "TEXTALIGN DISTRIBUTE needs at least three Text/MText targets, got {}",
                    targets.len()
                ),
            ));
        }
        let order = reading_order(&targets, axis);
        let count = targets.len();
        // Free span: first leading edge to last trailing edge, minus every
        // extent. `count - 1` gaps, hence one gap per interval.
        let free = match axis {
            TextAlignAxis::Y => {
                let first_top = targets[order[0]].1.max_y;
                let last_bottom = targets[order[count - 1]].1.min_y;
                let total: f64 = order.iter().map(|&index| targets[index].1.height()).sum();
                (first_top - last_bottom) - total
            }
            TextAlignAxis::X => {
                let first_left = targets[order[0]].1.min_x;
                let last_right = targets[order[count - 1]].1.max_x;
                let total: f64 = order.iter().map(|&index| targets[index].1.width()).sum();
                (last_right - first_left) - total
            }
        };
        let gap = free / (count - 1) as f64;
        if !gap.is_finite() {
            return Err(refusal(
                "textalign.degenerate",
                "TEXTALIGN DISTRIBUTE produced a non-finite gap from the estimated extents",
            ));
        }
        // Walk the reading order, carrying the trailing edge of the previously
        // placed extent. The first and last extents are never moved.
        let mut previous_edge = match axis {
            TextAlignAxis::Y => targets[order[0]].1.min_y,
            TextAlignAxis::X => targets[order[0]].1.max_x,
        };
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for (position, &index) in order.iter().enumerate().skip(1) {
            let (source, bounds) = &targets[index];
            let (current, target) = match axis {
                TextAlignAxis::Y => (bounds.max_y, previous_edge - gap),
                TextAlignAxis::X => (bounds.min_x, previous_edge + gap),
            };
            // The last extent is fixed; its computed target is the validation
            // invariant of the free-span arithmetic, not a write.
            if position + 1 < count {
                let mut after = source.clone();
                if shift_text(
                    &mut after,
                    current,
                    target,
                    if axis == TextAlignAxis::Y { 1.0 } else { 0.0 },
                ) {
                    planned.push((source.clone(), after));
                }
            }
            previous_edge = match axis {
                TextAlignAxis::Y => target - bounds.height(),
                TextAlignAxis::X => target + bounds.width(),
            };
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "textalign.unchanged",
                format!(
                    "TEXTALIGN DISTRIBUTE {axis:?}: the gaps are already equal; nothing was \
                     written"
                ),
                Vec::new(),
            ));
        }
        let (objects, change_set) = commit_text_updates(
            self,
            document_id,
            candidate,
            &planned,
            "text align",
            "text align",
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.textalign".into(),
                message: format!(
                    "TEXTALIGN DISTRIBUTE {axis:?}: moved {} interior text entities to equal \
                     gaps ({} targets, estimated bounds, first and last fixed)",
                    planned.len(),
                    count
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `TEXTALIGN SETSPACING <distance> [X|Y]`: fixed gap between consecutive
    /// estimated extents, first extent fixed, every later extent moved.
    fn text_align_set_spacing(
        &mut self,
        session: &SessionState,
        command: &Command,
        distance: f64,
        axis: TextAlignAxis,
    ) -> CadResult<CommandOutcome> {
        if !distance.is_finite() || distance < 0.0 {
            return Err(refusal(
                "textalign.invalid_spacing",
                format!(
                    "TEXTALIGN SETSPACING needs a finite, non-negative distance, got {distance}"
                ),
            ));
        }
        let document_id = command.document;
        let (candidate, targets) = self.text_align_targets(session, document_id, "textalign")?;
        if targets.len() < 2 {
            return Err(refusal(
                "textalign.needs_two",
                format!(
                    "TEXTALIGN SETSPACING needs at least two Text/MText targets, got {}",
                    targets.len()
                ),
            ));
        }
        let order = reading_order(&targets, axis);
        let mut previous_edge = match axis {
            TextAlignAxis::Y => targets[order[0]].1.min_y,
            TextAlignAxis::X => targets[order[0]].1.max_x,
        };
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for &index in order.iter().skip(1) {
            let (source, bounds) = &targets[index];
            let (current, target) = match axis {
                TextAlignAxis::Y => (bounds.max_y, previous_edge - distance),
                TextAlignAxis::X => (bounds.min_x, previous_edge + distance),
            };
            let mut after = source.clone();
            let shifted = shift_text(
                &mut after,
                current,
                target,
                if axis == TextAlignAxis::Y { 1.0 } else { 0.0 },
            );
            let moved_bounds = shift_bounds(*bounds, target - current, axis);
            if shifted {
                planned.push((source.clone(), after));
            }
            previous_edge = match axis {
                TextAlignAxis::Y => moved_bounds.min_y,
                TextAlignAxis::X => moved_bounds.max_x,
            };
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "textalign.unchanged",
                format!(
                    "TEXTALIGN SETSPACING {axis:?} {distance}: every extent already sits at that \
                     spacing; nothing was written"
                ),
                Vec::new(),
            ));
        }
        let moved = planned.len();
        let (objects, change_set) = commit_text_updates(
            self,
            document_id,
            candidate,
            &planned,
            "text align",
            "text align",
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.textalign".into(),
                message: format!(
                    "TEXTALIGN SETSPACING {axis:?} {distance}: placed {moved} text entities at a \
                     fixed gap from the previous extent (first target fixed, estimated bounds)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `TEXTALIGN CURRENTVERTICAL|CURRENTHORIZONTAL`: align every text by its own
    /// stored justification against the first target's matching edge/centre.
    fn text_align_current(
        &mut self,
        session: &SessionState,
        command: &Command,
        axis: TextAlignAxis,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let (candidate, targets) = self.text_align_targets(session, document_id, "textalign")?;
        if targets.len() < 2 {
            return Err(refusal(
                "textalign.needs_two",
                format!(
                    "TEXTALIGN {} needs at least two Text/MText targets, got {}",
                    current_mode_name(axis),
                    targets.len()
                ),
            ));
        }
        let reference_line = match axis {
            TextAlignAxis::Y => vertical_anchor(&targets[0].0, &targets[0].1)?,
            TextAlignAxis::X => horizontal_anchor(&targets[0].0, &targets[0].1)?,
        };
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for (source, bounds) in targets.iter().skip(1) {
            let current = match axis {
                TextAlignAxis::Y => vertical_anchor(source, bounds)?,
                TextAlignAxis::X => horizontal_anchor(source, bounds)?,
            };
            let mut after = source.clone();
            if shift_text(
                &mut after,
                current,
                reference_line,
                if axis == TextAlignAxis::Y { 1.0 } else { 0.0 },
            ) {
                planned.push((source.clone(), after));
            }
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "textalign.unchanged",
                format!(
                    "TEXTALIGN {}: every target already shares the reference justification line; \
                     nothing was written",
                    current_mode_name(axis)
                ),
                Vec::new(),
            ));
        }
        let moved = planned.len();
        let (objects, change_set) = commit_text_updates(
            self,
            document_id,
            candidate,
            &planned,
            "text align",
            "text align",
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.textalign".into(),
                message: format!(
                    "TEXTALIGN {}: aligned {moved} text entities by their own stored \
                     justification to the first target's line (estimated bounds)",
                    current_mode_name(axis)
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
