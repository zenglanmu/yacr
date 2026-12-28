#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const INSERT_SIMILARITY_TOLERANCE: f64 = 1e-9;
pub(crate) const PARALLEL_TOLERANCE: f64 = 1e-9;
pub(crate) const FLAT_TOLERANCE: f64 = 1e-9;
pub(crate) fn invalid(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}
pub(crate) fn unsupported(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{prefix}.{code}: {detail}"))
}
/// The `centermark.applied` message: the model-space and paper-space branches
/// share this exact text (no model/sheet wording difference).
pub(crate) fn centermark_applied_message(arm: Option<crate::CenterArm>) -> String {
    match arm {
        None => "CENTERMARK: arm length is 10% of the source radius (the declared \
                  default; pass `CENTERMARK ARM <distance>` or `CENTERMARK <factor>x` \
                  to override)"
            .into(),
        Some(crate::CenterArm::Absolute(value)) => {
            format!("CENTERMARK: arm length {value} drawing units")
        }
        Some(crate::CenterArm::Factor(factor)) => {
            format!("CENTERMARK: arm length is {factor} x the source radius")
        }
    }
}
/// The `centerline.applied` message shared by the model-space and paper-space
/// branches.
pub(crate) fn centerline_applied_message(extension: f64, gap: f64) -> String {
    format!(
        "CENTERLINE: one midway LINE across the projection overlap with extension {} \
         and gap {}",
        extension, gap
    )
}
/// One new top-level model-space entity a Wave 4 command will insert.
pub(crate) struct NewProduct {
    pub(crate) layer: LayerId,
    pub(crate) type_key: String,
    pub(crate) geometry: SemanticGeometry,
}
impl Application {
    /// Dispatch a Wave 4 real edit by its selector.
    pub(crate) fn extended_edit4(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            ExtendedCommandId::CenterMark => self.center_mark(session, command),
            ExtendedCommandId::CenterLine => self.center_line(session, command),
            ExtendedCommandId::NCopy => self.ncopy(session, command),
            ExtendedCommandId::CopyToLayer | ExtendedCommandId::DashCopyToLayer => {
                self.copy_to_layer(session, command, ext.selector())
            }
            ExtendedCommandId::CDOrder => self.cdorder(session, command),
            ExtendedCommandId::Flatten => self.flatten(session, command),
            ExtendedCommandId::XPlode => self.xplode(session, command),
            ExtendedCommandId::BTrim | ExtendedCommandId::BExtend => {
                self.block_trim_extend(session, command, ext)
            }
            ExtendedCommandId::Change | ExtendedCommandId::ChProp => {
                self.change_properties(session, command, ext)
            }
            other => Err(invalid(
                "extended4",
                "dispatch",
                format!("{} is not a Wave 4 edit", other.selector()),
            )),
        }
    }

    /// `CENTERMARK`: two crossing LINEs at each selected CIRCLE/ARC centre.
    ///
    /// The arm defaults to **10% of the source radius** (the previously fixed
    /// rule). The typed `CENTERMARK ARM <distance>` / `CENTERMARK <factor>x`
    /// option overrides it with an absolute length or a radius factor.
    fn center_mark(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let options = match &command.payload {
            CommandPayload::None => crate::CenterMarkCommand {
                arm: None,
                slot: None,
            },
            CommandPayload::Center(center) => match center {
                crate::CenterEditPayload::Mark(options) => *options,
                crate::CenterEditPayload::Line(_) => {
                    return Err(invalid(
                        "centermark",
                        "payload",
                        "CENTERMARK received the CENTERLINE option payload",
                    ))
                }
            },
            _ => {
                return Err(invalid(
                    "centermark",
                    "payload",
                    "CENTERMARK takes no payload or its typed arm option",
                ))
            }
        };
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("centermark", "not_addressable", "document not open"))?
            .drawing
            .clone();
        if let SpaceId::Paper(layout) = session.active_space {
            return self.paper_center_mark(session, command, layout, &drawing, options);
        }
        let entities = resolve_direct(session, &drawing, command, "centermark", true)?;

        if let Some(mode) = options.slot {
            let items: Vec<(u128, SemanticGeometry)> = entities
                .iter()
                .map(|entity| (entity.id.0, entity.geometry.clone()))
                .collect();
            let shape = slot_shape(&items)?;
            let geometries = slot_mark_geometries(&shape, mode, options.arm)?;
            let mut outcome =
                self.commit_new_entities(session, command, geometries, "centermark")?;
            outcome.diagnostics.push(Diagnostic {
                object: None,
                code: "centermark.applied".into(),
                message: centermark_applied_message(options.arm),
            });
            return Ok(outcome);
        }

        let mut geometries = Vec::with_capacity(entities.len() * 2);
        for entity in &entities {
            let (center, radius) = match &entity.geometry {
                SemanticGeometry::Circle { center, radius, .. }
                | SemanticGeometry::Arc { center, radius, .. } => (*center, *radius),
                other => {
                    return Err(unsupported(
                        "centermark",
                        "unsupported",
                        format!(
                            "entity {} is {}; CENTERMARK supports CIRCLE and ARC only",
                            entity.id.0,
                            class_name(other)
                        ),
                    ))
                }
            };
            if !radius.is_finite() || radius <= 0.0 {
                return Err(invalid(
                    "centermark",
                    "degenerate",
                    format!("entity {} has a non-positive radius", entity.id.0),
                ));
            }
            let arm = match options.arm {
                None => radius * 0.10,
                Some(crate::CenterArm::Absolute(value)) => value,
                Some(crate::CenterArm::Factor(factor)) => radius * factor,
            };
            if !arm.is_finite() || arm <= 0.0 {
                return Err(invalid(
                    "centermark",
                    "invalid_arm",
                    format!(
                        "entity {} would get the degenerate centre-mark arm {arm}; \
                         CENTERMARK needs a positive finite arm",
                        entity.id.0
                    ),
                ));
            }
            geometries.push(SemanticGeometry::Line {
                start: Point3 {
                    x: center.x - arm,
                    y: center.y,
                    z: center.z,
                },
                end: Point3 {
                    x: center.x + arm,
                    y: center.y,
                    z: center.z,
                },
            });
            geometries.push(SemanticGeometry::Line {
                start: Point3 {
                    x: center.x,
                    y: center.y - arm,
                    z: center.z,
                },
                end: Point3 {
                    x: center.x,
                    y: center.y + arm,
                    z: center.z,
                },
            });
        }
        let mut outcome = self.commit_new_entities(session, command, geometries, "centermark")?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "centermark.applied".into(),
            message: centermark_applied_message(options.arm),
        });
        Ok(outcome)
    }

    /// `CENTERLINE`: one LINE between two selected LINEs.
    ///
    /// Parallel pairs keep the historical midway LINE across their projection
    /// overlap; non-parallel pairs produce the angle bisector through their XY
    /// intersection. The result is extended beyond both ends by `EXTENSION` and
    /// inset from both ends by `GAP`. Mixed selections are refused by name.
    fn center_line(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let options = match &command.payload {
            CommandPayload::None => crate::CenterLineCommand {
                extension: 0.0,
                gap: 0.0,
            },
            CommandPayload::Center(center) => match center {
                crate::CenterEditPayload::Line(options) => *options,
                crate::CenterEditPayload::Mark(_) => {
                    return Err(invalid(
                        "centerline",
                        "payload",
                        "CENTERLINE received the CENTERMARK option payload",
                    ))
                }
            },
            _ => {
                return Err(invalid(
                    "centerline",
                    "payload",
                    "CENTERLINE takes no payload or its typed extension/gap options",
                ))
            }
        };
        if !options.extension.is_finite()
            || !options.gap.is_finite()
            || options.extension < 0.0
            || options.gap < 0.0
        {
            return Err(invalid(
                "centerline",
                "invalid_option",
                format!(
                    "CENTERLINE extension and gap must be finite and non-negative, got \
                     extension {} gap {}",
                    options.extension, options.gap
                ),
            ));
        }
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("centerline", "not_addressable", "document not open"))?
            .drawing
            .clone();
        if let SpaceId::Paper(layout) = session.active_space {
            return self.paper_center_line(session, command, layout, &drawing, options);
        }
        let entities = resolve_direct(session, &drawing, command, "centerline", true)?;
        if entities.len() != 2 {
            return Err(invalid(
                "centerline",
                "selection",
                format!(
                    "CENTERLINE needs exactly two selected LINEs, got {}",
                    entities.len()
                ),
            ));
        }
        let (a, b) =
            match (&entities[0].geometry, &entities[1].geometry) {
                (
                    SemanticGeometry::Line { start: a0, end: a1 },
                    SemanticGeometry::Line { start: b0, end: b1 },
                ) => ((*a0, *a1), (*b0, *b1)),
                _ => return Err(unsupported(
                    "centerline",
                    "unsupported",
                    "CENTERLINE supports exactly two LINEs; mixed or non-LINE selection refused",
                )),
            };
        let mut line = centerline_between(a, b)?;
        extend_centerline(&mut line, options.extension, options.gap)?;
        let mut outcome = self.commit_new_entities(session, command, vec![line], "centerline")?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "centerline.applied".into(),
            message: centerline_applied_message(options.extension, options.gap),
        });
        Ok(outcome)
    }

    /// `COPYTOLAYER` / `-COPYTOLAYER`: copy the remaining selection onto the
    /// first selected entity's layer as new ids (originals untouched).
    fn copy_to_layer(
        &mut self,
        session: &SessionState,
        command: &Command,
        selector: &str,
    ) -> CadResult<CommandOutcome> {
        let prefix = if selector.starts_with('-') {
            "-copytolayer"
        } else {
            "copytolayer"
        };
        require_none_payload(command, selector)?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid(prefix, "not_addressable", "document not open"))?
            .drawing
            .clone();
        let entities = resolve_direct(session, &drawing, command, prefix, true)?;
        let target_layer = entities[0].layer;
        if entities.len() == 1 {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: format!("{prefix}.unchanged"),
                    message: format!(
                        "{selector}: only one entity is selected; there is nothing to copy onto \
                         the target layer"
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut products = Vec::with_capacity(entities.len() - 1);
        for entity in &entities[1..] {
            products.push(NewProduct {
                layer: target_layer,
                type_key: entity.object.type_key.clone(),
                geometry: entity.geometry.clone(),
            });
        }
        let mut outcome = self.insert_products(command, products, prefix)?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: format!("{prefix}.partial"),
            message: format!(
                "{selector}: {} copies placed on layer {}; there is no layer prompt and block \
                 members/paper space are refused",
                outcome.objects.len(),
                drawing
                    .layer(target_layer)
                    .map(|layer| layer.name.as_str())
                    .unwrap_or("<unknown>")
            ),
        });
        Ok(outcome)
    }
}
