// file-size-exempt: module declaration list; moving mod declarations changes module path resolution
//! Drawing/edit command contract tests (spec F-EDIT, `docs/drawing-edit.md` §2/§3).

use super::*;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
use cad_db::{BlockDefinition, DbEntity, DbObject, DynamicBlockState, DynamicBlockVisibility};

fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}

/// A drawing with layer 0, plus a block (one line child) and an INSERT.
fn drawing_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(0),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(ent(
        100,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(ent(
        2,
        SemanticGeometry::Arc {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep: 1.0,
        },
        2,
    ))
    .unwrap();
    b.insert_entity(ent(
        3,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: Transform3::translation(p3(5.0, 5.0, 0.0)),
            attributes: Vec::new(),
        },
        3,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([1u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn single_line_app(attributes: Option<cad_db::EntityRenderAttributes>) -> Application {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    ))
    .unwrap();
    if let Some(attributes) = attributes {
        b.set_entity_render_attributes(EntityId(1), attributes)
            .unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([3u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    app
}

fn non_default_attributes() -> cad_db::EntityRenderAttributes {
    use cad_db::{
        EntityColor, EntityLineType, EntityLineWeight, EntityRenderAttributes, EntityTransparency,
        LinetypePattern,
    };
    EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(0.5),
        color: EntityColor::Explicit([10, 20, 30]),
        lineweight: EntityLineWeight::Explicit(0.7),
        linetype: EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale: 2.0,
        },
        geometry_source: cad_domain::GeometrySource::Analytic,
        annotative: Default::default(),
        soften: None,
        construction: false,
        // The entity linetype scale lives beside the variant (2026-10-26); this
        // fixture pins an explicit linetype whose own variant already carries the
        // 2.0 factor, so the attribute-level scale stays the identity.
        linetype_scale: 1.0,
    }
}

/// One target line (0,0)->(10,0) on layer 0 plus a boundary entity.
fn line_and_boundary_app(
    boundary: DbEntity,
    attributes: Option<cad_db::EntityRenderAttributes>,
) -> Application {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    ))
    .unwrap();
    if let Some(attributes) = attributes {
        b.set_entity_render_attributes(EntityId(1), attributes)
            .unwrap();
    }
    b.insert_entity(boundary).unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([4u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    app
}

/// A supported line (id 1) plus an unsupported Opaque entity (id 2).
fn line_and_opaque_app() -> Application {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        2,
        SemanticGeometry::Opaque {
            type_key: "ACAD_PROXY_ENTITY".into(),
            version: 1,
            payload: vec![1, 2, 3],
        },
        1,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([6u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    app
}

mod align;
mod align3d;
mod annot_batch;
mod arc_2point;
mod arc_extend;
mod array;
mod array_router;
mod arraypath;
mod arraypath_positions;
mod circle_sides;
mod groups;
mod move_array;
mod scale_axes;
mod sketch_chamfer;
mod sketch_fillet;
// Two-line corners without a shared endpoint (extension corners, `parallel`,
// `crossing`).
mod fillet_general;
mod slot;
// The dynamic PSet property write path (`bim.pset.{set}.{prop}`).
mod bim_properties;
mod bimtable;
mod block_define;
mod block_undo;
mod bom;
mod bom_rollup_columns;
mod bom_rollup_conflict_diagnostic;
mod bom_rollup_conflict_reason;
mod boundary;
mod break_curve;
mod chamfer_fillet;
mod detail;
mod detail_arc_inside;
mod detail_body_edges;
mod detail_curves;
mod detail_ellipse;
mod detail_ellipse_rotated;
mod detail_ellipse_source;
mod detail_exact_curves;
mod detail_letters;
mod detail_poly;
mod detail_projected_curves;
mod detail_rect;
mod detail_scale;
mod detail_source_filter;
mod detail_spline_source;
mod drawnote_angle;
mod drawnote_border_style;
mod drawnote_justify;
mod drawnote_padding;
mod make_unique;
mod multisheet;
// Automatic title-block page numbers (`SHEET i/N`) across sheet commands.
mod note;
// `CENTERLINE` angle bisector for two non-parallel LINEs (model/paper/copy).
mod centerline_angle;
mod centermark_slot;
mod paper_center_copy;
mod paper_center_mark_line;
mod section;
// `SECTIONVIEW` beside a projected side view: three viewports sharing the
// right column (existing side view right-top, section right-bottom).
mod section_beside_view;
// `SECTIONVIEW ... ANGLE <deg>`: selectable hatch direction.
mod section_hatch_angle;
// `SECTIONVIEW ... SCALE <factor>`: selectable hatch spacing scale.
mod section_hatch_scale;
// `SECTIONVIEW` hatch cap: `drawing.section_hatch_truncated` when 40 lines are exceeded.
mod section_hatch_cap;
// `SECTIONVIEW ... PATTERN ANSI31|ANSI32|ANSI37`: hatch pattern families.
mod section_patterns;
// `SECTIONVIEW ... PATTERN ANSI32`: dashed steel hatch (dash=step, gap=step/2).
mod section_ansi32_dash;
// `SECTIONVIEW` hatch cap when family 1 itself reaches 40 candidate lines.
mod section_cap_family1;
// `SECTIONVIEW` letters: document-wide A-Z labels (`SECTION A-A`, `SECTION B-B`).
mod section_letters;
// `SECTIONVIEW ... VIEWSCALE <factor>`: optional section view scale.
mod section_view_scale;
// View-letter scope: only viewport-owned `DETAIL_`/`SECTION_` copy layers
// consume the next label letter; same-prefix user layers never do.
mod view_letter_scope;
// `SHEETFORMAT <A4|A3|A2|A1|A0>`: migrate the active sheet's paper format.
mod sheet_format;
// `SHEETFORMAT`/`MAKEDRAWING`/`NEWSHEET`: ANSI_A..ANSI_E paper formats.
mod sheet_format_ansi;
// `current_sheet_format`/`SHEETFORMAT` on a sheet with an incomplete border.
mod sheet_format_partial;
// `SHEETFORMAT` clearing every standard template frame and stale anchor text.
mod sheet_format_overlap;
// `SHEETFORMAT <current format>`: clean-only unchanged; same-format cleaning.
mod sheet_format_clean;
// `SHEETFORMAT` title rule: stale standard-anchor text and absent-source fallback.
mod sheet_format_clean_titles;
// `SHEETFORMAT <format> ALL`: migrate every drawing layout in one transaction.
mod sheet_format_all;
// `SHEETFORMAT <format> ALL`: single-token, active-space and layout-free boundaries.
mod sheet_format_all_context;
mod sheet_list_format;
mod sheet_numbers;
// `sheet_size`: paper size from any available sheet-border edge.
mod balloon_leader;
mod balloon_none_underline;
mod balloon_shape;
mod balloon_size;
mod balloon_square_circle;
mod balloon_square_split;
mod balloon_stack;
mod datum_leader;
mod geomtol_leader;
mod holecallout_leader;
mod matlist_texture;
mod sheet_size_borders;
mod surfacefinish_leader;
mod symbols;
mod weldcutlist;
mod weldment;
// ADR-0043: the `PARAM` command and the `param.<name>` value write.
mod param;
mod param_value;
// ADR-0036 P2.0: the real one-pick `CHAMFEREDGE` command.
mod chamfer_edge;
// ADR-0036 P2.1c-2: the real one-pick `FILLETEDGE` round.
mod circle_options;
mod clipboard;
mod concept_shapes;
mod construction_line;
mod coordinate_dimensions;
mod create_color;
mod create_draw_order;
mod create_polyline;
mod create_trim;
mod create_trim_undo;
mod dimension;
mod dimension_angular_ordinate;
mod dimension_arc_jog;
mod dimension_assoc;
mod dimension_assoc_commands;
mod dimension_assoc_sysvar;
mod dimension_break_sources;
mod dimension_chain;
mod dimension_edit;
mod dimension_edit_override;
mod dimension_extra;
mod dimension_jog_break;
mod dimension_qdim;
mod dimension_radial;
mod dimension_reassoc;
mod dimension_space;
mod divide;
mod draw2_batch;
// MEASURE (the interval drawing command) reuses DIVIDE's curve helpers.
mod draw2_donut;
mod drawing_sheet;
// Title-block project name and author fields: PROJECTINFO defaults and
// `DRAWTITLE PROJECT|AUTHOR`.
mod drawing_title_project;
// Project number, client and issue date title-block fields: cell anchors and
// `PROJECTINFO` defaults.
mod drawing_title_more;
// Paper-space observation: creating/switching to/fitting a sheet from a 3D
// observation lands in the 2D paper plan.
mod paper_view;
// The sheet-format view region: viewports, projections, sections and details.
mod ellipse;
mod explode;
mod explode_assembly;
mod extrim;
mod extrude_profile;
mod fillet_edge;
// Round 61: multi-edge `CHAMFEREDGE` / `FILLETEDGE` command contracts.
mod follow_me;
mod measure;
mod press_pull;
mod sheet_view_region;
mod solid_edge_multi;
// DRAWVIEW exact CIRCLE/ARC projection copies (edge-on lines, paper circles,
// tilted ellipses).
mod view_curves;
mod view_curves_helpers;
mod viewbase;
mod viewbase_helpers;
mod viewbase_proj;
mod viewbase_update;
mod viewdetail;
mod viewdetail_viewsection;
mod viewdetail_viewsection_helpers;
mod viewsection;
// DRAWVIEW exact ELLIPSE source projection (ellipses, circular images,
// edge-on lines and partial elliptical arcs) plus mixed source order/keys.
mod view_ellipse_source;
// DRAWVIEW exact SPLINE source projection via NURBS affine invariance
// (rotated and z-flattened control points, degree/knots/weights/closed kept).
mod view_spline_source;
// DRAWVIEW source filter: earlier VIEW_/SECTION_/DETAIL_/DETAILMARK_/CUTMARK_
// copies are never projected again into a new view.
mod view_source_filter;
// DRAWVIEW ISO: the isometric rotation (paper x = (-x + y)/√2, paper y =
// (-x - y + 2z)/√6, depth (x + y + z)/√3), its VIEW_TOP/VIEW_ISO copies,
// second right-band viewport, SCALE factor and exact conic/body projection.
mod view_iso;
// DRAWVIEW DIMETRIC/TRIMETRIC: the other two axonometric sight vectors
// ((1,1,0.5) two equal axes; (1,0.75,0.5) three different axes), their
// VIEW_TOP/VIEW_DIMETRIC/VIEW_TRIMETRIC copies, second viewport and exact
// conic/body projection.
mod view_dimetric_trimetric;
// DRAWVIEW ROTATE: the requested projected copy spins in the paper plane about
// its pre-rotation bounds centre, the top copy stays fixed, the right viewport
// re-fits the rotated bounds, SCALE still scales only the right viewport and
// STANDARD refuses ROTATE by `drawing.view_rotate`.
mod view_rotate;
// DRAWVIEW multi-view: extra different-direction side views append their own
// `VIEW_<direction>` layer and viewport (top + up to 4 side views), re-fit the
// deterministic 5-band layout, keep each viewport's sole unfrozen copy layer,
// keep ROTATE/SCALE and DRAWMODELITEMS/DRAWSMARTDIM selection per view, and
// refuse repeats/standards by their old names.
mod drawview_multiple;
// DRAWVIEW five-projected-view sheet: the three-band right column for top + 4
// side views, the new `drawing.view_limit` wording for a fifth side view,
// ROTATE/SCALE on the fourth side view, and the unchanged 2/3/4-view bands.
mod drawview_five;
// DRAWVIEW ... HIDDEN: the static visible + hidden-line copy layers from the
// MAKE2D HLR pass, their paired viewport overrides, budgets, refusals and
// persistence.
mod view_hidden;
// DRAWVIEW ISO/DIMETRIC/TRIMETRIC ... HIDDEN: ViewAxes takes the
// projection_rotation u/v/depth rows; paired layers, DASHED, scale/rotate,
// append/bands/limits, selection, budgets, undo/redo and snapshot reuse the
// orthographic HIDDEN flow.
mod hidden_axonometric;
// DRAWVIEW ... HIDDEN: the hidden layer's DASHED linetype row is reused
// case-insensitively or created once in the same transaction/undo step.
mod hidden_view_linetype;
// `DRAWVIEW ... HIDDEN` pair selection: DRAWMODELITEMS/DRAWSMARTDIM/
// CENTERMARK/CENTERLINE resolve either paired copy layer (or a selection
// spanning the pair) to the one owning viewport; other double-layer states
// keep the old refusals.
mod hidden_view_selection;
// DRAWMODELITEMS with a multi-entity selection spanning both layers of one
// HIDDEN pair maps to that pair's viewport; cross-view/mixed selections keep
// the historical first-view fallback.
mod hidden_view_pair_model_items;
// DRAWVIEW ... HIDDEN ROTATE: both paired layers spin about their combined
// pre-rotation bounds centre, the side viewport re-fits both layers, and the
// visible-layer keyed record drives DRAWMODELITEMS for either layer.
mod hidden_view_rotation;
// Rotation-record lifecycle: combined-bounds helper contract, stale-record
// clearing on unrotated redraw, and snapshot/reinstall of the pair.
mod hidden_view_rotation_records;
mod hidden_view_selection_helpers;
// DRAWVIEW exact Body3d sources: deduplicated exact B-rep edges (Line/Circle/
// Arc) projected as LINE/CIRCLE/ARC copies; Unavailable bodies and Unsupported
// edges are skipped (no display-edge fallback, no hidden-line removal).
mod view_body_curves;
mod view_body_edges;
mod view_body_edges_helpers;
// DRAWVIEW/DETAILVIEW diagnostics for unavailable bodies and skipped exact
// B-rep edges (once per command, including STANDARD; no display fallback).
mod view_body_diagnostics;
// The imported-content (picture-branch DIMENSION / spline-path MULTILEADER)
// decomposition tests, split out of `explode` so both files stay inside the
// code-size limit.
mod explode_imported;
mod explode_insert;
mod explode_self_reference;
mod fillet_curves;
mod fillet_sharp_corner;
mod fillet_spline;
mod gradient;
mod grip;
mod grip_fixture;
mod hatch;
mod hatch_assoc;
mod hatch_edit;
mod hatch_edit_association;
mod hatch_edit_boundaries;
mod hatch_edit_origin;
mod hatch_edit_paper;
mod hatch_edit_pattern;
mod hatch_edit_pattern_file;
mod hatch_gap_followup;
mod hatch_gap_tolerance;
mod hatch_gradient;
mod hatch_internal_point;
mod hatch_pattern_name;
mod hatch_pick;
mod hatch_pick_options;
mod hatch_predefined;
mod hatch_rebind;
mod hatch_rebind_parametric;
mod hatch_set_origin;
mod hatch_stitch;
mod hatch_supported;
mod hatch_utilities;
mod image;
mod image_adjust;
mod image_attach_layout;
mod selection_phase;
mod xclip;
// The generic boundary commands over the image/block clip models.
mod clip;
// The polygonal IMAGECLIP mode (world-space boundary → pixel-space N-gon).
mod image_clip_polygon;
mod insert_block;
mod join;
mod layer_undo;
mod layout_merge_numbers;
mod layout_undo;
mod lengthen;
mod match_prop;
mod mirror_curves;
mod mleader_create;
// The text angle type (`174`/`175`), the `STYLE` selector and content-less
// creation, split out of `mleader_create` so both files stay inside the
// code-size limit.
mod mleader_options;
// Block and tolerance content kinds (`172 = 1` / `172 = 3`), split out of
// `mleader_create` for the code-size limit.
mod mleader_content;
// `QLEADER`/`LEADER` content + arrow/max-point options, split out of
// `mleader_content` for the code-size limit.
mod qleader_content;
// The 2026-11-12 SHAPE/MINSERT/ADDSELECTED contracts.
mod addselected;
mod minsert;
mod mirror3d;
mod modify_batch;
mod modify_extra;
mod rotate3d;
// Extended BREAKATPOINT curve kinds (2026-11-24 strict lane): CIRCLE, ELLIPSE,
// open SPLINE and closed LWPOLYLINE, plus the remaining named refusals.
mod break_at_point_extra;
mod shape;
// OVERKILL (Delete Duplicate Objects) contract tests.
mod mtext;
mod multileader;
mod offset;
mod offset_arc;
mod offset_gap;
mod offset_polyline;
mod offset_polyline_bulge;
mod overkill;
mod paste_block;
mod point;
mod polygon;
mod polygon_circumscribed;
mod polyline_fillet;
mod properties;
mod rectangle;
mod reports;
mod scale_text;
mod selection_reconcile;
// ADR-0036 phase C3a: MASSPROP for exact 3D solid bodies (fake modeler).
mod massprop_solid;
// `DATUMPLANE`: named world-parallel reference planes.
mod architecture;
// `CEILING`, `STAIR`, `RAMP`, `FOOTING`, MEP runs, `BIMAREA`/`BIMSPACE`.
mod bim_expansion;
// Round-1 BIM commands: railing, truss, foundations, rebar, equipment,
// fittings, tag and symbol.
mod bim_r1_equipment;
mod bim_r1_equipment_lifecycle;
mod bim_r1_fitting;
mod bim_r1_fitting_pipe;
mod bim_r1_foundation;
mod bim_r1_foundation_pile;
mod bim_r1_railing;
mod bim_r1_railing_truss;
mod bim_r1_rebar;
mod bim_r1_rebar_set;
mod bim_r1_tag;
// Round-2 BIM commands: callout/duplicate view, toposurface/building pad,
// zones/mass, material tag and color-fill legend.
mod bim_r2_legend;
// `COLORFILLLEGEND` tests, split out of `bim_r2_legend` for the code-size limit.
mod bim_r2_legend_color;
mod bim_r2_site;
mod bim_r2_views;
// `DUPLICATEVIEW` tests, split out of `bim_r2_views` for the code-size limit.
mod bim_r2_views_duplicate;
mod bim_r2_zone;
// `MASSINSITU` tests, split out of `bim_r2_zone` for the code-size limit.
mod bim_r2_zone_mass;
mod bim_r3_steel;
mod bim_r3_systems;
mod bim_r4_material;
// `BEAM` / `BRACE` / `COLUMN`: exact rectangular members and profile columns.
mod datum_plane;
mod elevation_view;
mod framing;
// `SECTIONPROPS`: read-only section properties of closed planar profiles.
mod section_props;
// The HATCH-/spline-bounded `SECTIONPROPS` cases, split out for the code-size limit.
mod section_props_hatch_spline;
// `INTERFERENCECHECK`: read-only AABB screening plus exact B-Rep intersection volume.
mod interfere_slice;
// SLICE Object/Surface cutting planes (Round 61).
mod interference;
mod slice_object_surface;
// `INTERFERENCECHECK` multi-body contracts: pairwise screening, exact pair budget.
mod interference_multi;
// `INTERFERENCECHECK [IGNOREHIDDEN]`: hidden layer / session-hidden filtering.
mod interference_ignore_hidden;
// `DRAFTCHECK`: read-only draft analysis of one exact body.
mod draft_check;
// `FLATSHOT`: selected 3D bodies/meshes flattened into one static 2D block.
mod flatshot;
// Round 63 `FLATSHOT` options (REPLACE/EXPORT) and exact projected curves.
mod flatshot_options;
mod flatshot_options_helpers;
// `THICKEN`: one planar sheet body offset into a closed solid.
mod thicken;
// The simple vertical HOLE feature (fake-modeler contract).
mod hole;
// The fake HOLE modeler shared by the hole contract tests (kept out of `hole.rs`
// so that file stays inside the 1000-line ceiling while its payload literals
// name the additive `thread_nominal` field).
mod hole_fake_modeler;
// `HOLE POINT`: the hole centre comes from one selected sketch point.
mod hole_point;
// `HOLE POINT` point-z top plane: a strictly inside point z becomes the hole top.
mod hole_point_z;
// `HOLE FACE`: the hole centre and cut direction come from one selected planar face.
mod hole_face;
// `HOLE FACE` with CBORE/CSINK: the optional feature pair on a face-normal hole.
mod hole_face_features;
// `HOLE FACE` area centroid and face-region containment (hole circle fit).
mod hole_face_region;
// `HOLE FACE` ring-topology validation (`hole.face_loops`).
mod hole_face_loops;
// `HOLE FACE` per-ring simplicity validation (`hole.face_loops`).
mod hole_face_selfintersect;
// `HOLE FACE` exact Line/Circle/Arc area and centroid (Green's theorem).
mod hole_face_exact;
// `HOLE FACE` exact point-to-curve hole-circle fit distance (Line/Circle/Arc).
mod hole_face_fit;
// `HOLE FACE` exact point-in-loop hole-centre material membership (Line/Circle/Arc).
mod hole_face_inside;
// `HOLE FACE` exact cross-ring Line/Circle/Arc intersection (sampled fallback).
mod hole_face_cross;
// `HOLE FACE` exact single-ring simplicity and inner-loop nesting (sampled fallback).
mod hole_face_topology;
// `HOLE ... THREAD <nominal>`: cosmetic thread decoration as a construction circle.
mod hole_thread;
// `HOLE ... THREAD M3|...|M20`: standard metric coarse thread table and tap-drill check.
mod hole_thread_standard;
// `HOLE ... THREAD M6x0.75|...|M20x1.5`: standard metric fine thread table and tap-drill check.
mod hole_thread_fine;
// `HOLE ... THREAD <standard>`: the r184/r201 extended standard table (26 metric + 23 inch).
mod hole_thread_standard_more;
// `HOLE ... THREAD #4-40|#6-32|#8-32|#10-24|#10-32`: numbered unified inch sizes.
mod hole_thread_sharp;
// `HOLE ... THREAD M<major>x<pitch>`: custom metric threads (tap drill = major - pitch).
mod hole_thread_custom;
// `HOLE ... THREAD Tr<major>x<pitch>`: custom trapezoidal threads (tap drill = major - pitch).
mod hole_thread_trapezoidal;
// `HOLE ... THREAD G1/8|...|G2`: BSPP parallel pipe threads (tap drill table).
mod hole_thread_pipe;
// `HOLE ... THREAD R1/8|...|R2`: BSPT taper pipe threads (tap drill table).
mod hole_thread_bspt;
// `HOLE ... THREAD NPT1/8|...|NPT2`: NPT taper pipe threads (tap drill table).
mod hole_thread_npt;
// `LOFT`: two parallel closed profiles joined into an exact solid.
mod loft;
mod loft_closed;
// `REVOLVE`: world-axis or selected construction-line axis (fake-modeler contract).
mod revolve;
// `REVOLVE` base feature-history rebuild: FEATUREEDIT angle, suppress/delete/
// reorder/rollback replay the recorded inputs and downstream cut/shell rows.
mod revolve_base_rebuild;
// `LOFT` base feature-history rebuild: the applied row records `loft_closed`,
// suppress/delete/reorder/rollback replay the recorded whole-entity profiles
// and downstream cut/shell rows; FEATUREEDIT edits LOFT CLOSED/OPEN and the
// historical numeric form still refuses a loft row.
mod feature_loft_rebuild;
// `SWEEP` base feature-history rebuild: the applied row records the twist
// settings (`sweep_twist`/`sweep_twist_law`), suppress/delete/reorder/rollback
// replay the recorded profile/path/guide inputs and downstream cut/shell rows,
// and FEATUREEDIT edits SWEEP TWIST/LAW while the historical numeric form
// still refuses a sweep row.
mod feature_sweep_rebuild;
// `FEATUREEDIT` non-numeric modes: LOFT CLOSED|OPEN and SWEEP TWIST/LAW edit
// the base row and replay the chain; legacy rows are completed, invalid values
// and wrong row types write nothing.
mod feature_edit_loft_sweep;
// `SWEEP`: single and multi-segment straight paths.
mod sweep;
// `DRAWMODELITEMS`: derived drawing dimensions from visible model lines.
mod model_items;
// `DRAWMODELITEMS`: derived dimensions from visible model CIRCLE/ARC/ELLIPSE
// geometry, mixed models, dedup and the shared item cap.
mod model_items_curves;
// `DRAWMODELITEMS`: top-model source-layer filtering (copy layers) and the
// on-sheet check for generated curve dimension paper entities.
mod model_items_filter;
// `DRAWMODELITEMS`/`DRAWSMARTDIM` after `DRAWVIEW`: the top viewport's
// display-only layer freeze no longer hides model sources.
mod model_items_after_view;
// `DRAWMODELITEMS`: selecting a projected-view copy layer (`VIEW_*`) projects
// the model items through that view's viewport; other selections fall back to
// the first supported view.
mod model_items_view;
// `DRAWMODELITEMS`: a selected `VIEW_<direction>` layer also rotates model
// points, normals and axes by the `DRAWVIEW` projection rotation before the
// viewport mapping; model measurements stay true 3D values.
mod model_items_projection;
// `DRAWMODELITEMS`: selecting a `DETAIL_*`/`SECTION_*` copy layer projects
// model items through that view's viewport with the identity (model XY) frame.
mod model_items_copy_views;
// `DRAWMODELITEMS`: selecting a `VIEW_<direction>` copy layer created with
// `DRAWVIEW ... ROTATE <deg>` replays the session-recorded extra paper-plane
// rotation before the viewport mapping; unrotated/`ROTATE 0` views record
// nothing and a redraw without rotation clears any stale record.
mod model_items_rotated;
mod model_items_rotated_persist;
// `DRAWMODELITEMS`: tilted CIRCLE/ARC rows are dimensioned at their projected
// ellipse/elliptical-arc positions (true model diameter/radius); facing curves
// keep the circular path and edge-on curves are still skipped.
mod model_items_tilted_curves;
// `DRAWMODELITEMS`: a full tilted model ELLIPSE is dimensioned at its
// projected ellipse's SVD major axis while the text keeps the true model
// major diameter; facing ellipses keep the old path and partial/edge-on/
// degenerate ellipses are skipped.
mod model_items_tilted_ellipse;
// `DRAWSMARTDIM`: an auto-typed dimension on the selected model line.
mod smart_dim;
// `DRAWSMARTDIM`: the two-line acute angle dimension (arc + text).
mod smart_dim_angle;
// `DRAWSMARTDIM`: the full-ellipse major-axis diameter dimension.
mod smart_dim_ellipse;
// `DRAWSMARTDIM`: a full tilted model ELLIPSE is dimensioned at its projected
// ellipse's SVD major axis while the text keeps the true model major diameter;
// facing ellipses keep the old path and edge-on/degenerate/partial ones are
// refused with zero writes.
mod smart_dim_tilted_ellipse;
// `DRAWSMARTDIM`: the two-line distance dimension (parallel model LINEs).
mod smart_dim_parallel;
// `DRAWSMARTDIM`: a selected drawing-copy geometry row (`VIEW_*`/`SECTION_*`/
// `DETAIL_*`) is dimensioned through the viewport that displays that copy
// layer, measured from the copy's displayed geometry.
mod smart_dim_copy;
// `DRAWSMARTDIM`: two copy LINEs on the same displayed copy layer take the
// angle/parallel-distance path through that layer's viewport; mixed
// model/copy pairs and copies from different layers are refused.
mod smart_dim_copy_angle;
// ADR-0036 phase C1: the seven primitive create commands (fake modeler).
mod mesh_edit;
mod mesh_solids;
mod shell;
// The selected shell opening face is recorded on the applied shell row and
// replayed by every rebuild path instead of defaulting to +Z.
mod shell_opening_history;
mod solids;
// ADR-0036 phase C2: the three boolean commands (validation + job start).
mod solids_bool;
mod spline;
mod stretch;
mod stretch_curves;
mod stretch_hatch;
mod stretch_insert;
// `XEDGES`: the stored display-edge extraction (one transaction / one undo).
mod xedges;
// The move-only 2D kinds (HATCH / IMAGE / MASK / TABLE / ELLIPSE), split out of
// `stretch` so both files stay inside the code-size limit.
mod stretch_kinds;
mod stretch_polygon;
mod table;
mod table_appearance;
// The current table cell: the 1-based address a click on a table resolves to.
mod table_cell;
mod table_edit;
mod table_format_lock;
mod table_grid;
mod table_ops;
mod text;
mod text_batch;
mod text_edit;
mod text_front;
mod transform;
mod trim_extend_curves;
// The HATCH target: the boundary loop through the shared polyline planner, the
// straight-edge re-closure and its named refusals.
mod trim_hatch;
// The ELLIPSE targets and the named target-kind refusals, split out of
// `trim_extend_curves` so both files stay inside the code-size limit.
mod bim_r10_family_type_edit;
mod bim_r10_opening_free;
mod bim_r10_opening_profile;
mod bim_r11_legend;
mod bim_r11_opening_profile_slab;
mod bim_r11_schedule;
mod bim_r12_family_geom;
mod bim_r12_viewtemplates;
mod bim_r14_datum_points;
mod bim_r14_design_options;
mod bim_r14_scope_box;
mod bim_r15_annotation_lines;
mod bim_r15_keynote;
mod bim_r15_view_filters;
mod bim_r16_global_parameters;
mod bim_r16_room_tag;
mod bim_r16_scope_crop;
mod bim_r16_section_box;
mod bim_r17_keynote_leader;
mod bim_r17_spot_elevation;
mod bim_r17_view_filter_params;
mod bim_r18_keynote_lib;
mod bim_r18_set_type;
mod bim_r18_spot_coordinate;
mod bim_r19_detail_level;
mod bim_r20_area_tag;
mod bim_r20_view_template_detail;
mod bim_r21_schedule_refresh;
mod bim_r22_legend_refresh;
mod bim_r22_view_template_filters;
mod bim_r23_family_type_manage;
mod bim_r25_project_info;
mod bim_r26_assembly;
mod bim_r27_assembly_manage;
mod bim_r28_assembly_rename;
mod bim_r31_mullion;
mod bim_r36_mullion_horizontal;
mod bim_r38_project_title_sync;
mod bim_r38_project_title_sync_undo;
mod bim_r45_curtain_grid;
mod bim_r47_curtain_panel;
mod bim_r48_curtain_grid_positions;
mod bim_r50_curtain_grid_material;
mod bim_r52_assembly_view;
mod bim_r5_precast_a;
mod bim_r5_precast_b;
mod bim_r5_sitesplit;
mod bim_r6_byface;
mod bim_r6_cover;
mod bim_r6_workplane;
mod bim_r7_curtain;
mod bim_r7_loadfamily;
mod bim_r7_phasing;
mod bim_r7_steelcut;
mod bim_r8_colorscheme;
mod bim_r8_connection;
mod bim_r8_copymonitor;
mod bim_r8_steelauto;
mod bim_r8_steelcut;
mod bim_r9_link_ifc;
mod bim_r9_link_revit;
mod bim_r9_worksharing;
mod convtomesh;
mod trim_spline_boundary;
mod trim_spline_extend;
mod trim_spline_target;
mod trim_targets;
mod wipeout;
