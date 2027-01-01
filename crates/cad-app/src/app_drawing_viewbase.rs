//! Bounded model-document source views: `VIEWBASE`, `VIEWPROJ`, `VIEWDETAIL`,
//! `VIEWSECTION` and `VIEWUPDATE`.
//!
//! `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]` records one base view of
//! the selected top-model exact sources on the active paper sheet: a fresh
//! copy layer `VIEW_BASE_<n>` (plus `VIEW_BASE_HIDDEN_<n>` with `DASHED` when
//! `HIDDEN`), the derived LINE/CIRCLE/ARC/… rows, a paper viewport fitted to
//! the derived rows and a paper label `VIEWBASE <DIRECTION>`. `VIEWPROJ
//! <DIRECTION> [SCALE <factor>] [HIDDEN]` creates `VIEW_PROJ_<n>` from the
//! **recorded source entities** of the selected (or only) recorded view — the
//! projection is re-derived in the new direction, never copied from the 2D
//! rows. `VIEWUPDATE` (payload-free) re-reads every recorded view's sources'
//! current exact geometry and replaces the derived rows of its copy layer(s)
//! in one transaction; layers, viewports, labels and the recorded source ids
//! stay unchanged.
//!
//! Directions are `FRONT`, `BACK`, `LEFT`, `RIGHT`, `TOP`, `BOTTOM`, `ISO`,
//! `DIMETRIC` and `TRIMETRIC`. The non-hidden path is the exact `DRAWVIEW`
//! projection (exact B-rep edges expanded, circles/arcs/ellipses kept exact);
//! `HIDDEN` reuses the bounded `MAKE2D` hidden-line classification restricted
//! to the recorded source entity ids (the stored display tessellation is the
//! occlusion surface, like `DRAWVIEW ... HIDDEN`). `TOP` is the plan view with
//! the identity projection, which `DRAWVIEW` does not offer as a projected
//! side.
//!
//! Explicit boundaries: a source must be an exact `Body3d` or a drawable curve
//! (`VIEWBASE` refuses non-exact bodies by `viewbase.not_exact` and other
//! kinds by `viewbase.unsupported_source`); at most 64 sources, 4 recorded
//! views per sheet (5 viewports with the initial sheet view) and
//! `MAX_VIEW_ROWS` derived rows per view, refused by name before any write;
//! the source scan reads the selected ids only (never the whole model); a
//! recorded view is static until `VIEWUPDATE` runs and nothing else in the
//! drawing triggers a rebuild. A sheet whose viewports are not the initial
//! view plus recorded source views (for example a `DRAWVIEW`/`SECTIONVIEW`/
//! `DETAILVIEW` layout) is refused by `viewbase.layout` rather than
//! rearranged. The records are host/session metadata saved in
//! `tables/drawing-view-records.json` (`.ymodel` minor 127) for the current
//! document only when at least one active record exists; a record whose copy
//! layer is gone (for example after undoing the creating command) is ignored
//! by `VIEWUPDATE`/`VIEWPROJ` and never written, while redo restores it.
//!
//! `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]` records a detail
//! view of a circular region of the selected recorded base/projected view
//! (parent = the selected view-layer entity, or the active sheet's only
//! base/projected record): the parent's projected rows are re-derived from the
//! parent's recorded source entities, clipped to the disc around `(x, y)` in
//! the parent view plane, and written to `VIEW_DETAIL_<n>` together with the
//! circular border; the paper viewport fits the disc (the recorded `SCALE`
//! multiplies the automatic fit), the label is `DETAIL <letter>` and the
//! parent view gets a static `VIEW_DETAILMARK_<n>` viewport-visible boundary
//! circle + letter marker. `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>]
//! [SCALE <factor>] [HIDDEN]` records a section view of the same parent: the
//! parent's projected rows are rigidly rotated so the cut line `A -> B`
//! becomes the section view's vertical axis
//! (`p' = ((p-A)·n, -(p-A)·t)` with `t` the unit cut direction and `n` its left
//! normal, then rotated counter-clockwise by `ANGLE` degrees about `A`) and
//! clipped to the kept half-plane `x' >= 0` (the left side of `A -> B`); the
//! surviving exact geometry goes on `SECTION_<layer id>` (the existing
//! `SECTIONVIEW` ownership/lettering rule counts it, so `SECTION A-A` letters
//! stay shared and document-wide) with a paper viewport and `SECTION <L>-<L>`
//! label, and the parent gets a static `CUTMARK_<layer id + 1>` cut line with
//! two view arrows and two letter labels. `HIDDEN` reuses the bounded `MAKE2D`
//! HLR pass for the parent direction and writes the hidden runs on the paired
//! hidden layer (`VIEW_DETAIL_HIDDEN_<n>` / `SECTION_HIDDEN_<id>`). Both
//! commands are recorded in `tables/drawing-view-records.json` (`.ymodel`
//! minor 129) with their parent layer, cut/region parameters and letter, and
//! `VIEWUPDATE` re-derives all of them from the recorded sources.
//!
//! Explicit boundary: detail/section views derive from the parent's
//! **projected view plane** (a 2D cut-away of the parent projection); a true
//! 3D solid half-space section (depth-aware B-rep cut faces, hatching of the
//! cut face) is not implemented. `ANGLE` therefore rotates the derived section
//! rows in the section view plane about the cut start rather than selecting a
//! hatch angle, and no `PATTERN`/hatch is drawn. A detail/section view cannot
//! be the parent of another `VIEWDETAIL`/`VIEWSECTION`; `VIEWPROJ` still
//! re-projects any recorded view's sources.

