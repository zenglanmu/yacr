#![allow(unused_imports, unused_macros)]
use super::*;

/// Preview length of one match in the report diagnostic.
pub(crate) const PREVIEW_CHARS: usize = 60;
impl Application {
    /// Apply one `-FIND` (report only) or `FIND` (report or replace) command.
    ///
    /// The comparison mode is the session's own `FINDMATCH` token: OFF (the
    /// default) compares ASCII case-insensitively, ON compares exact bytes, and
    /// both the report and the replacement use the one flag.
    pub(crate) fn find_text(
        &mut self,
        session: &SessionState,
        command: &Command,
        replace_allowed: bool,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::TextFind {
            needle,
            replacement,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "find.needs_needle: FIND expects TextFind { needle, replacement }".into(),
            ));
        };
        if needle.is_empty() {
            return Err(CadError::InvalidInput(
                "find.empty_needle: the search string must not be empty".into(),
            ));
        }
        if replacement.is_some() && !replace_allowed {
            return Err(CadError::InvalidInput(
                "find.report_only: -FIND reports matches and never replaces text".into(),
            ));
        }

        let document_id = command.document;
        let case_sensitive = session.drafting_extras.find_match_case();
        // `FINDINCLUDE` ON (the default) searches text stored in block
        // definitions and exposes loaded external-reference text through the
        // blocks the importer materialized; OFF excludes both channels by name.
        let include_blocks = session.drafting_extras.find_include();
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        // Search the whole drawing: model space, then every paper-space layout.
        // Block definitions are a separate, read-only channel gated by
        // `FINDINCLUDE`; external references whose content is not attached are
        // named as unsearchable sources rather than silently skipped.
        let hits = collect_hits(&drawing, needle, case_sensitive);
        let block_hits = if include_blocks {
            collect_block_hits(&drawing, needle, case_sensitive)
        } else {
            Vec::new()
        };
        let xref_sources = collect_xref_sources(&drawing);

        // Replacement works per entity; several cell hits on one table collapse
        // into one update so the table is rebuilt once. The space travels with
        // the entity so the outcome can name it.
        let mut seen = std::collections::HashSet::new();
        let matches: Vec<(FindSpace, DbEntity)> = hits
            .iter()
            .filter(|hit| seen.insert(hit.entity.id.0))
            .map(|hit| (hit.space.clone(), hit.entity.clone()))
            .collect();

        let Some(replacement) = replacement else {
            return Ok(report_outcome(
                &hits,
                &block_hits,
                &xref_sources,
                needle,
                case_sensitive,
                include_blocks,
            ));
        };
        if matches.is_empty() {
            return Ok(report_outcome(
                &hits,
                &block_hits,
                &xref_sources,
                needle,
                case_sensitive,
                include_blocks,
            ));
        }

        // Plan every replacement in every space first: all-or-nothing, no
        // transaction on a refusal, so a refusal writes nothing anywhere.
        let mut planned: Vec<(FindSpace, DbEntity, DbEntity)> = Vec::new();
        for (space, before) in &matches {
            let after = replace_in_entity(before, needle, replacement, case_sensitive)?;
            if after != *before {
                planned.push((space.clone(), before.clone(), after));
            }
        }
        if planned.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "find.unchanged".into(),
                    message: format!(
                        "FIND: every match already contains the replacement text ({needle})"
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("find text", transaction)?;
            for (_, _, after) in &planned {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };

        let mut patches = Vec::with_capacity(planned.len());
        let mut objects = Vec::with_capacity(planned.len());
        for (_, before, _) in &planned {
            let after = candidate
                .entity(before.id)
                .cloned()
                .ok_or_else(|| CadError::Invariant("edited text vanished after commit".into()))?;
            objects.push(ObjectId(before.id.0));
            patches.push(drawing_patch(before.id, Some(before.clone()), Some(after)));
        }
        let count = objects.len();
        // Name the spaces this one undo step touches.
        let mut spaces: Vec<(String, usize)> = Vec::new();
        for (space, _, _) in &planned {
            let label = space.label();
            match spaces.iter_mut().find(|(name, _)| *name == label) {
                Some((_, count)) => *count += 1,
                None => spaces.push((label, 1)),
            }
        }
        let spaces = spaces
            .iter()
            .map(|(name, count)| format!("{name}: {count}"))
            .collect::<Vec<_>>()
            .join(", ");
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "find text".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "find.replaced".into(),
                message: format!("FIND: replaced text on {count} object(s) [{spaces}]"),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `-FIND` wrapper: report only.
    pub(crate) fn find_report(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.find_text(session, command, false)
    }

    /// `FIND` wrapper: report, or replace when the payload carries one.
    pub(crate) fn find_replace(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.find_text(session, command, true)
    }
}
/// Where a hit lives. Everything except block definitions is editable; the
/// label is resolved once at collection time so the report can group hits
/// without another trip to the database.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum FindSpace {
    Model,
    Layout(LayoutId, String),
    /// Text stored in a block definition: reported, never edited (see
    /// [`collect_block_hits`]). `xref_owned` marks a block materialized by an
    /// external reference, so the report names it as an external reference
    /// rather than as a local block definition.
    Block {
        id: BlockId,
        name: Option<String>,
        xref_owned: bool,
    },
}
impl FindSpace {
    /// The report label for an editable space (`model space`, `layout 'Sheet1'`).
    pub(crate) fn label(&self) -> String {
        match self {
            FindSpace::Model => "model space".to_string(),
            FindSpace::Layout(_, name) => format!("layout '{name}'"),
            FindSpace::Block {
                id: _,
                name: Some(name),
                xref_owned: true,
            } => format!("external reference '{name}'"),
            FindSpace::Block {
                id: _,
                name: Some(name),
                xref_owned: false,
            } => format!("block definition '{name}'"),
            FindSpace::Block {
                id,
                name: None,
                xref_owned: true,
            } => format!("external reference #{} (unnamed)", id.0),
            FindSpace::Block {
                id,
                name: None,
                xref_owned: false,
            } => format!("block definition #{} (unnamed)", id.0),
        }
    }
}
/// One search hit: where it lives, the entity, the matching cell when the
/// entity is a table, and the drawn text that matched.
pub(crate) struct FindHit {
    space: FindSpace,
    pub(crate) entity: DbEntity,
    pub(crate) cell: Option<(usize, usize)>,
    pub(crate) text: String,
}
impl FindHit {
    fn entity_hit(entity: &DbEntity, space: FindSpace, text: String) -> Self {
        FindHit {
            space,
            entity: entity.clone(),
            cell: None,
            text,
        }
    }

