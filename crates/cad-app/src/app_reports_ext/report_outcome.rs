#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn report_outcome(diagnostics: Vec<Diagnostic>) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}
pub(crate) fn diagnostic(code: &str, message: String) -> Diagnostic {
    Diagnostic {
        object: None,
        code: code.into(),
        message,
    }
}
impl Application {
    /// Dispatch one read-only extended report.
    pub(crate) fn extended_report(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            ExtendedCommandId::BlockCount => self.block_count(session, command),
            ExtendedCommandId::CountObjects => self.count_objects(session, command),
            ExtendedCommandId::EditTime => self.edit_time(command),
            ExtendedCommandId::JulianDate => self.julian_date(command),
            ExtendedCommandId::XList => self.xlist(command),
            other => Err(CadError::Invariant(format!(
                "not an extended report: {other:?}"
            ))),
        }
    }

    /// `BCOUNT`: count placed INSERT instances grouped by block name.
    ///
    /// Two documented scopes are honoured without an interactive prompt:
    ///
    /// * a non-empty selection counts only the INSERTs among the selected
    ///   top-level references (the `Select objects` prompt's result);
    /// * an empty selection counts the **entire drawing** — model space and
    ///   every paper-space layout.
    ///
    /// Nested references inside block definitions are deliberately **not**
    /// expanded, matching AutoCAD's own documented limit ("BCOUNT does not
    /// select or count nested blocks"); they are reported by name instead of
    /// silently disappearing into the total.
    fn block_count(&self, session: &SessionState, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "BCOUNT")?;
        let drawing = document_drawing(self, command)?;
        let using_selection = !session.selection.is_empty();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut nested: BTreeMap<String, usize> = BTreeMap::new();
        let mut unresolved = 0usize;
        let mut non_block = 0usize;
        if using_selection {
            for reference in session.selection.refs() {
                if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                    unresolved += 1;
                    continue;
                }
                match drawing.entity(reference.entity) {
                    Some(entity) => match &entity.geometry {
                        SemanticGeometry::Insert { block, .. } => {
                            *counts.entry(block_label(&drawing, *block)).or_default() += 1;
                        }
                        _ => non_block += 1,
                    },
                    None => unresolved += 1,
                }
            }
        } else {
            for entity in drawing.entities() {
                let SemanticGeometry::Insert { block, .. } = &entity.geometry else {
                    continue;
                };
                match entity.space {
                    SpaceId::Model | SpaceId::Paper(_) => {
                        *counts.entry(block_label(&drawing, *block)).or_default() += 1;
                    }
                    // Block-definition members are definitions, not placed
                    // instances: named, never counted.
                    SpaceId::Block(_) => {
                        *nested.entry(block_label(&drawing, *block)).or_default() += 1;
                    }
                }
            }
        }
        let total: usize = counts.values().sum();
        let distinct = counts.len();
        let mut diagnostics = Vec::with_capacity(distinct + 4);
        for (name, instances) in &counts {
            diagnostics.push(diagnostic(
                "bcount.block",
                format!("BCOUNT: block '{name}' instances={instances}"),
            ));
        }
        let scope = if using_selection {
            "the current selection"
        } else {
            "the whole drawing (model space and paper space)"
        };
        diagnostics.push(diagnostic(
            "bcount.summary",
            format!(
                "BCOUNT: {total} block instance(s) across {distinct} distinct block(s) in {scope}"
            ),
        ));
        if !nested.is_empty() {
            let nested_total: usize = nested.values().sum();
            let rows = nested
                .iter()
                .map(|(name, instances)| format!("{name}={instances}"))
                .collect::<Vec<_>>()
                .join(" ");
            diagnostics.push(diagnostic(
                "bcount.nested_not_counted",
                format!(
                    "BCOUNT: {nested_total} block reference(s) inside block definitions ({rows}) \
                     are not counted; BCOUNT does not expand nested blocks"
                ),
            ));
        }
        if non_block > 0 {
            diagnostics.push(diagnostic(
                "bcount.non_block_ignored",
                format!("BCOUNT: {non_block} selected non-block object(s) were ignored"),
            ));
        }
        if unresolved > 0 {
            diagnostics.push(diagnostic(
                "bcount.unresolved",
                format!(
                    "BCOUNT: {unresolved} selected reference(s) are block-instance members, \
                     sub-elements or absent entities and were not counted"
                ),
            ));
        }
        Ok(report_outcome(diagnostics))
    }

    /// `COUNT`: count the current selection, or all model-space entities when the
    /// selection is empty. The selection is never mutated.
    fn count_objects(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "COUNT")?;
        let drawing = document_drawing(self, command)?;
        let using_selection = !session.selection.is_empty();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut unresolved = 0usize;
        if using_selection {
            for reference in session.selection.refs() {
                if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                    unresolved += 1;
                    continue;
                }
                match drawing.entity(reference.entity) {
                    Some(entity) => {
                        *counts.entry(entity.object.type_key.clone()).or_default() += 1;
                    }
                    None => unresolved += 1,
                }
            }
        } else {
            for entity in drawing.model_space() {
                *counts.entry(entity.object.type_key.clone()).or_default() += 1;
            }
        }
        let total: usize = counts.values().sum();
        let distinct = counts.len();
        let scope = if using_selection {
            "the current selection"
        } else {
            "model space"
        };
        let mut diagnostics = Vec::with_capacity(distinct + 2);
        for (type_key, count) in &counts {
            diagnostics.push(diagnostic(
                "count.type",
                format!("COUNT: type {type_key} = {count}"),
            ));
        }
        diagnostics.push(diagnostic(
            "count.summary",
            format!("COUNT: {total} object(s) in {scope} across {distinct} type(s)"),
        ));
        if unresolved > 0 {
            diagnostics.push(diagnostic(
                "count.unresolved",
                format!(
                    "COUNT: {unresolved} selected reference(s) are block-instance members, \
                     sub-elements or absent entities and were not counted"
                ),
            ));
        }
        Ok(report_outcome(diagnostics))
    }

    /// `EDITTIME`: read-only clock/document report.
    ///
    /// The document's persisted creation/last-update instants are reported when
    /// stored; a document that stores none says so. Active session uptime and
    /// the timer are not tracked by this build and remain named diagnostics.
    fn edit_time(&self, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "EDITTIME")?;
        let drawing = document_drawing(self, command)?;
        let times = drawing.document_times();
        let mut diagnostics = Vec::with_capacity(5);
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => {
                let seconds = elapsed.as_secs();
                diagnostics.push(diagnostic(
                    "edittime.report",
                    format!(
                        "EDITTIME: current UTC {} (unix {seconds}); document {} revision {} \
                         entities {}",
                        format_utc(seconds),
                        command.document.0,
                        drawing.revision().0,
                        drawing.entity_count()
                    ),
                ));
            }
            Err(_) => diagnostics.push(diagnostic(
                "edittime.clock_unavailable",
                "EDITTIME: the system clock is before the Unix epoch; no UTC time was fabricated"
                    .into(),
            )),
        }
        diagnostics.push(stored_time_line(
            "EDITTIME",
            "edittime.creation",
            "edittime.not_stored",
            "drawing creation time",
            times.created_at,
        ));
        diagnostics.push(stored_time_line(
            "EDITTIME",
            "edittime.last_updated",
            "edittime.not_stored",
            "drawing last-update time",
            times.updated_at,
        ));
        diagnostics.push(diagnostic(
            "edittime.not_tracked",
            "EDITTIME: active editing time and session uptime are not tracked as durations by \
             this build; the stored creation/last-update instants above are the real timestamps"
                .into(),
        ));
        Ok(report_outcome(diagnostics))
    }

    /// `JULIAN`: a Julian day number, for the current UTC instant or one typed
    /// calendar date.
    ///
    /// The date form accepts `YYYY-MM-DD` or `YYYY/MM/DD` with an optional
    /// `[T ]HH:MM[:SS]` (UTC). An impossible calendar date, an out-of-range time
    /// or unparsable text is a named `julian.invalid_date` refusal — nothing is
    /// clamped or invented.
    fn julian_date(&self, command: &Command) -> CadResult<CommandOutcome> {
        // A read-only report still validates the document exists.
        let _drawing = document_drawing(self, command)?;
        match &command.payload {
            CommandPayload::None => match SystemTime::now().duration_since(UNIX_EPOCH) {
                Ok(elapsed) => {
                    let seconds = elapsed.as_secs() as f64
                        + f64::from(elapsed.subsec_nanos()) / 1_000_000_000.0;
                    // Julian Day Number at the Unix epoch is 2440587.5.
                    let julian = 2_440_587.5 + seconds / 86_400.0;
                    let day = julian.floor();
                    let fraction = julian - day;
                    Ok(report_outcome(vec![diagnostic(
                        "julian.value",
                        format!(
                            "JULIAN: {julian:.6} (integer day {}, fraction {fraction:.6}) for the \
                             current UTC instant",
                            day as i64
                        ),
                    )]))
                }
                Err(_) => Ok(report_outcome(vec![diagnostic(
                    "julian.unavailable",
                    "JULIAN: the system clock is before the Unix epoch; no Julian day was \
                     fabricated"
                        .into(),
                )])),
            },
            CommandPayload::JulianDate(text) => {
                let (julian, normalized) = parse_julian_date(text)?;
                let day = julian.floor();
                let fraction = julian - day;
                Ok(report_outcome(vec![diagnostic(
                    "julian.value",
                    format!(
                        "JULIAN: {normalized} = {julian:.6} (integer day {}, fraction \
                         {fraction:.6})",
                        day as i64
                    ),
                )]))
            }
            _ => Err(CadError::InvalidInput(
                "julian.invalid_payload: JULIAN takes one calendar date (`JULIAN YYYY-MM-DD`) or \
                 no argument"
                    .into(),
            )),
        }
    }

    /// `XLIST`: list every block definition with its member count.
    ///
    /// XDATA is **NOT RETAINED** by this database, so the report says so instead
    /// of inventing an empty list.
    fn xlist(&self, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "XLIST")?;
        let drawing = document_drawing(self, command)?;
        let mut definitions = 0usize;
        let mut diagnostics = Vec::new();
        for block in drawing.blocks() {
            definitions += 1;
            let name = drawing
                .block_name(block.id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("block#{}", block.id.0));
            diagnostics.push(diagnostic(
                "xlist.block",
                format!("XLIST: block '{name}' members={}", block.entities.len()),
            ));
        }
        diagnostics.push(diagnostic(
            "xlist.summary",
            format!("XLIST: {definitions} block definition(s)"),
        ));
        diagnostics.push(diagnostic(
            "xlist.xdata_not_retained",
            "XLIST: entity XDATA is not retained by this database and is not listed".into(),
        ));
        Ok(report_outcome(diagnostics))
    }
}
