//! `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]`: named
//! view templates (`tables/view-templates.json`, `.ymodel` minor 106; a saved
//! row records the session detail level and active view filters and therefore
//! requires minor 113).
//!
//! A template captures six pieces of current view state:
//!
//! * the session 3D-body visual style (`session.view_extras.visual_style`,
//!   stored as its canonical `VisualStyleToken` spellings `SHADED`, `WIREFRAME`
//!   or `XRAY`);
//! * the document display record's shadow switches (`enabled`/`cast`), read
//!   from the open drawing's `tables/display.json`;
//! * the active viewport's plan view range (`top`/`cut`/`bottom`/`depth` and
//!   optional `crop`), or `null` when the active viewport has none (or is
//!   unknown); view range is view state, never drawing data;
//! * the drawing's active annotation scale name (`CANNOSCALE`), or `null` when
//!   the header stores none. SAVE captures the name only when it resolves in
//!   the drawing's `ACAD_SCALELIST`; an active scale absent from the table is
//!   not captured (stored as `null`) and is reported with the
//!   `viewtemplate.scale_unlisted` diagnostic.
//! * the session view detail level (`session.view_extras.detail_level()`,
//!   stored as its lower-case `DetailLevel::as_token()` spelling `coarse`,
//!   `medium` or `fine`). New saves always write the key (minor 112); old rows
//!   without the key stay readable and APPLY leaves the session level untouched.
//! * the session's active view-filter names (`session.active_view_filters`,
//!   sorted and unique). New saves always write the `filters` array (even when
//!   empty, raising the row to minor 113); old rows without the key stay
//!   readable and APPLY leaves the active filter list and the session hidden
//!   set untouched.
//!
//! # Actions
//!
//! * `SAVE <name>`: validate the name (`1..=64` characters, trimmed, no control
//!   characters, `viewtemplate.name`), capture the current state and upsert the
//!   row by name. An active annotation scale that is not in the drawing's
//!   `ACAD_SCALELIST` is not captured (`scale: null`) and reports
//!   `viewtemplate.scale_unlisted`, so SAVE never stores a name APPLY could not
//!   interpret on the same drawing. Writing the identical row is a no-op (no
//!   revision); otherwise the whole table is replaced as one revision with one
//!   `TableKind::ViewTemplates` dirty mark and no undo step. Answers
//!   `viewtemplate.saved`.
//! * `APPLY <name>`: require the template (`viewtemplate.not_found`), validate
//!   every field before touching anything, then apply: the visual style to the
//!   session, the plan view range to the active viewport when the template
//!   stored one (a missing active viewport is a diagnostic
//!   `viewtemplate.view_range_skipped`, never fabricated state), the shadow
//!   switches to the document display record through the ordinary display write
//!   path (`write_display`; one revision and one undo step when they change) and
//!   the active annotation scale to the drawing header (`CANNOSCALE`'s setter;
//!   one header revision, no undo step). A stored scale name that resolves in
//!   the drawing's `ACAD_SCALELIST` is applied, or skipped as unchanged when
//!   it already equals the active named scale. A stored scale name that does
//!   not resolve in the table but exactly equals the drawing's current active
//!   annotation scale name is also treated as unchanged: the header already
//!   holds that unlisted scale (for example the default `1:1` on a drawing
//!   whose `ACAD_SCALELIST` has no `1:1` row), so APPLY leaves the header, the
//!   revision and the undo state untouched without failing. That path exists
//!   for templates saved before SAVE stopped capturing unlisted active scales.
//!   Any other stored scale name that does not resolve refuses the whole
//!   command with `viewtemplate.scale` and zero state changes. Every filter
//!   name stored in `filters` must resolve in the drawing's
//!   `tables/view-filters.json`; a missing name (or missing table) refuses the
//!   whole command with `viewtemplate.filter_missing` and zero state changes.
//!   A template with
//!   `scale: null` or `view_range: null` records "not captured" and leaves the
//!   current value untouched. Because the display and header writers are two
//!   separate database writes, an APPLY that changes both raises two revisions
//!   and records one undo step for the display write; when neither changes, no
//!   revision is raised. Answers `viewtemplate.applied`.
//!   The stored detail level is applied to the session with the visual style;
//!   an old template row without `detail_level` is reported as skipped (not
//!   recorded) and leaves the current detail level unchanged. The session
//!   write raises no revision.
//!   The stored filter list is applied to the session after the other fields:
//!   for each name the current drawing's filter matches BIM elements (the same
//!   `ViewFilter::matches` semantics as `VIEWFILTER APPLY`) and their model-space
//!   `SelectionRef`s are inserted into `session.hidden_entities` (no document
//!   write, no revision); the session active filter list is **replaced** with
//!   the template's list (even when `filters` is empty). This is deliberately
//!   additive for the hidden set: existing hidden entities from previously
//!   applied filters are not un-hidden (the hidden set has no per-filter
//!   attribution), so `VIEWFILTER CLEAR` or `UNISOLATEOBJECTS` is needed to
//!   clear them. An old template row without `filters` is reported as skipped
//!   (not recorded); its APPLY leaves both the active filter list and the
//!   hidden set unchanged.
//! * `DELETE <name>`: remove the row; an empty table drops the slot (`None`),
//!   one revision, no undo step; an absent name refuses `viewtemplate.not_found`.
//!   Answers `viewtemplate.deleted`.
//! * `LIST` (also the bare `VIEWTEMPLATE`): read-only, reports the stored names
//!   in table order (`viewtemplate.listed`), changes no table and raises no
//!   revision.
//!
//! Every refusal happens before the document or session is touched. A payload
//! that is not this command (or whose action/name shape does not match the
//! action) refuses `viewtemplate.payload`; an unknown action refuses
//! `viewtemplate.action`.
//!
//! # Undo
//!
//! The table is document settings in the same `cad-db` side-table family as the
//! phasing, color-scheme and worksets tables; SAVE/DELETE raise one revision and
//! record no undo step (`cad_history` owns the future per-table patch lane;
//! `ViewTemplatesPatch` / `apply_view_templates_patches` exist for it). APPLY's
//! shadow write follows the existing `SHADOWS`/`FOG` path and therefore records
//! its own undo step; the header annotation-scale write records none, like
//! `CANNOSCALE`.