mod commit;
mod derived;
mod geometry;
mod layout;
mod records;

pub(crate) use records::{rows_from_json, rows_to_json};

use std::sync::Arc;

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{CadError, CadResult, Diagnostic, EntityId, LayerId, LayoutId, ObjectId, SpaceId};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

use commit::{RecordedViewFamily, RecordedViewRequest};

/// `VIEWBASE <direction> [SCALE <factor>] [HIDDEN]` input.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewBaseInput {
    /// One of `FRONT`, `BACK`, `LEFT`, `RIGHT`, `TOP`, `BOTTOM`, `ISO`,
    /// `DIMETRIC`, `TRIMETRIC` (matched ASCII case-insensitively by the host).
    pub direction: String,
    /// Paper fit scale factor in `(0, 1000]`; `1.0` is the automatic fit.
    pub scale: f64,
    /// Whether the HLR pass also writes the `DASHED` hidden-line layer.
    pub hidden: bool,
}

/// `VIEWPROJ <direction> [SCALE <factor>] [HIDDEN]` input.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewProjInput {
    /// One of the nine source-view directions.
    pub direction: String,
    /// Paper fit scale factor in `(0, 1000]`.
    pub scale: f64,
    /// Whether the projected view also writes the hidden-line layer.
    pub hidden: bool,
}

/// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]` input: the disc
/// centre and radius in the parent view's projected plane, the paper fit
/// magnifier (`1.0` = automatic fit) and the optional hidden-line pass.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewDetailInput {
    pub center: [f64; 2],
    pub radius: f64,
    pub scale: f64,
    pub hidden: bool,
}

/// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`
/// input: the cut line in the parent view's projected plane, the in-plane
/// rotation of the derived section rows about the cut start, the paper fit
/// scale and the optional hidden-line pass.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewSectionInput {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub angle_deg: f64,
    pub scale: f64,
    pub hidden: bool,
}

/// What a recorded source view represents: the two original projection kinds
/// and the two derived model-document view kinds. The kind is persisted only
/// for `Detail`/`Section` rows (minor 129); a legacy row without a `kind` key
/// decodes to `Base` (no parent) or `Projected` (with a parent).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SourceViewKind {
    /// `VIEWBASE`: no parent.
    Base,
    /// `VIEWPROJ`: a parent base/projected/detail/section view layer.
    Projected,
    /// `VIEWDETAIL`: the disc centre + radius in the parent view plane and the
    /// detail label letter.
    Detail {
        center: [f64; 2],
        radius: f64,
        letter: char,
    },
    /// `VIEWSECTION`: the cut line in the parent view plane, the in-plane
    /// rotation in degrees (normalized to `[0, 360)`) and the section letter.
    Section {
        start: [f64; 2],
        end: [f64; 2],
        angle: f64,
        letter: char,
    },
}

