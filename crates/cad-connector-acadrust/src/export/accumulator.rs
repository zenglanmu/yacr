//! Output accumulator and the block/clip bookkeeping shared by every writer.
//!
//! Split out of [`super::entity`] so that module stays under the 1000-line
//! limit. Nothing here decides *what* geometry becomes; it collects the output
//! entities, the explicit conversion/drop entries, and the block-reference state
//! the BLOCKS/INSERT and XCLIP writers coordinate through.

use std::collections::{BTreeMap, BTreeSet};

use acadrust::entities::EntityType;
use cad_db::DbEntity;
use cad_domain::*;

use super::entity::EntityContext;
use super::report::{ExportCounts, ExportDiagnostic, ExportOutcome, MappingOutcome};

/// A block definition written into the output, as one `BLOCK_RECORD`.
#[derive(Debug, Clone)]
pub(crate) struct WrittenBlock {
    /// The table name the record was written with.
    pub name: String,
    /// `true` when a dynamic-block visibility descriptor reduced the member set.
    pub visibility_applied: bool,
}

/// A hatch boundary association recorded during entity emission, awaiting the
/// post-pass that allocates output handles.
///
/// The domain hatch names boundary entities by `EntityId`; the DXF writer needs
/// the handles `CadDocument::add_entity` allocates, which exist only after all
/// entities have been emitted. The post-pass resolves each source entity here
/// to its written handle and fills groups `71`/`97`/`330`.
#[derive(Debug, Clone)]
pub(crate) struct PendingHatchAssoc {
    /// The hatch entity the association belongs to.
    pub source: EntityId,
    /// The recorded association paths (loop index + source entity ids).
    pub paths: Vec<HatchAssocPath>,
}

/// Mutable output accumulated while mapping.
pub(crate) struct ExportAccumulator {
    /// Mapped output entities plus the source entity they came from.
    ///
    /// The source is `Some` for a top-level emitted entity and for a block
    /// member emitted into its `BLOCK_RECORD` (the latter is drained there and
    /// recorded in [`Self::block_member_handles`], never in the top-level group
    /// handle map); a dimension content child emitted while expanding another
    /// record is `None`, because no group can address it by a top-level handle.
    /// The pair is what lets the exporter link a written handle back to a
    /// persisted group member.
    pub entities: Vec<(Option<EntityId>, EntityType)>,
    /// The handle each written block member got from `CadDocument::add_entity`,
    /// keyed by its source entity and keeping the first written record.
    ///
    /// Block members are added to the document while their `BLOCK_RECORD` is
    /// written, before the top-level handle map exists; field hosts such as an
    /// `ATTDEF` default value or a `TABLE` cell live on those members, so the
    /// field pass needs the handle they were written with. The first record per
    /// source is its addressable handle, the same rule as the top-level map.
    pub block_member_handles: BTreeMap<EntityId, acadrust::types::Handle>,
    /// Source entity of the record currently being emitted.
    pub source: Option<EntityId>,
    pub counts: ExportCounts,
    pub entries: Vec<ExportDiagnostic>,
    pub notes: Vec<ExportDiagnostic>,
    /// Block definitions reached by an INSERT expansion (the explode fallback).
    pub expanded_blocks: BTreeSet<BlockId>,
    /// Block definitions written as real `BLOCK_RECORD`s, by id.
    pub written_blocks: BTreeMap<BlockId, WrittenBlock>,
    /// Blocks a reference reached that could not be written, with the reason.
    pub refused_blocks: BTreeMap<BlockId, String>,
    /// Number of block references written as real `INSERT` records.
    pub written_inserts: usize,
    /// Monotonic counter for generated `*D...` dimension content-block names.
    pub dim_block_counter: usize,
    /// While true, [`ExportAccumulator::record`] drops its entry: used to write
    /// a dimension's content-block members without counting each one as a
    /// separate source geometry (the dimension itself is one outcome).
    pub suppress_records: bool,
    /// MULTILEADER style records written so far, keyed by the lower-cased style
    /// name: one `MLEADERSTYLE` object per distinct name, first snapshot wins
    /// (ADR 0019 decision D).
    pub mleader_styles: BTreeMap<String, (String, MLeaderStyleValues)>,
    /// `true` once any `3DSOLID` record was queued — including one emitted as a
    /// block member and then drained into a `BLOCK_RECORD`.
    ///
    /// The DXF container decides the `3DSOLID` payload form: inline SAT text
    /// before AC1027, a SAB/ASM blob in `ACDSDATA` from AC1027 on (see
    /// `export::export`). The report note must therefore see a solid wherever it
    /// was emitted; reading this flag on `entities` alone would miss a body
    /// written inside a block definition.
    pub written_solid3d: bool,
    /// Hatch associations awaiting the output-handle post-pass.
    pub hatch_assoc: Vec<PendingHatchAssoc>,
    /// Source objects whose `XCLIP` boundary was already reported. A clipped
    /// reference reaches the entity mapper once per array cell and once per
    /// block-member walk with the same source object, so the loss is recorded
    /// once.
    pub reported_clips: BTreeSet<ObjectId>,
    /// Xref blocks reached by a written `INSERT` (the placement record exists).
    pub xref_inserted_blocks: BTreeSet<BlockId>,
}

