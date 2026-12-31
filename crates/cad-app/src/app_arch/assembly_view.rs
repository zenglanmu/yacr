//! `ASSEMBLYVIEW <assembly-name...>`: create a persistent named view that
//! shows only the members of a stored assembly.
//!
//! The command is a **document write**: it reads the existing `assembly`
//! marker (a model-space `TEXT` row carrying the native BIM element written by
//! `ASSEMBLY`), computes the top-level model-space entities that are **not**
//! members of it, and stores one named-view row in `tables/views.json`. The
//! view's camera, 2D/3D mode, work plane, active space and plan view range are
//! captured from the current viewport exactly like `VIEW SAVE`; its `hidden`
//! snapshot is the computed non-member set. The view is named after the
//! assembly.
//!
//! # Syntax and name
//!
//! `ASSEMBLYVIEW <assembly-name...>` joins the remaining typed tokens with
//! single spaces and trims them. The trimmed assembly name must be `1..=64`
//! characters long without C0/C1 control characters (`U+0000..=U+001F`,
//! `U+007F..=U+009F`); a bad name is refused as `assemblyview.name` with zero
//! writes. A payload that is not this command's input is refused as
//! `assemblyview.payload`. The command is Work-only: a Viewer session is
//! refused with `PermissionDenied` (the same rule as `VIEW SAVE`/`DELETE`).
//!
//! # Finding the assembly
//!
//! Candidates are the document's BIM elements of category `assembly` whose BIM
//! `name` or `Identity Data/Name` equals the requested name exactly
//! (case-sensitive), in ascending `EntityId` order. No candidate is
//! `assemblyview.not_found`; more than one is `assemblyview.ambiguous` (the
//! message lists every candidate id) with zero writes; the command never picks
//! one silently. The chosen marker must be a whole top-level model-space entity
//! row; a missing marker row or a marker outside the top-level model space is a
//! malformed marker refused as `assemblyview.members`.
//!
//! The member ids come from the marker's `Assembly Data/Members` text: decimal
//! entity ids separated by commas (the writer joins them with `", "`; the
//! reader trims each comma-separated token). The list must hold `1..=64`
//! decimal ids; an absent/empty property, a non-decimal or empty token, a
//! missing entity, a paper-space entity, a block member and any other
//! non-top-level entity are all refused as `assemblyview.members` with zero
//! writes. Unlike `ASSEMBLYLIST`, a malformed `Members` list is a refusal, not
//! a safe-default row. Duplicate ids collapse into one member.
//!
//! The marker row is not part of the member list that `ASSEMBLY` writes, so it
//! is a non-member and is hidden with the other non-members. If a hand-edited
//! `Members` text lists the marker itself, the stored list is honoured; a list
//! covering every top-level model-space entity (marker included) therefore
//! produces an empty hidden set.
//!
//! # Hidden set and view
//!
//! Top-level model-space entities are the rows with `space == Model` that are
//! not listed by any block definition (`drawing.blocks()`), the same rule the
//! steel automation collectors use. Paper-space rows and block members are not
//! part of the hidden set. The hidden snapshot is every top-level model-space
//! entity whose id is not a member id, sorted by ascending id and de-duplicated
//! (a `BTreeSet` traversal provides both). It includes the assembly marker and
//! every other non-member row (BIM elements, lines, text, …). Members stay
//! visible.
//!
//! The view is built with [`crate::view_persist::named_view_from_snapshot`]
//! from the current viewport's `ViewSnapshot::capture`, its `view_range` and
//! `session.active_space`. `hidden` is always `Some(hidden)`: an empty vector
//! means "really nothing hidden" and restores by clearing the top-level hidden
//! set, whereas `None` would mean a pre-61 row that leaves visibility alone.
//!
//! # Duplicate view names and transaction
//!
//! The named-view table compares names case-insensitively. If a view with the
//! assembly name already exists (exactly or case-insensitively), the command is
//! refused as `assemblyview.duplicate` with zero writes and never overwrites
//! the existing view. The write goes through `plan_save_named_view` and
//! `write_named_view`, the same path as `VIEW SAVE`: one revision and one undo
//! step that removes the view; redo restores the same row (name, camera, mode,
//! space, view range and hidden snapshot). No entity is written and the
//! current `session.hidden_entities`, `session.active_space`, selection or
//! viewport camera are not changed.
//!
//! The outcome follows `VIEW SAVE`: `objects` is empty, `changes` is `None`,
//! and one `assemblyview.created` diagnostic carries the assembly/view name,
//! the marker entity id, the member count, the member ids and the hidden count.
//!
//! Wiring note (shared registration is owned by the registry change):
//! `app_arch.rs` declares `mod assembly_view;`, `CommandId::AssemblyView`,
//! `ArchCommand::AssemblyView(AssemblyViewInput { name })` and
//! `AssemblyViewInput` are registered (with the input struct in
//! `command_payload/payload_extra/assembly_view.rs`), the command table/dispatch
//! entry calls `Application::assembly_view`, the `ASSEMBLYVIEW <name...>` typed
//! parser lives in `cad-ui-core`, and this test module is declared from
//! `tests/drawing/mod.rs`.