/// One recorded model-document view: the runtime authority for `VIEWPROJ`
/// (parent lookup / recorded source ids) and `VIEWUPDATE` (rebuild), persisted
/// in `tables/drawing-view-records.json` (minor 128; detail/section rows add
/// the minor-129 `kind`/`detail`/`section` keys).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SourceViewRecord {
    /// The visible copy layer (`VIEW_BASE_<n>` / `VIEW_PROJ_<n>`).
    pub(crate) visible_layer: LayerId,
    /// The hidden-line copy layer when the view was created with `HIDDEN`.
    pub(crate) hidden_layer: Option<LayerId>,
    /// The recorded projection direction (`FRONT`, …, `TRIMETRIC`).
    pub(crate) direction: String,
    /// The paper fit scale factor.
    pub(crate) scale: f64,
    /// Whether the view owns the hidden-line layer.
    pub(crate) hidden: bool,
    /// The top-model source entity ids, sorted ascending.
    pub(crate) sources: Vec<EntityId>,
    /// The parent view layer for a `VIEWPROJ` view; `None` for a `VIEWBASE`.
    pub(crate) parent: Option<LayerId>,
    /// What the view represents and its detail/section geometry parameters.
    pub(crate) kind: SourceViewKind,
}

/// The fixed draw order of the paper view label (`VIEWBASE <dir>` /
/// `VIEWPROJ <dir>`), kept clear of the section label's 7000.
const VIEW_LABEL_ORDER: i64 = 7100;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    geometry::invalid(code, detail)
}

fn validate_direction(direction: &str, command: &str) -> CadResult<()> {
    if geometry::is_view_direction(direction) {
        return Ok(());
    }
    Err(invalid(
        &format!("{}.argument", command.to_ascii_lowercase()),
        format!(
            "{command} supports FRONT, BACK, LEFT, RIGHT, TOP, BOTTOM, ISO, DIMETRIC and \
             TRIMETRIC; got {:?}",
            direction
        ),
    ))
}

fn validate_scale(scale: f64) -> CadResult<f64> {
    if !(scale.is_finite() && scale > 0.0 && scale <= 1000.0) {
        return Err(invalid(
            "viewbase.scale",
            format!("the view scale must be finite, greater than 0 and at most 1000; got {scale}"),
        ));
    }
    Ok(scale)
}

/// The `VIEWBASE` source selection: at least one selected whole top-model row
/// on a non-copy model layer, every row an exact body or drawable curve.
fn resolve_selected_sources(
    session: &SessionState,
    command: &Command,
    drawing: &DrawingDatabase,
) -> CadResult<Vec<EntityId>> {
    let references = session.selection.refs().to_vec();
    if references.is_empty() {
        return Err(invalid(
            "viewbase.selection",
            "VIEWBASE needs at least one selected model-space exact body or drawable curve",
        ));
    }
    let mut sources: Vec<EntityId> = Vec::new();
    for reference in &references {
        if reference.document != command.document {
            return Err(invalid(
                "viewbase.foreign_document",
                "the selected source belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "viewbase.not_addressable",
                "VIEWBASE reads whole top-model rows, never a block member or sub-element",
            ));
        }
        if sources.contains(&reference.entity) {
            continue;
        }
        let Some(entity) = drawing.entity(reference.entity) else {
            return Err(invalid(
                "viewbase.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            ));
        };
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "viewbase.not_addressable",
                format!("entity {} is not a model-space row", entity.id.0),
            ));
        }
        if !crate::app_drawing_detail_curves::is_model_source_layer(drawing, entity.layer) {
            return Err(invalid(
                "viewbase.not_addressable",
                format!("entity {} sits on a drawing-copy layer", entity.id.0),
            ));
        }
        if let Some((code, reason)) = geometry::source_refusal(entity) {
            return Err(invalid(code, reason));
        }
        sources.push(reference.entity);
    }
    if sources.len() > geometry::MAX_VIEW_SOURCE_ENTITIES {
        return Err(invalid(
            "viewbase.budget",
            format!(
                "VIEWBASE reads at most {} source entities; got {}",
                geometry::MAX_VIEW_SOURCE_ENTITIES,
                sources.len()
            ),
        ));
    }
    sources.sort_by_key(|id| id.0);
    Ok(sources)
}