use std::sync::Arc;

use cad_db::{DisplayPatch, ViewTemplate, ViewTemplates, ViewTemplatesPatch};
use cad_domain::ViewRange;

use super::*;

impl Application {
    /// Apply one `VIEWTEMPLATE ...` command.
    pub(crate) fn view_template(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ViewTemplate(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "viewtemplate.payload",
                    "VIEWTEMPLATE takes SAVE|APPLY|DELETE <name> or LIST",
                ))
            }
        };
        let action = input.action.trim().to_ascii_uppercase();
        match action.as_str() {
            "LIST" => {
                if input.name.is_some() {
                    return Err(invalid(
                        "viewtemplate.payload",
                        "VIEWTEMPLATE LIST takes no template name",
                    ));
                }
                self.list_view_templates(command)
            }
            "SAVE" | "APPLY" | "DELETE" => {
                let raw_name = input.name.as_deref().ok_or_else(|| {
                    invalid(
                        "viewtemplate.payload",
                        format!("VIEWTEMPLATE {action} needs a template name"),
                    )
                })?;
                let name = validate_name(raw_name)?;
                match action.as_str() {
                    "SAVE" => self.save_view_template(session, command, &name),
                    "APPLY" => self.apply_view_template(session, command, &name),
                    "DELETE" => self.delete_view_template(command, &name),
                    _ => unreachable!("the action word was matched above"),
                }
            }
            _ => Err(invalid(
                "viewtemplate.action",
                format!(
                    "unknown VIEWTEMPLATE action {:?}; expected SAVE, APPLY, DELETE or LIST",
                    input.action
                ),
            )),
        }
    }

    /// `VIEWTEMPLATE LIST`: read-only report of the stored template names.
    fn list_view_templates(&self, command: &Command) -> CadResult<CommandOutcome> {
        let names = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .view_templates()
            .map(|table| table.names())
            .unwrap_or_default();
        let message = if names.is_empty() {
            "VIEWTEMPLATE: no view templates are stored in this document".to_string()
        } else {
            format!(
                "VIEWTEMPLATE: {} template(s): {}",
                names.len(),
                names.join(", ")
            )
        };
        Ok(view_template_outcome(
            "viewtemplate.listed",
            message,
            Vec::new(),
        ))
    }

    /// `VIEWTEMPLATE SAVE <name>`: capture the current view state.
    fn save_view_template(
        &mut self,
        session: &SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        let current = {
            let drawing = &self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
                .drawing;
            let shadows = drawing.display_settings().shadows;
            // Capture the active annotation scale only when its name resolves
            // in this drawing's ACAD_SCALELIST. An unlisted active scale (for
            // example an imported header naming a default `1:1` while the
            // table has no `1:1` row) cannot be re-applied through
            // `set_active_annotation_scale`, so the template stores `null` and
            // reports the skipped capture instead of saving a name that APPLY
            // would have to refuse.
            let (scale, unlisted_scale) = match drawing.active_annotation_scale() {
                Some(active) if drawing.scale_by_name(&active.name).is_some() => {
                    (Some(active.name.clone()), None)
                }
                Some(active) => (None, Some(active.name.clone())),
                None => (None, None),
            };
            let visual_style = session.view_extras.visual_style.name().to_string();
            let view_range = self
                .workspace
                .viewports
                .get(&command.viewport)
                .and_then(|viewport| viewport.view_range);
            let detail_level = session.view_extras.detail_level().as_token().to_string();
            let mut filters = session.active_view_filters.clone();
            filters.sort();
            filters.dedup();
            let template = ViewTemplate::new_with_detail_level(
                name,
                visual_style,
                shadows.enabled,
                shadows.cast,
                scale,
                view_range,
                Some(detail_level),
            )
            .and_then(|template| template.with_filters(Some(filters)))
            .map_err(|error| invalid("viewtemplate.template", error.to_string()))?;
            (drawing.view_templates(), template, unlisted_scale)
        };
        let (current, template, unlisted_scale) = current;
        let message = describe_saved(&template);
        let mut capture_diagnostics = Vec::new();
        if let Some(scale) = unlisted_scale {
            capture_diagnostics.push(Diagnostic {
                object: None,
                code: "viewtemplate.scale_unlisted".into(),
                message: format!(
                    "VIEWTEMPLATE: the active annotation scale {:?} is not in this drawing's \
                     ACAD_SCALELIST; template `{}` stores no scale and APPLY will leave the \
                     current active scale unchanged",
                    scale, template.name
                ),
            });
        }
        let mut templates = current
            .as_ref()
            .map(|table| table.templates.clone())
            .unwrap_or_default();
        match templates
            .iter_mut()
            .find(|existing| existing.name == template.name)
        {
            Some(existing) => *existing = template.clone(),
            None => templates.push(template.clone()),
        }
        let next = ViewTemplates::new(templates)
            .map_err(|error| invalid("viewtemplate.template", error.to_string()))?;
        if current.as_ref() == Some(&next) {
            return Ok(view_template_outcome(
                "viewtemplate.saved",
                format!("{message}; nothing was written"),
                capture_diagnostics,
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_view_templates(
            next,
            transaction,
            "VIEWTEMPLATE SAVE",
        )?;
        Ok(view_template_outcome(
            "viewtemplate.saved",
            message,
            capture_diagnostics,
        ))
    }

    /// `VIEWTEMPLATE APPLY <name>`: validate everything, then apply the
    /// stored view state.
    fn apply_view_template(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        // --- Read + validate everything before any state change -------------
        let (drawing, table) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            (document.drawing.clone(), document.drawing.view_templates())
        };
        let table = table.ok_or_else(|| not_found(name))?;
        let template = table.get(name).cloned().ok_or_else(|| not_found(name))?;
        template
            .validate()
            .map_err(|error| invalid("viewtemplate.template", error.to_string()))?;
        let range = template.view_range;
        if let Some(range) = &range {
            range
                .validate()
                .map_err(|error| invalid("viewtemplate.template", error.to_string()))?;
        }
        // Resolve the stored scale against the drawing's scale table before any
        // write: an unknown name refuses the whole APPLY with zero changes.
        // A name absent from the table but exactly equal to the drawing's
        // current active annotation scale is not an error: the header already
        // holds that unlisted scale (for example an old template that captured
        // a default `1:1` before SAVE stopped storing unlisted names), so the
        // scale is treated as unchanged and no header write happens.
        let scale_change: Option<String> = match &template.scale {
            Some(scale) => match drawing.scale_by_name(scale) {
                Some(row) => {
                    let resolved = row.name.clone();
                    let factor = row.factor();
                    let unchanged = drawing.active_annotation_scale().is_some_and(|active| {
                        active.name == resolved && active.value == factor && active.named
                    });
                    (!unchanged).then_some(resolved)
                }
                None if drawing
                    .active_annotation_scale()
                    .is_some_and(|active| active.name == *scale) =>
                {
                    None
                }
                None => {
                    return Err(invalid(
                        "viewtemplate.scale",
                        format!(
                            "view template `{}` stores scale {:?}, which is not in this \
                             drawing's ACAD_SCALELIST and is not the active annotation \
                             scale; nothing was changed",
                            template.name, scale
                        ),
                    ));
                }
            },
            None => None,
        };
        // Resolve every stored filter name before touching any state: a
        // missing filter (or missing table) refuses the whole APPLY. Matching
        // is pure, so the hidden-set inserts happen after the other writes.
        let filter_plan: Option<Vec<(String, Vec<cad_domain::EntityId>)>> = match &template.filters
        {
            Some(names) => {
                let filters = drawing.view_filters();
                let mut plan = Vec::with_capacity(names.len());
                for name in names {
                    let filter = filters
                        .as_ref()
                        .and_then(|table| table.get(name))
                        .ok_or_else(|| {
                            invalid(
                                "viewtemplate.filter_missing",
                                format!(
                                    "view template `{}` stores view filter {:?}, which is \
                                         not in this drawing's tables/view-filters.json; \
                                         nothing was changed",
                                    template.name, name
                                ),
                            )
                        })?;
                    let matched: Vec<cad_domain::EntityId> = drawing
                        .bim_elements()
                        .iter()
                        .filter(|(_, element)| filter.matches(element))
                        .map(|(id, _)| *id)
                        .collect();
                    plan.push((name.clone(), matched));
                }
                Some(plan)
            }
            None => None,
        };
        let filter_matched: usize = filter_plan
            .as_ref()
            .map(|plan| plan.iter().map(|(_, matched)| matched.len()).sum())
            .unwrap_or(0);
        let filter_name_count = template
            .filters
            .as_ref()
            .map(|names| names.len())
            .unwrap_or(0);
        let current_display = drawing.display_settings();
        let mut next_display = current_display;
        next_display.shadows.enabled = template.shadows_enabled;
        next_display.shadows.cast = template.shadows_cast;
        let shadows_changed = next_display != current_display;

        // --- Plan the session-only changes (read before writing) ------------
        let before_style = session.view_extras.visual_style;
        let style_changed = before_style.name() != template.visual_style.as_str();
        let detail_change = match &template.detail_level {
            Some(detail_level) => {
                Some(session.view_extras.detail_level().as_token() != detail_level.as_str())
            }
            None => None,
        };
        let viewport_exists = self.workspace.viewports.contains_key(&command.viewport);
        let view_range_change = match range {
            Some(range) if viewport_exists => Some(
                self.workspace
                    .viewports
                    .get(&command.viewport)
                    .is_none_or(|viewport| viewport.view_range != Some(range)),
            ),
            _ => None,
        };

        // --- Apply document state (validated above; the fallible writes) ----
        let mut wrote_document = false;
        if shadows_changed {
            self.write_display(
                command.document,
                DisplayPatch {
                    before: current_display,
                    after: next_display,
                },
                "VIEWTEMPLATE APPLY",
            )?;
            wrote_document = true;
        }
        let scale_status = match scale_change {
            Some(resolved) => {
                let transaction = crate::app_drawing::next_transaction_id();
                let document = self
                    .workspace
                    .documents
                    .get_mut(&command.document)
                    .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
                let changes = Arc::make_mut(&mut document.drawing).set_active_annotation_scale(
                    &resolved,
                    transaction,
                    "VIEWTEMPLATE APPLY",
                )?;
                debug_assert!(changes.before != changes.after);
                wrote_document = true;
                "changed"
            }
            None if template.scale.is_some() => "unchanged",
            None => "not recorded",
        };

        // --- Apply session state (infallible after validation) --------------
        session
            .view_extras
            .set_visual_style(&template.visual_style)
            .map_err(|error| invalid("viewtemplate.template", error.to_string()))?;
        let style_status = if style_changed {
            "changed"
        } else {
            "unchanged"
        };
        if let Some(detail_level) = &template.detail_level {
            session
                .view_extras
                .set_detail_level(detail_level)
                .map_err(|error| invalid("viewtemplate.template", error.to_string()))?;
        }
        let detail_status = match detail_change {
            Some(true) => "changed",
            Some(false) => "unchanged",
            None => "skipped (not recorded)",
        };
        let mut diagnostics = Vec::new();
        let view_range_status = match view_range_change {
            Some(changed) => {
                if changed {
                    if let (Some(range), Some(viewport)) =
                        (range, self.workspace.viewports.get_mut(&command.viewport))
                    {
                        viewport.view_range = Some(range);
                    }
                    "changed"
                } else {
                    "unchanged"
                }
            }
            None if range.is_some() => {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "viewtemplate.view_range_skipped".into(),
                    message: format!(
                        "VIEWTEMPLATE: the active viewport is unknown; the plan view range \
                         stored in template `{}` was skipped",
                        template.name
                    ),
                });
                "skipped"
            }
            None => "not recorded",
        };
        let shadows_status = if shadows_changed {
            "changed"
        } else {
            "unchanged"
        };
        // Apply the template's active view filters last. The active list is
        // replaced with the template's list; the session hidden set is additive
        // (existing hiding is never undone by an APPLY).
        let filters_status = match &filter_plan {
            Some(plan) => {
                let mut newly_hidden = 0_usize;
                for (_, matched) in plan {
                    for entity in matched {
                        let reference = crate::selection::model_ref(command.document, *entity);
                        if session.hidden_entities.insert(reference) {
                            newly_hidden += 1;
                        }
                    }
                }
                if newly_hidden > 0 {
                    session.begin_selecting();
                }
                if let Some(names) = &template.filters {
                    session.replace_active_view_filters(names.iter().cloned());
                }
                format!(
                    "applied {filter_name_count} filter(s), matched {filter_matched}, newly \
                     hidden {newly_hidden}; existing hidden entities are not cleared"
                )
            }
            None => "skipped (not recorded)".to_string(),
        };
        let mut message = format!(
            "VIEWTEMPLATE: applied `{}` (visual style {}, shadows {}, scale {}, view range {}, \
             detail level {}, filters {})",
            template.name,
            style_status,
            shadows_status,
            scale_status,
            view_range_status,
            detail_status,
            filters_status
        );
        if !wrote_document {
            message.push_str("; no document state was written");
        }
        diagnostics.insert(
            0,
            Diagnostic {
                object: None,
                code: "viewtemplate.applied".into(),
                message,
            },
        );
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `VIEWTEMPLATE DELETE <name>`: remove one stored template row.
    fn delete_view_template(&mut self, command: &Command, name: &str) -> CadResult<CommandOutcome> {
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .view_templates()
            .ok_or_else(|| not_found(name))?;
        let mut templates = current.templates.clone();
        let before = templates.len();
        templates.retain(|template| template.name != name);
        if templates.len() == before {
            return Err(not_found(name));
        }
        let next = if templates.is_empty() {
            None
        } else {
            Some(
                ViewTemplates::new(templates)
                    .map_err(|error| invalid("viewtemplate.template", error.to_string()))?,
            )
        };
        let remaining = next
            .as_ref()
            .map(|table| table.templates.len())
            .unwrap_or(0);
        let patch = ViewTemplatesPatch {
            before: Some(current),
            after: next,
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_view_templates_patches(
            std::slice::from_ref(&patch),
            transaction,
            "VIEWTEMPLATE DELETE",
        )?;
        Ok(view_template_outcome(
            "viewtemplate.deleted",
            format!("VIEWTEMPLATE: deleted `{name}`; {remaining} template(s) remain"),
            Vec::new(),
        ))
    }
}

fn validate_name(raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > cad_db::VIEW_TEMPLATES_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            "viewtemplate.name",
            format!(
                "a view template name must be 1..={} characters without control characters, \
                 got {:?}",
                cad_db::VIEW_TEMPLATES_NAME_MAX_CHARS,
                raw
            ),
        ));
    }
    Ok(name.to_string())
}

