//! `BOMDERIVED`: document-defined derived BOM columns (`QTY x <extra column>`).
//!
//! A derived column multiplies the row quantity by the numeric value of a
//! document extra column (for example `TOTAL` = `QTY x WEIGHT`). The formula is
//! document state (`tables/drawing-bom-derived.json`, minor 50); the printed
//! value is computed by the shared renderer and the status projection from the
//! same function, so both always agree. Derived cells are read-only.

use crate::*;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` / `DELETE <KEY>`.
    pub(crate) fn bom_derived(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomDerived(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMDERIVED takes a BomDerived { action, key, header, source } payload",
                ))
            }
        };
        let action = input.action.to_ascii_uppercase();
        let key = input.key.trim().to_ascii_uppercase();
        match action.as_str() {
            "ADD" => {
                let header = if input.header.trim().is_empty() {
                    key.clone()
                } else {
                    input.header.trim().to_string()
                };
                let column = crate::BomDerivedColumn {
                    key: key.clone(),
                    header,
                    source: input.source.trim().to_ascii_uppercase(),
                };
                column.validate().map_err(CadError::Unsupported)?;
                if !session
                    .bom_columns
                    .iter()
                    .any(|extra| extra.key == column.source)
                {
                    return Err(invalid(
                        "drawing.bom_source",
                        format!(
                            "derived source {} is not a defined extra column",
                            column.source
                        ),
                    ));
                }
                if session.bom_columns.iter().any(|extra| extra.key == key)
                    || session
                        .bom_derived
                        .iter()
                        .any(|existing| existing.key == key)
                {
                    return Err(invalid(
                        "drawing.bom_column_exists",
                        format!("column {key} already exists"),
                    ));
                }
                if session.bom_derived.len() >= 4 {
                    return Err(invalid(
                        "drawing.bom_cap",
                        "at most 4 derived columns are supported",
                    ));
                }
                session.bom_derived.push(column);
            }
            "DELETE" => {
                let before = session.bom_derived.len();
                session.bom_derived.retain(|column| column.key != key);
                if session.bom_derived.len() == before {
                    return Err(invalid(
                        "drawing.bom_derived_missing",
                        format!("derived column {key} is not defined"),
                    ));
                }
            }
            other => {
                return Err(invalid(
                    "drawing.bom_derived_action",
                    format!("unknown BOMDERIVED action {other:?} (expected ADD or DELETE)"),
                ))
            }
        }
        let label = format!("BOMDERIVED {action}");
        crate::app_drawing_bom_columns::rebuild_every_table(self, session, command, &label)
    }
}