/// The `VIEWPROJ` parent: selected entities on a recorded view layer of this
/// sheet, or — with no selection — the sheet's only recorded view.
fn resolve_projection_parent(
    session: &SessionState,
    command: &Command,
    drawing: &DrawingDatabase,
    records: &[SourceViewRecord],
) -> CadResult<SourceViewRecord> {
    let references = session.selection.refs().to_vec();
    if references.is_empty() {
        if let [only] = records {
            return Ok(only.clone());
        }
        return Err(invalid(
            "viewproj.parent",
            format!(
                "VIEWPROJ needs one selected view-layer entity or exactly one recorded view on \
                 the sheet; found {} recorded views and no selection",
                records.len()
            ),
        ));
    }
    let mut parent: Option<&SourceViewRecord> = None;
    for reference in &references {
        if reference.document != command.document {
            return Err(invalid(
                "viewproj.foreign_document",
                "the selected view belongs to another document",
            ));
        }
        if reference.sub_element.is_some() || !reference.instance.0.is_empty() {
            return Err(invalid(
                "viewproj.parent",
                "VIEWPROJ reads whole view-layer entity rows, never a block member or sub-element",
            ));
        }
        let Some(entity) = drawing.entity(reference.entity) else {
            return Err(invalid(
                "viewproj.parent",
                format!(
                    "selected entity {} does not exist any more",
                    reference.entity.0
                ),
            ));
        };
        let Some(record) = records.iter().find(|record| {
            record.visible_layer == entity.layer || record.hidden_layer == Some(entity.layer)
        }) else {
            return Err(invalid(
                "viewproj.parent",
                format!(
                    "selected entity {} is not on a recorded source-view layer of this sheet",
                    entity.id.0
                ),
            ));
        };
        match parent {
            Some(existing) if existing.visible_layer != record.visible_layer => {
                return Err(invalid(
                    "viewproj.parent",
                    "select view-layer entities from one recorded view only",
                ));
            }
            Some(_) => {}
            None => parent = Some(record),
        }
    }
    parent.cloned().ok_or_else(|| {
        invalid(
            "viewproj.parent",
            "VIEWPROJ needs one selected view-layer entity or exactly one recorded view on the sheet",
        )
    })
}

