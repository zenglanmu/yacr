
impl Application {
    /// Re-run the applied chain for one target with an optional edited row.
    pub(crate) fn rebuild_feature_chain(
        &self,
        document: DocumentId,
        target: EntityId,
        source_rows: &[crate::FeatureHistoryRow],
        edit: Option<(u32, f64)>,
        limit: Option<u32>,
        generation: u64,
    ) -> CadResult<RebuildOutcome> {
        let mut rows: Vec<crate::FeatureHistoryRow> = source_rows
            .iter()
            .filter(|row| row.target == target)
            .filter(|row| limit.is_none_or(|limit| row.order <= limit))
            .cloned()
            .collect();
        rows.sort_by_key(|row| row.order);
        let base = rows
            .iter()
            .position(|row| {
                matches!(
                    row.operation,
                    cad_db::FeatureOperation::Extrude
                        | cad_db::FeatureOperation::Revolve
                        | cad_db::FeatureOperation::Loft
                        | cad_db::FeatureOperation::Sweep
                )
            })
            .ok_or_else(|| {
                invalid(
                    "feature.rebuild_missing_base",
                    format!(
                        "body {} has no applied extrude, revolve, loft or sweep base",
                        target.0
                    ),
                )
            })?;
        if rows[..base].iter().any(|row| {
            !matches!(
                row.operation,
                cad_db::FeatureOperation::Extrude
                    | cad_db::FeatureOperation::Revolve
                    | cad_db::FeatureOperation::Loft
                    | cad_db::FeatureOperation::Sweep
            )
        }) {
            return Err(CadError::Unsupported(
                "feature.rebuild_unsupported: rows before the base extrude, revolve, loft or \
                 sweep cannot be rebuilt"
                    .into(),
            ));
        }
        let base_row = rows[base].clone();
        if base_row.operation == cad_db::FeatureOperation::Loft {
            if base_row.loft_closed.is_none() {
                return Err(invalid(
                    "feature.loft_closed_missing",
                    format!(
                        "the loft base row {} has no loft_closed flag; refusing to guess \
                         whether the profiles were lofted open or closed",
                        base_row.order
                    ),
                ));
            }
            if base_row.symmetric {
                return Err(invalid(
                    "feature.rebuild_value",
                    "the loft base row cannot be symmetric",
                ));
            }
            if edit.is_some_and(|(order, _)| order == base_row.order) {
                return Err(CadError::Unsupported(
                    "feature.edit_unsupported: loft has no editable distance or angle".into(),
                ));
            }
        }
        if base_row.operation == cad_db::FeatureOperation::Sweep {
            if base_row.sweep_twist.is_none() || base_row.sweep_twist_law.is_none() {
                return Err(invalid(
                    "feature.sweep_settings_missing",
                    format!(
                        "the sweep base row {} has no sweep_twist and sweep_twist_law settings; \
                         refusing to guess the sweep twist",
                        base_row.order
                    ),
                ));
            }
            if base_row.symmetric {
                return Err(invalid(
                    "feature.rebuild_value",
                    "the sweep base row cannot be symmetric",
                ));
            }
            if edit.is_some_and(|(order, _)| order == base_row.order) {
                return Err(CadError::Unsupported(
                    "feature.edit_unsupported: sweep has no editable distance or angle".into(),
                ));
            }
        }
        let edited_base =
            edit.and_then(|(order, value)| (order == base_row.order).then_some(value));
        let base_value: Option<f64> = match base_row.operation {
            cad_db::FeatureOperation::Extrude => {
                let base_value = match edited_base {
                    Some(value) => value,
                    None => base_row.value.ok_or_else(|| {
                        invalid("feature.rebuild_value", "the extrude row has no distance")
                    })?,
                };
                let value = validate_extrude_distance(base_value)?;
                Some(if base_row.symmetric {
                    value.abs()
                } else {
                    value
                })
            }
            cad_db::FeatureOperation::Revolve => {
                let base_value = match edited_base {
                    Some(value) => value,
                    None => base_row.value.ok_or_else(|| {
                        invalid("feature.rebuild_value", "the revolve row has no angle")
                    })?,
                };
                if base_row.symmetric {
                    return Err(invalid(
                        "feature.rebuild_value",
                        "the revolve base row cannot be symmetric",
                    ));
                }
                Some(validate_revolve_angle(base_value)?)
            }
            cad_db::FeatureOperation::Loft => None,
            cad_db::FeatureOperation::Sweep => None,
            _ => unreachable!("the base row was found as an extrude, revolve, loft or sweep row"),
        };
        let modeler = self.solid_modeler.clone();
        // The loft base and the multi-station sweep base build their B-reps
        // analytically and need no modeler; an extrude/revolve base, a
        // single-segment sweep base (handled in its dispatch below) and every
        // downstream cut/shell keep the old eager refusal where they need one.
        if !matches!(
            base_row.operation,
            cad_db::FeatureOperation::Loft | cad_db::FeatureOperation::Sweep
        ) && modeler.is_none()
        {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        }
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "feature.rebuild_kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document, generation);
        let mut brep = match base_row.operation {
            cad_db::FeatureOperation::Extrude => {
                let modeler = require_modeler(&modeler)?;
                let distance = base_value.ok_or_else(|| {
                    invalid("feature.rebuild_value", "the extrude row has no distance")
                })?;
                let profile =
                    self.profile_from_refs(document, &refs_for(document, &base_row.inputs))?;
                extrude_brep(
                    modeler.as_ref(),
                    &stamp,
                    &profile,
                    distance,
                    base_row.symmetric,
                )?
            }
            cad_db::FeatureOperation::Revolve => {
                let modeler = require_modeler(&modeler)?;
                let angle = base_value.ok_or_else(|| {
                    invalid("feature.rebuild_value", "the revolve row has no angle")
                })?;
                let setup = self.revolve_setup(
                    document,
                    &refs_for(document, &base_row.inputs),
                    DEFAULT_REVOLVE_AXIS_CODE,
                )?;
                let (brep, _) = revolve_brep(modeler.as_ref(), &stamp, &setup, angle)?;
                brep
            }
            cad_db::FeatureOperation::Loft => {
                let closed = base_row.loft_closed.ok_or_else(|| {
                    invalid(
                        "feature.loft_closed_missing",
                        format!(
                            "the loft base row {} has no loft_closed flag; refusing to guess \
                             whether the profiles were lofted open or closed",
                            base_row.order
                        ),
                    )
                })?;
                let drawing = self.drawing(document)?;
                crate::app_loft_geom::rebuild_loft_brep(drawing, &base_row.inputs, closed)?
            }
            cad_db::FeatureOperation::Sweep => {
                let twist_degrees = base_row.sweep_twist.ok_or_else(|| {
                    invalid(
                        "feature.sweep_settings_missing",
                        format!(
                            "the sweep base row {} has no sweep_twist setting; refusing to \
                             guess the sweep twist",
                            base_row.order
                        ),
                    )
                })?;
                let law_number = base_row.sweep_twist_law.ok_or_else(|| {
                    invalid(
                        "feature.sweep_settings_missing",
                        format!(
                            "the sweep base row {} has no sweep_twist_law setting; refusing to \
                             guess the sweep twist law",
                            base_row.order
                        ),
                    )
                })?;
                let drawing = self.drawing(document)?;
                let placed = crate::app_sweep_geom::place(
                    drawing,
                    document,
                    &refs_for(document, &base_row.inputs),
                    twist_degrees,
                    law_number,
                )?;
                if placed.is_multi() {
                    placed.multi_brep()?.0
                } else {
                    let modeler = require_modeler(&modeler)?;
                    placed.single_brep(modeler.as_ref(), stamp.clone())?.0
                }
            }
            _ => unreachable!("the base row was found as an extrude, revolve, loft or sweep row"),
        };
        let mut values = if matches!(
            base_row.operation,
            cad_db::FeatureOperation::Loft | cad_db::FeatureOperation::Sweep
        ) {
            Vec::new()
        } else {
            vec![(base_row.order, base_value)]
        };
        for row in rows.iter().skip(base + 1) {
            let edited = edit
                .filter(|(order, _)| *order == row.order)
                .map(|(_, value)| value);
            match row.operation {
                cad_db::FeatureOperation::Extrude
                | cad_db::FeatureOperation::Revolve
                | cad_db::FeatureOperation::Loft
                | cad_db::FeatureOperation::Sweep => {
                    return Err(CadError::Unsupported(
                        "feature.rebuild_unsupported: a target with more than one base feature is not modelled"
                            .into(),
                    ))
                }
                cad_db::FeatureOperation::BooleanSubtract => {
                    let modeler = require_modeler(&modeler)?;
                    let profile = self.profile_from_refs(document, &refs_for(document, &row.inputs))?;
                    // A non-symmetric row's recorded value is the blind depth;
                    // a symmetric row's value is its mid-plane total width.
                    // `FEATUREEDIT` on the cut row overrides either one.
                    let requested = if row.symmetric {
                        edited
                    } else {
                        edited.or(row.value)
                    };
                    let (next, distance) = cut_brep(
                        modeler.as_ref(),
                        &stamp,
                        &brep,
                        &profile,
                        requested,
                        row.symmetric,
                    )?;
                    brep = next;
                    // Keep a through-all row as through-all (`None`) so a
                    // later rebuild recomputes its reach again; blind and
                    // symmetric rows keep their explicit distance.
                    let stored = if row.symmetric || requested.is_some() {
                        Some(distance)
                    } else {
                        None
                    };
                    values.push((row.order, stored));
                }
                cad_db::FeatureOperation::Shell => {
                    let modeler = require_modeler(&modeler)?;
                    let wall = edited.or(row.value).ok_or_else(|| {
                        invalid("feature.rebuild_value", "the shell row has no wall value")
                    })?;
                    if !(wall.is_finite() && wall > 0.0) {
                        return Err(invalid(
                            "feature.rebuild_shell",
                            format!("the shell wall {wall} is not a positive finite length"),
                        ));
                    }
                    let opening = match row.opening.as_deref() {
                        None => crate::app_shell::DEFAULT_OPENING,
                        Some(label) => {
                            crate::app_shell::parse_opening_label(label).ok_or_else(|| {
                                invalid(
                                    "feature.rebuild_shell_opening",
                                    format!("the shell row names unknown opening face {label:?}"),
                                )
                            })?
                        }
                    };
                    brep = crate::app_shell::rebuild_shell_brep(
                        modeler.as_ref(),
                        stamp.clone(),
                        &brep,
                        wall,
                        opening,
                    )?;
                    values.push((row.order, Some(wall)));
                }
                other => {
                    return Err(CadError::Unsupported(format!(
                        "feature.rebuild_unsupported: {} has no rebuild evaluator",
                        other.as_token()
                    )))
                }
            }
        }
        Ok(RebuildOutcome { brep, values })
    }
}

fn require_modeler(modeler: &Option<Arc<dyn SolidModeler>>) -> CadResult<Arc<dyn SolidModeler>> {
    modeler.clone().ok_or_else(|| {
        CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
    })
}

fn refs_for(document: DocumentId, ids: &[EntityId]) -> Vec<SelectionRef> {
    ids.iter()
        .map(|entity| SelectionRef {
            document,
            entity: *entity,
            instance: cad_domain::InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
