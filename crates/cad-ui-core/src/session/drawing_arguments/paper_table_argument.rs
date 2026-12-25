//! The typed paper-table lines (`WELDCUTLIST`/`SHEETLIST`/`MATLIST`/`BIMTABLE`):
//! admission and the paper-coordinate grammar.
//!
//! The session parses exactly two finite decimals and hands the host a
//! [`PaperTableInput`]; whether a paper sheet is active, whether the document has
//! source rows and whether the table fits stay host decisions
//! (`drawing.tables.*` / `drawing.no_sheet`). A parse refusal is the stable
//! `drawing.tables_invalid` code.

use cad_app::{CommandId, CommandPayload, PaperTableInput, PaperTablePayload};

impl super::super::CadSession {
    /// `WELDCUTLIST <x> <y>`: one paper cut-list table placement.
    pub(crate) fn weldcutlist_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = self.paper_table_coordinates("WELDCUTLIST", argument, text)?;
        self.dispatch_typed_argument(
            "WELDCUTLIST",
            CommandId::WeldCutList,
            CommandPayload::PaperTable(PaperTablePayload::WeldCutList(input)),
        )
    }

    /// `SHEETLIST <x> <y>`: one paper sheet index placement.
    pub(crate) fn sheetlist_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = self.paper_table_coordinates("SHEETLIST", argument, text)?;
        self.dispatch_typed_argument(
            "SHEETLIST",
            CommandId::SheetList,
            CommandPayload::PaperTable(PaperTablePayload::SheetList(input)),
        )
    }

    /// `MATLIST <x> <y>`: one paper material list placement.
    pub(crate) fn matlist_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = self.paper_table_coordinates("MATLIST", argument, text)?;
        self.dispatch_typed_argument(
            "MATLIST",
            CommandId::MatList,
            CommandPayload::PaperTable(PaperTablePayload::MatList(input)),
        )
    }

    /// `BIMTABLE <x> <y>`: one paper BIM component schedule placement.
    pub(crate) fn bimtable_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = self.paper_table_coordinates("BIMTABLE", argument, text)?;
        self.dispatch_typed_argument(
            "BIMTABLE",
            CommandId::BimTable,
            CommandPayload::PaperTable(PaperTablePayload::BimTable(input)),
        )
    }

    /// `REVISIONTABLE <x> <y>`: one static paper revision-table placement.
    pub(crate) fn revisiontable_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = self.paper_table_coordinates("REVISIONTABLE", argument, text)?;
        self.dispatch_typed_argument(
            "REVISIONTABLE",
            CommandId::RevisionTable,
            CommandPayload::PaperTable(PaperTablePayload::RevisionTable(input)),
        )
    }

    /// The shared two-finite-decimal coordinate grammar.
    fn paper_table_coordinates(
        &self,
        selector: &str,
        argument: &str,
        text: &str,
    ) -> Result<PaperTableInput, String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let parsed = match parts.as_slice() {
            [x, y] => x.parse::<f64>().ok().zip(y.parse::<f64>().ok()),
            _ => None,
        };
        if let Some((x, y)) = parsed.filter(|(x, y)| x.is_finite() && y.is_finite()) {
            Ok(PaperTableInput { x, y })
        } else {
            self.refuse_argument(format!(
                "drawing.tables_invalid: {selector} takes two finite paper coordinates; got {text}"
            ))?;
            unreachable!("refuse_argument always returns an error")
        }
    }
}
