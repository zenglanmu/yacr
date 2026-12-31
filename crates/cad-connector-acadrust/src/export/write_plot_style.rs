#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable export diagnostic: a stored current named plot style whose target
/// `ACAD_PLOTSTYLENAME` dictionary placeholder could not be created in the
/// output document; the header falls back to ByLayer (the upstream rule for a
/// CPSNID that is not written) and the loss is reported instead of silent.
pub(crate) const CURRENT_PLOT_STYLE_NOT_WRITTEN_CODE: &str =
    "export.current_plot_style_not_written";

/// Carry the stored document-level current plot style into the DXF/DWG header.
///
/// `$PSTYLEMODE` maps one-to-one to acadrust's `plotstyle_mode`
/// (`true` = color-dependent, the writer default). `$CEPSNTYPE`/`$CEPSNID`
/// map to `current_plotstyle_type` and the `ACAD_PLOTSTYLENAME` placeholder
/// handle (`current_plotstyle_handle`): for a stored name the output
/// document's `DictionaryWithDefault` gets a `PlaceHolder` entry under that
/// name (reusing an existing entry when present) and the header points at it.
/// A dictionary default reuses/creates the named placeholder and makes it the
/// dictionary default. An ordinary document (color-dependent, ByLayer) is
/// left untouched, so the writer's default output stays byte-identical.
pub(crate) fn write_plot_style(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) {
    let stored = database.plot_style();
    if stored.is_default() {
        return;
    }
    doc.header.plotstyle_mode = match stored.mode {
        cad_db::PlotStyleMode::ColorDependent => true,
        cad_db::PlotStyleMode::Named => false,
    };
    let mut not_written: Option<String> = None;
    match &stored.current {
        cad_db::CurrentPlotStyle::ByLayer => {
            doc.header.current_plotstyle_type = 0;
            doc.header.current_plotstyle_handle = acadrust::Handle::NULL;
        }
        cad_db::CurrentPlotStyle::ByBlock => {
            doc.header.current_plotstyle_type = 1;
            doc.header.current_plotstyle_handle = acadrust::Handle::NULL;
        }
        cad_db::CurrentPlotStyle::DictionaryDefault { name } => {
            match make_default_plotstyle_entry(doc, name) {
                Some(()) => {
                    doc.header.current_plotstyle_type = 2;
                    doc.header.current_plotstyle_handle = acadrust::Handle::NULL;
                }
                None => {
                    doc.header.current_plotstyle_type = 0;
                    doc.header.current_plotstyle_handle = acadrust::Handle::NULL;
                    not_written = Some(name.clone());
                }
            }
        }
        cad_db::CurrentPlotStyle::Named { name } => match ensure_plotstyle_entry(doc, name) {
            Some(handle) => {
                doc.header.current_plotstyle_type = 3;
                doc.header.current_plotstyle_handle = handle;
            }
            None => {
                doc.header.current_plotstyle_type = 0;
                doc.header.current_plotstyle_handle = acadrust::Handle::NULL;
                not_written = Some(name.clone());
            }
        },
    }
    if let Some(name) = not_written {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: CURRENT_PLOT_STYLE_NOT_WRITTEN_CODE.into(),
            outcome: report::ExportOutcome::Note,
            message: format!(
                "the current plot style `{name}` was not written: the output document has no \
                 ACAD_PLOTSTYLENAME dictionary entry to point at, so the header falls back to \
                 ByLayer ($CEPSNTYPE 0) as the upstream writer does for an unemitted CPSNID"
            ),
        });
    }
}

/// The output document's `ACAD_PLOTSTYLENAME` dictionary handle.
fn plotstyle_dictionary_handle(doc: &CadDocument) -> Option<acadrust::Handle> {
    let declared = doc.header.acad_plotstylename_dict_handle;
    if !declared.is_null() && doc.objects.contains_key(&declared) {
        return Some(declared);
    }
    doc.named_objects_dictionary()?
        .get("ACAD_PLOTSTYLENAME")
        .filter(|handle| doc.objects.contains_key(handle))
}

/// Ensure the output `ACAD_PLOTSTYLENAME` dictionary has a `PlaceHolder`
/// entry under `name`, reusing an existing entry (exact key first, then
/// case-insensitively, like the upstream dictionary lookup) and returning its
/// handle. `None` when the output document has no `DictionaryWithDefault` for
/// the plot style names.
fn ensure_plotstyle_entry(doc: &mut CadDocument, name: &str) -> Option<acadrust::Handle> {
    let dictionary = plotstyle_dictionary_handle(doc)?;
    let existing = match doc.objects.get(&dictionary)? {
        acadrust::objects::ObjectType::DictionaryWithDefault(dict) => dict
            .entries
            .iter()
            .find(|(key, _)| key.as_str() == name)
            .or_else(|| {
                dict.entries
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(name))
            })
            .map(|(_, handle)| *handle),
        _ => None,
    };
    if let Some(handle) = existing {
        return Some(handle);
    }
    let handle = doc.allocate_handle();
    let placeholder = acadrust::objects::PlaceHolder {
        handle,
        owner: dictionary,
    };
    doc.objects.insert(
        handle,
        acadrust::objects::ObjectType::PlaceHolder(placeholder),
    );
    match doc.objects.get_mut(&dictionary) {
        Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) => {
            dict.entries.push((name.to_string(), handle));
            Some(handle)
        }
        _ => None,
    }
}

