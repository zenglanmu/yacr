//! `BOMTEMPLATESAVE|APPLY|DELETE`: named document-level BOM templates.
//!
//! A template captures one sheet's column format (headers/widths/text height,
//! including per-column extra widths). Presets are document state written to
//! `tables/bom-templates.json` (minor 54); applying one rebuilds the active
//! sheet's table from the preset in one transaction. File import/export is NOT
//! IMPLEMENTED: the library is document-owned, not a filesystem format.

use crate::*;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `BOMTEMPLATESAVE <name>` / `BOMTEMPLATEAPPLY <name>` / `BOMTEMPLATEDELETE <name>`.
    pub(crate) fn bom_template_preset(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomTemplatePreset(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMTEMPLATE* takes a { action, name } payload",
                ))
            }
        };
        let action = input.action.to_ascii_uppercase();
        let name = input.name.trim().to_string();
        match action.as_str() {
            "SAVE" => {
                let SpaceId::Paper(layout) = session.active_space else {
                    return Err(invalid(
                        "drawing.no_sheet",
                        "BOMTEMPLATESAVE reads the active paper sheet's BOM",
                    ));
                };
                let table = session
                    .drawing_bom
                    .iter()
                    .find(|table| table.sheet == layout)
                    .ok_or_else(|| {
                        invalid(
                            "drawing.bom_missing",
                            "this sheet has no BOM table to capture",
                        )
                    })?;
                if table.rollup {
                    return Err(invalid(
                        "drawing.bom_rollup",
                        "a roll-up table has no editable template to save",
                    ));
                }
                let preset = crate::BomTemplatePreset {
                    name: name.clone(),
                    template: table.template.clone(),
                };
                preset.validate().map_err(CadError::Unsupported)?;
                if let Some(existing) = session
                    .bom_templates
                    .iter_mut()
                    .find(|preset| preset.name == name)
                {
                    existing.template = preset.template;
                } else {
                    if session.bom_templates.len() >= 16 {
                        return Err(invalid(
                            "drawing.bom_cap",
                            "at most 16 named BOM templates are supported",
                        ));
                    }
                    session.bom_templates.push(preset);
                }
                Ok(CommandOutcome::none())
            }
            "APPLY" => {
                let SpaceId::Paper(layout) = session.active_space else {
                    return Err(invalid(
                        "drawing.no_sheet",
                        "BOMTEMPLATEAPPLY reformats the active paper sheet's BOM",
                    ));
                };
                let template = session
                    .bom_templates
                    .iter()
                    .find(|preset| preset.name == name)
                    .map(|preset| preset.template.clone())
                    .ok_or_else(|| {
                        invalid(
                            "drawing.bom_template_missing",
                            format!("template {name:?} is not in this document"),
                        )
                    })?;
                let mut table = session
                    .drawing_bom
                    .iter()
                    .find(|table| table.sheet == layout)
                    .cloned()
                    .ok_or_else(|| {
                        invalid(
                            "drawing.bom_missing",
                            "this sheet has no BOM table to reformat",
                        )
                    })?;
                if table.rollup {
                    return Err(invalid(
                        "drawing.bom_rollup",
                        "a roll-up table is read-only",
                    ));
                }
                table = table
                    .with_template(template)
                    .map_err(CadError::Unsupported)?;
                crate::app_drawing_bom_edit::rebuild_table(
                    self,
                    session,
                    command,
                    table,
                    "BOMTEMPLATEAPPLY",
                )
            }
            "DELETE" => {
                let before = session.bom_templates.len();
                session.bom_templates.retain(|preset| preset.name != name);
                if session.bom_templates.len() == before {
                    return Err(invalid(
                        "drawing.bom_template_missing",
                        format!("template {name:?} is not in this document"),
                    ));
                }
                Ok(CommandOutcome::none())
            }
            other => Err(invalid(
                "drawing.bom_template_action",
                format!("unknown BOMTEMPLATE action {other:?}"),
            )),
        }
    }
}
