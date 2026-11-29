#![allow(unused_imports, unused_macros)]
use super::*;

impl HostController {
    /// Replace the selection through the command path. Read-only: never writes
    /// the DWG and produces no history entry (F05).
    pub fn set_selection(&mut self, refs: Vec<SelectionRef>) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::Select,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Selection(refs),
        })?;
        Ok(())
    }

    /// Read-only property projection for the current selection.
    pub fn selection_properties(&self) -> CadResult<crate::SelectionProperties> {
        let drawing = self.drawing_required()?;
        let mut properties = crate::SelectionProperties::extract(drawing, &self.session.selection);
        self.append_vendor_property_rows(drawing, &mut properties);
        Ok(properties)
    }

    /// The host-derived target of the popup text editor (ADR-0021 D4).
    ///
    /// Returns the **raw stored string** of the current single selection and
    /// whether its source class treats a line break as a paragraph break
    /// (`AcDbMText` and MULTILEADER text: `true`; `AcDbText`: `false`), or `None`
    /// when the selection is not exactly one directly addressable text-bearing
    /// entity. The popup payload is built from this — the UI never supplies
    /// content, so it cannot write a different object or a different string.
    ///
    /// No content is interpreted here: `\P` is still `\P` and the caller decides
    /// how to present it. A content-less MULTILEADER, a compound (block /
    /// tolerance content), a multi-selection, an instance path and a sub-element
    /// all report `None`.
    pub fn selected_text_edit(&self) -> CadResult<Option<(String, bool)>> {
        let [only] = self.session.selection.refs() else {
            return Ok(None);
        };
        if !only.instance.0.is_empty() || only.sub_element.is_some() {
            return Ok(None);
        }
        let drawing = self.drawing_required()?;
        let Some(entity) = drawing.entity(only.entity) else {
            return Ok(None);
        };
        Ok(crate::selection::editable_text_source(entity)
            .map(|(text, multiline)| (text.to_string(), multiline)))
    }
}