/// Ensure `name` exists and is the dictionary default (`$CEPSNTYPE` 2).
fn make_default_plotstyle_entry(doc: &mut CadDocument, name: &str) -> Option<()> {
    let handle = ensure_plotstyle_entry(doc, name)?;
    let dictionary = plotstyle_dictionary_handle(doc)?;
    match doc.objects.get_mut(&dictionary) {
        Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) => {
            dict.default_handle = handle;
            Some(())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{write_plot_style, CURRENT_PLOT_STYLE_NOT_WRITTEN_CODE};
    use crate::export::{ExportCounts, ExportFormat, ExportReport};
    use acadrust::CadDocument;
    use cad_db::{
        CurrentPlotStyle, DocumentPlotStyle, DrawingDatabase, DrawingDatabaseBuilder, PlotStyleMode,
    };
    use cad_domain::{Completeness, DatabaseId};

    fn report() -> ExportReport {
        ExportReport {
            format: ExportFormat::DxfText,
            counts: ExportCounts::default(),
            entries: Vec::new(),
            notes: Vec::new(),
            completeness: Completeness::Complete,
        }
    }

    fn db_with(style: DocumentPlotStyle) -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder.set_plot_style(style).expect("valid plot style");
        builder.finish().expect("database")
    }

    fn doc_without_plotstyle_dictionary() -> CadDocument {
        let mut doc = CadDocument::new();
        let dictionary = doc.header.acad_plotstylename_dict_handle;
        doc.objects.remove(&dictionary);
        doc.header.acad_plotstylename_dict_handle = acadrust::Handle::NULL;
        doc
    }

    #[test]
    fn a_named_style_without_a_plotstyle_dictionary_falls_back_with_a_report() {
        let mut doc = doc_without_plotstyle_dictionary();
        let db = db_with(DocumentPlotStyle {
            mode: PlotStyleMode::Named,
            current: CurrentPlotStyle::Named {
                name: "StyleA".into(),
            },
        });
        let mut report = report();
        write_plot_style(&mut doc, &db, &mut report);
        assert_eq!(doc.header.current_plotstyle_type, 0);
        assert!(doc.header.current_plotstyle_handle.is_null());
        assert!(
            !doc.header.plotstyle_mode,
            "the named mode itself is still written"
        );
        assert!(report
            .notes
            .iter()
            .any(|note| note.code == CURRENT_PLOT_STYLE_NOT_WRITTEN_CODE));
    }

    #[test]
    fn a_dictionary_default_without_a_plotstyle_dictionary_falls_back_with_a_report() {
        let mut doc = doc_without_plotstyle_dictionary();
        let db = db_with(DocumentPlotStyle {
            mode: PlotStyleMode::Named,
            current: CurrentPlotStyle::DictionaryDefault {
                name: "Custom".into(),
            },
        });
        let mut report = report();
        write_plot_style(&mut doc, &db, &mut report);
        assert_eq!(doc.header.current_plotstyle_type, 0);
        assert!(doc.header.current_plotstyle_handle.is_null());
        assert!(report
            .notes
            .iter()
            .any(|note| note.code == CURRENT_PLOT_STYLE_NOT_WRITTEN_CODE));
    }

    #[test]
    fn a_named_style_reuses_an_existing_dictionary_entry() {
        let mut doc = CadDocument::new();
        let dictionary = doc.header.acad_plotstylename_dict_handle;
        let (normal, before) = match doc.objects.get(&dictionary) {
            Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) => (
                dict.entries
                    .iter()
                    .find(|(name, _)| name.as_str() == "Normal")
                    .map(|(_, handle)| *handle)
                    .expect("Normal entry"),
                dict.entries.len(),
            ),
            _ => panic!("a new document has a plot style dictionary"),
        };
        let db = db_with(DocumentPlotStyle {
            mode: PlotStyleMode::Named,
            current: CurrentPlotStyle::Named {
                name: "Normal".into(),
            },
        });
        let mut report = report();
        write_plot_style(&mut doc, &db, &mut report);
        assert_eq!(doc.header.current_plotstyle_type, 3);
        assert_eq!(doc.header.current_plotstyle_handle, normal);
        let after = match doc.objects.get(&dictionary) {
            Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) => dict.entries.len(),
            _ => panic!("plot style dictionary"),
        };
        assert_eq!(before, after, "an existing entry is reused, not duplicated");
        assert!(report.notes.is_empty());
    }
}