    fn cell_hit(
        entity: &DbEntity,
        space: FindSpace,
        row: usize,
        column: usize,
        text: String,
    ) -> Self {
        FindHit {
            space,
            entity: entity.clone(),
            cell: Some((row, column)),
            text,
        }
    }
}
/// Every editable hit in the drawing: model space first, then each paper-space
/// layout in layout-id order.
pub(crate) fn collect_hits(
    drawing: &DrawingDatabase,
    needle: &str,
    case_sensitive: bool,
) -> Vec<FindHit> {
    let mut hits = Vec::new();
    for entity in drawing.model_space() {
        hits.extend(find_hits(entity, FindSpace::Model, needle, case_sensitive));
    }
    let mut layouts: Vec<_> = drawing.layouts().collect();
    layouts.sort_by_key(|layout| layout.id.0);
    for layout in layouts {
        let space = FindSpace::Layout(layout.id, layout.name.clone());
        for entity in drawing.layout_entities(layout.id) {
            hits.extend(find_hits(entity, space.clone(), needle, case_sensitive));
        }
    }
    hits
}
/// Matches stored in **block definitions** — text the viewport only reaches
/// through an `INSERT`.
///
/// This is a declared, read-only channel: `FIND` reports these matches with
/// their block name and count but never edits them. A definition's text is
/// shared by every instance in every space, so one replace would silently
/// rewrite geometry the user never selected; and anonymous definition blocks
/// hold derived content (dimension/table/hatch displays) owned by other
/// channels. `BEDIT` is the editing channel.
///
/// Only the block's **drawn** members are searched
/// ([`DrawingDatabase::block_entities`]), so a dynamic block's inactive
/// visibility state is not reported — matching what the viewport draws.
pub(crate) fn collect_block_hits(
    drawing: &DrawingDatabase,
    needle: &str,
    case_sensitive: bool,
) -> Vec<FindHit> {
    let mut blocks: Vec<_> = drawing.blocks().collect();
    blocks.sort_by_key(|block| block.id.0);
    let mut hits = Vec::new();
    for block in blocks {
        let xref_owned = drawing.is_xref_block(block.id);
        let space = FindSpace::Block {
            id: block.id,
            name: drawing.block_name(block.id).map(str::to_string),
            xref_owned,
        };
        for entity in drawing.block_entities(block.id) {
            hits.extend(find_hits(entity, space.clone(), needle, case_sensitive));
        }
    }
    hits
}
/// Every match in one entity. A table is searched cell by cell so a needle
/// cannot span two cells; every other text-bearing entity contributes at most
/// one hit.
pub(crate) fn find_hits(
    entity: &DbEntity,
    space: FindSpace,
    needle: &str,
    case_sensitive: bool,
) -> Vec<FindHit> {
    match &entity.geometry {
        SemanticGeometry::Text { text, .. } => {
            // Both MTEXT and single-line TEXT are matched against what they
            // draw: the viewport parses the same control content for each.
            let shown = mtext_preview_text(text);
            if contains(&shown, needle, case_sensitive) {
                vec![FindHit::entity_hit(entity, space, shown)]
            } else {
                Vec::new()
            }
        }
        SemanticGeometry::MultiLeader(leader)
            if leader.content().kind() == MLeaderContentKind::Text =>
        {
            let shown = mtext_preview_text(&leader.text().string);
            if contains(&shown, needle, case_sensitive) {
                vec![FindHit::entity_hit(entity, space, shown)]
            } else {
                Vec::new()
            }
        }
        SemanticGeometry::Table(table) => {
            // Cell text is drawn as a `Text` display child of the table, so it
            // is matched on the projection like every other text channel.
            let mut hits = Vec::new();
            for (row_index, row) in table.rows().iter().enumerate() {
                for (column_index, cell) in row.cells.iter().enumerate() {
                    if cell.text.is_empty() {
                        continue;
                    }
                    let shown = mtext_preview_text(&cell.text);
                    if contains(&shown, needle, case_sensitive) {
                        hits.push(FindHit::cell_hit(
                            entity,
                            space.clone(),
                            row_index,
                            column_index,
                            shown,
                        ));
                    }
                }
            }
            hits
        }
        _ => Vec::new(),
    }
}
/// Group consecutive hits by space, in traversal order.
pub(crate) fn space_groups(hits: &[FindHit]) -> Vec<(&FindSpace, &[FindHit])> {
    let mut groups: Vec<(&FindSpace, &[FindHit])> = Vec::new();
    let mut start = 0;
    while start < hits.len() {
        let mut end = start + 1;
        while end < hits.len() && hits[end].space == hits[start].space {
            end += 1;
        }
        groups.push((&hits[start].space, &hits[start..end]));
        start = end;
    }
    groups
}