fn not_found(name: &str) -> CadError {
    invalid(
        "viewtemplate.not_found",
        format!("view template {name:?} is not stored in this document"),
    )
}

fn invalid(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn describe_saved(template: &ViewTemplate) -> String {
    let shadows = if template.shadows_enabled {
        "on"
    } else {
        "off"
    };
    let cast = if template.shadows_cast { "on" } else { "off" };
    let scale = template.scale.as_deref().unwrap_or("unset");
    let range = match &template.view_range {
        Some(range) => describe_range(range),
        None => "unset".to_string(),
    };
    let detail_level = template.detail_level.as_deref().unwrap_or("unset");
    let filters = match &template.filters {
        Some(list) if list.is_empty() => "none".to_string(),
        Some(list) => format!("{} filter(s)", list.len()),
        None => "none".to_string(),
    };
    format!(
        "VIEWTEMPLATE: saved `{}` (visual style {}, shadows {}, cast {}, scale {}, view range {}, \
         detail level {}, filters {})",
        template.name, template.visual_style, shadows, cast, scale, range, detail_level, filters
    )
}

fn describe_range(range: &ViewRange) -> String {
    let crop = match range.crop {
        Some(crop) => format!(
            ", crop [{},{}]-[{},{}]",
            crop.min_x, crop.min_y, crop.max_x, crop.max_y
        ),
        None => String::new(),
    };
    format!(
        "top {} cut {} bottom {} depth {}{}",
        range.top, range.cut, range.bottom, range.depth, crop
    )
}

fn view_template_outcome(
    code: &str,
    message: String,
    mut extra: Vec<Diagnostic>,
) -> CommandOutcome {
    let mut diagnostics = vec![Diagnostic {
        object: None,
        code: code.into(),
        message,
    }];
    diagnostics.append(&mut extra);
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}