use super::*;

use std::collections::BTreeSet;

use cad_db::{BimElement, DrawingDatabase};
use cad_domain::{EntityId, SpaceId};

/// Longest accepted assembly/view name, in characters (after trimming).
const MAX_ASSEMBLY_VIEW_NAME_CHARS: usize = 64;

/// Most member ids a stored `Assembly Data/Members` list may hold.
const MAX_ASSEMBLY_VIEW_MEMBERS: usize = 64;

/// Stored BIM category of an assembly marker.
const ASSEMBLY_CATEGORY: &str = "assembly";

/// Whether `value` contains a C0 or C1 control character.
fn assembly_view_has_control(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// A trimmed, non-empty, bounded, control-character-free assembly name.
fn assembly_view_name(raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > MAX_ASSEMBLY_VIEW_NAME_CHARS
        || assembly_view_has_control(name)
    {
        return Err(invalid(
            "assemblyview.name",
            format!(
                "{raw:?} must be 1..={MAX_ASSEMBLY_VIEW_NAME_CHARS} characters without control \
                 characters after trimming"
            ),
        ));
    }
    Ok(name.to_string())
}

/// Refuse a member-list problem with the stable `assemblyview.members` marker.
fn assembly_view_members_error(detail: impl std::fmt::Display) -> CadError {
    invalid("assemblyview.members", detail)
}

/// Every `assembly` category BIM element matching `name` exactly through its
/// BIM `name` or its `Identity Data/Name`, in ascending `EntityId` order.
fn matching_assembly_markers(drawing: &DrawingDatabase, name: &str) -> Vec<EntityId> {
    let mut ids: Vec<EntityId> = drawing
        .bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some(ASSEMBLY_CATEGORY))
        .filter(|(_, element)| {
            element.pset_text("Identity Data", "Name") == Some(name)
                || element.name.as_deref() == Some(name)
        })
        .map(|(id, _)| *id)
        .collect();
    ids.sort();
    ids
}

/// All whole top-level model-space entity ids: `space == Model` and not a
/// member of any block definition. Sorted ascending without duplicates.
fn top_level_model_ids(drawing: &DrawingDatabase) -> BTreeSet<EntityId> {
    let block_members: BTreeSet<EntityId> = drawing
        .blocks()
        .flat_map(|block| block.entities.iter().copied())
        .collect();
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Model && !block_members.contains(&entity.id))
        .map(|entity| entity.id)
        .collect()
}

/// Parse and validate the stored `Assembly Data/Members` list of one marker.
///
/// Returns the unique member ids in stored order (the first occurrence keeps
/// its position). Every id must be a whole top-level model-space entity of this
/// drawing; 1..=64 decimal tokens are required.
fn parse_assembly_members(
    drawing: &DrawingDatabase,
    element: &BimElement,
    marker: EntityId,
    top_level: &BTreeSet<EntityId>,
) -> CadResult<Vec<EntityId>> {
    let Some(raw) = element.pset_text("Assembly Data", "Members") else {
        return Err(assembly_view_members_error(format!(
            "assembly marker entity {} has no `Assembly Data/Members` text property",
            marker.0
        )));
    };
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(assembly_view_members_error(format!(
            "assembly marker entity {} has an empty `Assembly Data/Members` list",
            marker.0
        )));
    }
    let mut tokens = Vec::new();
    for token in raw.split(',') {
        let token = token.trim();
        if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(assembly_view_members_error(format!(
                "`Assembly Data/Members` of assembly marker entity {} has a malformed token \
                 {token:?} (expected decimal entity ids separated by commas)",
                marker.0
            )));
        }
        let raw_id: u128 = token.parse().map_err(|_| {
            assembly_view_members_error(format!(
                "`Assembly Data/Members` token {token:?} of assembly marker entity {} does not \
                 fit an entity id",
                marker.0
            ))
        })?;
        tokens.push(EntityId(raw_id));
    }
    if tokens.is_empty() || tokens.len() > MAX_ASSEMBLY_VIEW_MEMBERS {
        return Err(assembly_view_members_error(format!(
            "assembly marker entity {} lists {} member id(s); 1..={MAX_ASSEMBLY_VIEW_MEMBERS} \
             are required",
            marker.0,
            tokens.len()
        )));
    }
    let mut seen = BTreeSet::new();
    let mut members = Vec::with_capacity(tokens.len());
    for id in tokens {
        if !seen.insert(id) {
            continue;
        }
        if !top_level.contains(&id) {
            let reason = if drawing.entity(id).is_some() {
                "is not a top-level model-space entity"
            } else {
                "does not exist in this document"
            };
            return Err(assembly_view_members_error(format!(
                "assembly member entity {} (listed by marker entity {}) {reason}",
                id.0, marker.0
            )));
        }
        members.push(id);
    }
    if members.is_empty() {
        return Err(assembly_view_members_error(format!(
            "assembly marker entity {} resolves to no member entities",
            marker.0
        )));
    }
    Ok(members)
}