impl ExportAccumulator {
    pub(crate) fn new() -> Self {
        ExportAccumulator {
            entities: Vec::new(),
            block_member_handles: BTreeMap::new(),
            source: None,
            counts: ExportCounts::default(),
            entries: Vec::new(),
            notes: Vec::new(),
            expanded_blocks: BTreeSet::new(),
            written_blocks: BTreeMap::new(),
            refused_blocks: BTreeMap::new(),
            written_inserts: 0,
            dim_block_counter: 0,
            suppress_records: false,
            mleader_styles: BTreeMap::new(),
            written_solid3d: false,
            hatch_assoc: Vec::new(),
            reported_clips: BTreeSet::new(),
            xref_inserted_blocks: BTreeSet::new(),
        }
    }

    pub(crate) fn record(&mut self, object: Option<ObjectId>, kind: &str, outcome: MappingOutcome) {
        if self.suppress_records {
            return;
        }
        match outcome {
            MappingOutcome::Exact => self.counts.exact += 1,
            MappingOutcome::Converted(reasons) => {
                self.counts.converted += 1;
                for reason in reasons {
                    self.entries.push(ExportDiagnostic {
                        object,
                        code: format!("export.converted.{kind}"),
                        message: reason,
                        outcome: ExportOutcome::Converted,
                    });
                }
            }
            MappingOutcome::Dropped(reasons) => {
                self.counts.dropped += 1;
                for reason in reasons {
                    self.entries.push(ExportDiagnostic {
                        object,
                        code: format!("export.dropped.{kind}"),
                        message: reason,
                        outcome: ExportOutcome::Dropped,
                    });
                }
            }
        }
    }

    /// Record a drop under an explicit stable code.
    ///
    /// Most drops use the derived `export.dropped.<kind>` spelling. This entry
    /// point exists for losses whose code is itself the contract and names the
    /// missing feature (`export.xref_path_missing`,
    /// `export.xref_insert_not_written`, `export.xclip_clip_dropped`, ...) rather
    /// than only the entity kind. It still counts as a drop, so the report can
    /// never stay `Complete`.
    pub(crate) fn record_dropped_code(
        &mut self,
        object: Option<ObjectId>,
        code: &str,
        reasons: Vec<String>,
    ) {
        if self.suppress_records {
            return;
        }
        self.counts.dropped += 1;
        for reason in reasons {
            self.entries.push(ExportDiagnostic {
                object,
                code: code.to_string(),
                message: reason,
                outcome: ExportOutcome::Dropped,
            });
        }
    }

    /// Record a conversion under an explicit stable code.
    ///
    /// Most conversions use the derived `export.converted.<kind>` spelling. This
    /// entry point exists for outcomes whose code is itself the contract and
    /// names the missing feature (`acis.curved_face_not_written`,
    /// `acis.multi_shell_not_written`, ...) rather than only the entity kind. It
    /// still counts as one converted geometry, so the report can never stay
    /// `Complete`.
    pub(crate) fn record_converted_code(
        &mut self,
        object: Option<ObjectId>,
        code: &str,
        reasons: Vec<String>,
    ) {
        if self.suppress_records {
            return;
        }
        self.counts.converted += 1;
        for reason in reasons {
            self.entries.push(ExportDiagnostic {
                object,
                code: code.to_string(),
                message: reason,
                outcome: ExportOutcome::Converted,
            });
        }
    }

    /// Record a source `XCLIP` boundary the output cannot carry.
    ///
    /// A boundary is a **display attribute** of a block reference. It is written
    /// as the reference's `ACAD_FILTER`/`SPATIAL_FILTER` chain whenever the
    /// reference itself is written as one real `INSERT`
    /// (see [`super::insert`]); this entry is for the cases where it is not.
    /// `reason` names which: the reference is exploded (with the exploded
    /// reference's own reason), the reference is refused outright, or the stored
    /// clip cannot be attached to a written `INSERT` at all. The loss is named
    /// instead of silently exporting the block content unclipped. Deduped per
    /// source object: an array reference and every block-member walk reach the
    /// entity mapper with the same object identity.
    pub(super) fn record_clip_dropped(
        &mut self,
        entity: &DbEntity,
        ctx: &EntityContext,
        reason: &str,
    ) {
        if self.suppress_records {
            return;
        }
        let Some(clip) = ctx.database.entity_render_attributes(entity.id).clip else {
            return;
        };
        if !self.reported_clips.insert(entity.object.id) {
            return;
        }
        self.record_dropped_code(
            Some(entity.object.id),
            "export.xclip_clip_dropped",
            vec![format!(
                "the block reference's XCLIP boundary ({} point(s), switched {}) is not written: \
                 {reason}",
                clip.vertices.len(),
                if clip.visible { "on" } else { "off" }
            )],
        );
    }

    pub(super) fn push(&mut self, entity: EntityType, ctx: &EntityContext) -> CadResult<()> {
        if self.entities.len() >= ctx.limits.max_output_entities {
            return Err(CadError::InvalidInput(format!(
                "export exceeds the {} entity output limit",
                ctx.limits.max_output_entities
            )));
        }
        if matches!(entity, EntityType::Solid3D(_)) {
            self.written_solid3d = true;
        }
        self.entities.push((self.source, entity));
        Ok(())
    }
}