impl Application {
    /// `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]`: record one base view
    /// of the selected exact model sources on the active paper sheet.
    pub(crate) fn view_base(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::ViewBase(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "viewbase.payload",
                    "VIEWBASE takes a ViewBaseInput payload",
                ))
            }
        };
        let direction = input.direction.trim().to_ascii_uppercase();
        validate_direction(&direction, "VIEWBASE")?;
        let scale = validate_scale(input.scale)?;
        let drawing = self.drawing(command.document)?.clone();
        let placement = layout::placement(
            session,
            command,
            &drawing,
            &self.drawing_view_records,
            "VIEWBASE",
        )?;
        let sources = resolve_selected_sources(session, command, &drawing)?;
        let derived = geometry::derive_view_rows(&drawing, &sources, &direction, input.hidden)?;
        let label = format!("VIEWBASE {direction}");
        self.add_recorded_view(RecordedViewRequest {
            command,
            placement,
            command_name: "VIEWBASE",
            code_prefix: "viewbase",
            direction: direction.as_str(),
            scale,
            hidden: input.hidden,
            sources: sources.as_slice(),
            parent: None,
            label: label.as_str(),
            family: RecordedViewFamily::Source,
            derived,
        })
    }

    /// `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`: record one projected
    /// view re-derived from the parent view's recorded source entities.
    pub(crate) fn view_projection(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::ViewProjection(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "viewproj.payload",
                    "VIEWPROJ takes a ViewProjInput payload",
                ))
            }
        };
        let direction = input.direction.trim().to_ascii_uppercase();
        validate_direction(&direction, "VIEWPROJ")?;
        let scale = validate_scale(input.scale)?;
        let drawing = self.drawing(command.document)?.clone();
        let placement = layout::placement(
            session,
            command,
            &drawing,
            &self.drawing_view_records,
            "VIEWPROJ",
        )?;
        let parent = resolve_projection_parent(session, command, &drawing, &placement.records)?;
        let mut sources = Vec::with_capacity(parent.sources.len());
        for id in &parent.sources {
            let Some(entity) = drawing.entity(*id) else {
                return Err(invalid(
                    "viewproj.source",
                    format!(
                        "the parent view source entity {} no longer exists; run VIEWUPDATE on \
                         the parent view first",
                        id.0
                    ),
                ));
            };
            if entity.space != SpaceId::Model
                || !crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer)
            {
                return Err(invalid(
                    "viewproj.source",
                    format!(
                        "the parent view source entity {} is no longer a top-model row; run \
                         VIEWUPDATE on the parent view first",
                        id.0
                    ),
                ));
            }
            if let Some((code, reason)) = geometry::source_refusal(entity) {
                return Err(invalid(
                    "viewproj.source",
                    format!("{reason} ({code}); run VIEWUPDATE on the parent view first"),
                ));
            }
            sources.push(*id);
        }
        if sources.is_empty() {
            return Err(invalid(
                "viewproj.source",
                "the parent view has no recorded source entities",
            ));
        }
        let derived = geometry::derive_view_rows(&drawing, &sources, &direction, input.hidden)?;
        let label = format!("VIEWPROJ {direction}");
        self.add_recorded_view(RecordedViewRequest {
            command,
            placement,
            command_name: "VIEWPROJ",
            code_prefix: "viewproj",
            direction: direction.as_str(),
            scale,
            hidden: input.hidden,
            sources: sources.as_slice(),
            parent: Some(parent.visible_layer),
            label: label.as_str(),
            family: RecordedViewFamily::Source,
            derived,
        })
    }

    /// `VIEWUPDATE` (payload-free): rebuild every recorded source view of the
    /// current document from its recorded source entities' current geometry.
    ///
    /// One transaction and one undo step replace the derived rows on each
    /// view's copy layer(s); layers, viewports, labels and the recorded view
    /// layers stay unchanged. A source entity that no longer exists or is no
    /// longer an exact body / drawable curve is skipped with a named
    /// diagnostic; a view with no usable or no drawable source is left
    /// unchanged with a named skip (the command still succeeds). A budget
    /// refusal (`viewbase.budget` / `viewdetail.budget` / `viewsection.budget`
    /// / `drawing.view_hlr_budget`) refuses the whole command before anything
    /// is written — never a truncated subset. Recorded `VIEWDETAIL`/`VIEWSECTION`
    /// views are re-derived from their recorded parent direction, sources and
    /// cut/region parameters (the border circle of a detail view is part of its
    /// derived rows); the paper labels and the parent marker layers stay
    /// untouched. With no recorded view the command is a named no-op report.
    pub(crate) fn view_update(
        &mut self,
        _session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid("viewupdate.payload", "VIEWUPDATE takes no payload"));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let records: Vec<(LayoutId, LayerId, SourceViewRecord)> = self
            .drawing_view_records
            .iter()
            .filter(|((row_document, _, _), _)| *row_document == document_id)
            .map(|((_, layout, layer), record)| (*layout, *layer, record.clone()))
            .collect();
        if records.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "viewupdate.no_views".into(),
                    message: "VIEWUPDATE: this document has no recorded source views (run \
                              VIEWBASE first); nothing was written"
                        .into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut diagnostics: Vec<Diagnostic> = Vec::new();
        let mut inserted: Vec<ObjectId> = Vec::new();
        let mut rebuilt_views = 0usize;
        for (layout_id, layer, record) in &records {
            if !layout::record_active(record, &candidate) {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "viewupdate.layer_missing".into(),
                    message: format!(
                        "VIEWUPDATE: view layer {} (layout {}) no longer exists; the recorded \
                         view was skipped",
                        layer.0, layout_id.0
                    ),
                });
                continue;
            }
            let mut usable: Vec<EntityId> = Vec::new();
            for id in &record.sources {
                let Some(entity) = candidate.entity(*id).cloned() else {
                    diagnostics.push(Diagnostic {
                        object: Some(ObjectId(id.0)),
                        code: "viewupdate.source_missing".into(),
                        message: format!(
                            "VIEWUPDATE: source entity {} no longer exists; view layer {} \
                             skips it",
                            id.0, layer.0
                        ),
                    });
                    continue;
                };
                if entity.space != SpaceId::Model
                    || !crate::app_drawing_detail_curves::is_model_source_layer(
                        &candidate,
                        entity.layer,
                    )
                {
                    diagnostics.push(Diagnostic {
                        object: Some(ObjectId(id.0)),
                        code: "viewupdate.source_missing".into(),
                        message: format!(
                            "VIEWUPDATE: source entity {} is no longer a top-model row; view \
                             layer {} skips it",
                            id.0, layer.0
                        ),
                    });
                    continue;
                }
                if let Some((code, reason)) = geometry::source_refusal(&entity) {
                    diagnostics.push(Diagnostic {
                        object: Some(ObjectId(id.0)),
                        code: code.into(),
                        message: format!("VIEWUPDATE: {reason}; view layer {} skips it", layer.0),
                    });
                    continue;
                }
                usable.push(*id);
            }
            usable.sort_by_key(|id| id.0);
            usable.dedup();
            if usable.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "viewupdate.skipped".into(),
                    message: format!(
                        "VIEWUPDATE: view layer {} has no usable source entities; the view was \
                         left unchanged",
                        layer.0
                    ),
                });
                continue;
            }
            let derived = match derived::derive_record_rows(&candidate, &usable, record) {
                Ok(derived) => derived,
                Err(error) if geometry::is_view_empty_error(&error) => {
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "viewupdate.empty".into(),
                        message: format!(
                            "VIEWUPDATE: view layer {} produced no drawable geometry; the view \
                             was left unchanged",
                            layer.0
                        ),
                    });
                    continue;
                }
                Err(error) => return Err(error),
            };
            if derived.visible.is_empty() && derived.hidden.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "viewupdate.empty".into(),
                    message: format!(
                        "VIEWUPDATE: view layer {} produced no drawable geometry; the view was \
                         left unchanged",
                        layer.0
                    ),
                });
                continue;
            }
            if derived.visible.len() + derived.hidden.len() > geometry::MAX_VIEW_ROWS {
                return Err(geometry::row_budget_error_named(
                    derived::view_kind_budget_code(record),
                    derived.visible.len(),
                    derived.hidden.len(),
                ));
            }
            let hidden_layer = if record.hidden {
                record.hidden_layer
            } else {
                None
            };
            let new_entities = geometry::build_view_entities(
                &mut candidate,
                record.visible_layer,
                hidden_layer,
                &derived,
            );
            let mut old_entities: Vec<DbEntity> = candidate
                .entities()
                .filter(|entity| {
                    entity.layer == record.visible_layer || hidden_layer == Some(entity.layer)
                })
                .cloned()
                .collect();
            old_entities.sort_by_key(|entity| entity.id.0);
            for entity in &old_entities {
                changes.push((entity.id, None));
                patches.push(drawing_patch(entity.id, Some(entity.clone()), None));
            }
            for entity in &new_entities {
                changes.push((entity.id, Some(entity.clone())));
                patches.push(drawing_patch(entity.id, None, Some(entity.clone())));
                inserted.push(ObjectId(entity.id.0));
            }
            rebuilt_views += 1;
            let hidden_note = if record.hidden {
                format!(" + {} hidden rows", derived.hidden.len())
            } else {
                String::new()
            };
            diagnostics.push(Diagnostic {
                object: None,
                code: "viewupdate.updated".into(),
                message: format!(
                    "VIEWUPDATE: rebuilt view layer {} ({}{}) from {} source entity(ies): {} \
                     visible rows{}; the layer, viewport and label were left unchanged",
                    layer.0,
                    record.direction,
                    if record.hidden { " HIDDEN" } else { "" },
                    usable.len(),
                    derived.visible.len(),
                    hidden_note
                ),
            });
        }
        if changes.is_empty() {
            if diagnostics.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "viewupdate.skipped".into(),
                    message: "VIEWUPDATE: no recorded view could be rebuilt; nothing was written"
                        .into(),
                });
            }
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }
        let change_set = candidate.apply_drawing_changes("viewupdate", transaction, changes)?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "viewupdate".into(),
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
        diagnostics.insert(
            0,
            Diagnostic {
                object: None,
                code: "viewupdate.rebuilt".into(),
                message: format!(
                    "VIEWUPDATE: rebuilt {rebuilt_views} recorded view(s) from their current \
                     source geometry; viewports, layers and labels were left unchanged"
                ),
            },
        );
        Ok(CommandOutcome {
            objects: inserted,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