/// The sorted top-level model-space ids that are not members.
fn assembly_hidden_ids(
    top_level: &BTreeSet<EntityId>,
    members: &[EntityId],
) -> Vec<EntityId> {
    let member_ids: BTreeSet<EntityId> = members.iter().copied().collect();
    top_level
        .iter()
        .filter(|id| !member_ids.contains(*id))
        .copied()
        .collect()
}

impl Application {
    /// `ASSEMBLYVIEW <assembly-name...>`: store a named view showing only the
    /// members of one existing assembly (Work-only, one revision/undo step).
    pub(crate) fn assembly_view(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::AssemblyView(input)) => input,
            _ => {
                return Err(invalid(
                    "assemblyview.payload",
                    format!(
                        "ASSEMBLYVIEW takes <assembly-name...>: the name is \
                         1..={MAX_ASSEMBLY_VIEW_NAME_CHARS} characters"
                    ),
                ))
            }
        };
        // Same rule as VIEW SAVE/DELETE: the named-view table is a document
        // write, so a read-only Viewer session is refused before any work.
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let name = assembly_view_name(&input.name)?;
        let document_id = command.document;
        let (marker_id, members, hidden) = {
            let drawing = self.drawing(document_id)?;
            let candidates = matching_assembly_markers(drawing, &name);
            let Some(&marker_id) = candidates.first() else {
                return Err(invalid(
                    "assemblyview.not_found",
                    format!("no assembly named `{name}` is stored in this document"),
                ));
            };
            if candidates.len() > 1 {
                let ids = candidates
                    .iter()
                    .map(|id| id.0.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(invalid(
                    "assemblyview.ambiguous",
                    format!(
                        "{} assemblies match `{name}` (candidate entity ids: {ids}); \
                         ASSEMBLYVIEW refuses to choose one silently",
                        candidates.len()
                    ),
                ));
            }
            let top_level = top_level_model_ids(drawing);
            if !top_level.contains(&marker_id) {
                return Err(assembly_view_members_error(format!(
                    "assembly marker entity {} for `{name}` is not a top-level model-space entity",
                    marker_id.0
                )));
            }
            let Some(element) = drawing.bim_element(marker_id) else {
                return Err(assembly_view_members_error(format!(
                    "assembly marker entity {} for `{name}` has no BIM element row",
                    marker_id.0
                )));
            };
            let members = parse_assembly_members(drawing, element, marker_id, &top_level)?;
            // The table compares names case-insensitively, so this refuses a
            // collision even when only the case differs. Never overwrite.
            if let Some(existing) = drawing.named_views().resolve(&name) {
                return Err(invalid(
                    "assemblyview.duplicate",
                    format!(
                        "a named view `{}` already exists in this drawing; ASSEMBLYVIEW creates \
                         a new view named `{name}` and never overwrites an existing one",
                        existing.name
                    ),
                ));
            }
            let hidden = assembly_hidden_ids(&top_level, &members);
            (marker_id, members, hidden)
        };
        let hidden_count = hidden.len();
        let (view, view_range) = {
            let viewport = self
                .workspace
                .viewports
                .get(&command.viewport)
                .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
            (ViewSnapshot::capture(viewport), viewport.view_range)
        };
        let named = crate::view_persist::named_view_from_snapshot(
            name.clone(),
            &view,
            session.active_space.clone(),
            view_range,
            Some(hidden),
        );
        let planned = {
            let drawing = self.drawing(document_id)?;
            match drawing.plan_save_named_view(named)? {
                Some(planned) => planned,
                // The duplicate check above already refused an existing row;
                // reaching here would mean the planned row was an identical
                // existing view, which is still a duplicate for ASSEMBLYVIEW.
                None => {
                    return Err(invalid(
                        "assemblyview.duplicate",
                        format!("a named view `{name}` already exists in this drawing"),
                    ))
                }
            }
        };
        if planned.replaced {
            return Err(invalid(
                "assemblyview.duplicate",
                format!(
                    "a named view `{name}` already exists in this drawing; ASSEMBLYVIEW never \
                     overwrites an existing view"
                ),
            ));
        }
        self.write_named_view(
            document_id,
            planned.patch,
            &format!("ASSEMBLYVIEW {name}"),
        )?;
        let count = self.drawing(document_id)?.named_views().len();
        let member_list = members
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assemblyview.created".into(),
                message: format!(
                    "ASSEMBLYVIEW: created named view `{name}` from assembly `{name}` at marker \
                     entity {} with {} member(s) [{member_list}] and {hidden_count} hidden \
                     top-level model-space entity/entities (the members stay visible); {count} \
                     saved view(s) in the drawing",
                    marker_id.0,
                    members.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
