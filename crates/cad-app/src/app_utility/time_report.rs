#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `TIME`: read-only document/clock report.
    ///
    /// Creation and last-update instants come from the document's own persisted
    /// `document_times` block (stamped by the one save-path clock). A document
    /// that has no stored instant says so instead of printing an epoch or a
    /// plausible date. The elapsed command time, elapsed timer and local-time
    /// rendering have no source in this build and stay explicitly named.
    pub(crate) fn time_report(&self, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "TIME")?;
        let drawing = document_drawing(self, command)?;
        let times = drawing.document_times();
        let mut diagnostics = vec![
            Diagnostic {
                object: None,
                code: "time.document".into(),
                message: format!(
                    "TIME: document {} database {} revision {} entities {}",
                    command.document.0,
                    drawing.id().0,
                    drawing.revision().0,
                    drawing.entity_count()
                ),
            },
            Diagnostic {
                object: None,
                code: "time.tracked".into(),
                message: "TIME: tracked by this build: the current UTC clock (no local-offset \
                           source), the document's persisted creation/last-update instants, its \
                           id, revision and entity/table counts"
                    .into(),
            },
        ];
        diagnostics.push(stored_time_line(
            "TIME",
            "time.creation",
            "time.not_stored",
            "drawing creation time",
            times.created_at,
        ));
        diagnostics.push(stored_time_line(
            "TIME",
            "time.last_updated",
            "time.not_stored",
            "drawing last-update time",
            times.updated_at,
        ));
        diagnostics.push(Diagnostic {
            object: None,
            code: "time.not_tracked".into(),
            message:
                "time.not_tracked: elapsed command time (no per-command timer exists; the session \
                  records no start/stop instants)"
                    .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "time.not_tracked".into(),
            message: "time.not_tracked: elapsed timer and timer on/off state (no elapsed-time \
                      accumulator exists in this build)"
                .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "time.uptime_not_tracked".into(),
            message: "TIME: session uptime is not tracked by this build".into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "time.local_not_tracked".into(),
            message: "TIME: local-time rendering is not tracked by this build; only UTC is \
                      reported"
                .into(),
        });
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => {
                let seconds = elapsed.as_secs();
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "time.utc".into(),
                    message: format!("TIME: current UTC {} (unix {seconds})", format_utc(seconds)),
                });
            }
            Err(_) => diagnostics.push(Diagnostic {
                object: None,
                code: "time.utc_unavailable".into(),
                message: "TIME: the system clock is before the Unix epoch; no UTC time was \
                          fabricated"
                    .into(),
            }),
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `DBLIST`: list every entity in the open document, with the space it
    /// belongs to.
    ///
    /// The listing covers the documented spaces — model space, every paper-space
    /// layout, and every block definition — so block members are rows of their
    /// own (marked `Block(<name>)`) instead of a skipped count. Data this
    /// database does not retain (XDATA, extension dictionaries, proxy objects)
    /// is named, never silently omitted.
    pub(crate) fn dblist_report(&self, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "DBLIST")?;
        let drawing = document_drawing(self, command)?;
        let mut rows: Vec<&cad_db::DbEntity> = drawing.entities().collect();
        rows.sort_by_key(|entity| {
            (
                space_rank(&entity.space),
                space_ordinal(&entity.space),
                entity.draw_order,
                entity.id.0,
            )
        });
        let mut model = 0usize;
        let mut paper = 0usize;
        let mut block_members = 0usize;
        let mut block_ids: std::collections::BTreeSet<BlockId> = std::collections::BTreeSet::new();
        let mut diagnostics = Vec::with_capacity(rows.len() + 3);
        for entity in &rows {
            let (code, space) = match &entity.space {
                SpaceId::Model => {
                    model += 1;
                    ("dblist.object", "Model".to_string())
                }
                SpaceId::Paper(_) => {
                    paper += 1;
                    (
                        "dblist.object",
                        space_label_with_names(&drawing, &entity.space),
                    )
                }
                SpaceId::Block(block) => {
                    block_members += 1;
                    block_ids.insert(*block);
                    (
                        "dblist.block_object",
                        space_label_with_names(&drawing, &entity.space),
                    )
                }
            };
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: code.into(),
                message: format!(
                    "DBLIST id={} handle={} type={} layer={} space={} draw_order={}",
                    entity.id.0,
                    entity
                        .object
                        .source_handle
                        .as_deref()
                        .map(str::trim)
                        .filter(|handle| !handle.is_empty())
                        .unwrap_or("-"),
                    entity.object.type_key,
                    layer_label(&drawing, entity.layer),
                    space,
                    entity.draw_order
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "dblist.summary".into(),
            message: format!(
                "DBLIST: {} entity(ies) in drawing revision {} ({} model, {} paper-space, {} block \
                 member(s) in {} definition(s))",
                rows.len(),
                drawing.revision().0,
                model,
                paper,
                block_members,
                block_ids.len()
            ),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "dblist.not_modelled".into(),
            message: "DBLIST: XDATA, extension dictionaries, dictionaries and proxy objects are \
                      not retained by this database and are not listed"
                .into(),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `TREESTAT`: report the spatial-index state honestly.
    pub(crate) fn treestat_report(&self, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "TREESTAT")?;
        // Touch the document so the command is still document-scoped; no index
        // state is read because none is retained.
        let _ = document_drawing(self, command)?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "treestat.not_tracked".into(),
                message: "TREESTAT: the spatial index is not tracked by this build. The \
                          application session retains no persistent index; cad-spatial's \
                          GridSpatialIndex is built per pick query, so no tree size or depth is \
                          reported (no fake count)."
                    .into(),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// The named-object kinds one `PURGE` target covers in the block/style table
/// half. `PURGE LAYER`, `PURGE MATERIAL` and `PURGE GROUP` touch no
/// block/style table; the bare `PURGE` covers every table the build can delete
/// from. Material rows and empty groups use their own table write lanes and are
/// handled beside this list.
pub(crate) fn purge_table_kinds(target: PurgeTarget) -> Vec<NamedObjectKind> {
    match target {
        PurgeTarget::All => vec![
            NamedObjectKind::Block,
            NamedObjectKind::Style,
            NamedObjectKind::Linetype,
            NamedObjectKind::DimStyle,
            NamedObjectKind::MLeaderStyle,
        ],
        PurgeTarget::Block => vec![NamedObjectKind::Block],
        PurgeTarget::Style => vec![NamedObjectKind::Style],
        PurgeTarget::Linetype => vec![NamedObjectKind::Linetype],
        PurgeTarget::DimStyle => vec![NamedObjectKind::DimStyle],
        PurgeTarget::MLeaderStyle => vec![NamedObjectKind::MLeaderStyle],
        PurgeTarget::Layer | PurgeTarget::Material | PurgeTarget::Group => Vec::new(),
    }
}
pub(crate) fn with_payload(command: &Command, id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: command.schema_version,
        id,
        document: command.document,
        viewport: command.viewport,
        payload,
    }
}
pub(crate) fn document_drawing(
    app: &Application,
    command: &Command,
) -> CadResult<Arc<cad_db::DrawingDatabase>> {
    let document = app
        .workspace
        .documents
        .get(&command.document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
    if document.id != command.document {
        return Err(CadError::StaleResult);
    }
    Ok(document.drawing.clone())
}
pub(crate) fn require_none_payload(command: &Command, name: &str) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!("{name} needs no payload")))
    }
}
pub(crate) fn space_rank(space: &SpaceId) -> u8 {
    match space {
        SpaceId::Model => 0,
        SpaceId::Paper(_) => 1,
        SpaceId::Block(_) => 2,
    }
}
/// A stable ordering key inside one space class (layout id or block id).
pub(crate) fn space_ordinal(space: &SpaceId) -> u128 {
    match space {
        SpaceId::Model => 0,
        SpaceId::Paper(layout) => layout.0,
        SpaceId::Block(block) => block.0,
    }
}
/// The space's display label, resolving the layout/block table name when the
/// row exists and naming the unresolved id when it does not.
pub(crate) fn space_label_with_names(
    database: &cad_db::DrawingDatabase,
    space: &SpaceId,
) -> String {
    match space {
        SpaceId::Model => "Model".to_string(),
        SpaceId::Paper(layout) => database
            .layout(*layout)
            .map(|row| format!("Paper({})", row.name))
            .unwrap_or_else(|| format!("Paper(layout#{})", layout.0)),
        SpaceId::Block(block) => database
            .block_name(*block)
            .map(|name| format!("Block({name})"))
            .unwrap_or_else(|| format!("Block(block#{})", block.0)),
    }
}
pub(crate) fn layer_label(database: &cad_db::DrawingDatabase, layer: LayerId) -> String {
    match database.layer(layer) {
        Some(row) => row.name.clone(),
        None => format!("unresolved({})", layer.0),
    }
}
/// One stored timestamp line, or an explicit "not stored" line when the
/// document has never been saved (or predates the timestamp schema).
pub(crate) fn stored_time_line(
    report: &str,
    code: &str,
    missing_code: &str,
    label: &str,
    seconds: Option<u64>,
) -> Diagnostic {
    Diagnostic {
        object: None,
        code: if seconds.is_some() {
            code.to_string()
        } else {
            missing_code.to_string()
        },
        message: match seconds {
            Some(seconds) => format!("{report}: {label} {} (unix {seconds})", format_utc(seconds)),
            None => format!(
                "{missing_code}: {label} — this document stores no instant yet; the first \
                 durable save stamps it (no value was fabricated)"
            ),
        },
    }
}
/// Format Unix seconds as `YYYY-MM-DDTHH:MM:SSZ` (UTC), without a calendar
/// dependency. Uses Howard Hinnant's civil-from-days algorithm.
pub(crate) fn format_utc(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rem = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}
