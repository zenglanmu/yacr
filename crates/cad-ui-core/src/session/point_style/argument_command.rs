#![allow(unused_imports, unused_macros)]
// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::*;

impl CadSession {
    /// Dispatch one typed `SELECTOR <argument>` line to its own command path.
    ///
    /// The splitter ([`super::super::typed_command_argument`]) has already admitted the
    /// base selector and kept the argument text verbatim, so this is the single
    /// place that decides which path an argument-taking selector takes. An
    /// unlisted selector keeps the `ZOOM` path, which is the only remaining
    /// argument-taking selector by contract (`ARGUMENT_SELECTORS`).
    pub(crate) fn argument_command(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match selector {
            SNAPUNIT_SELECTOR => self.snap_unit_argument(argument, text),
            PDMODE_SELECTOR | PDSIZE_SELECTOR => {
                self.point_style_argument(selector, argument, text)
            }
            // `SPACE <argument>`: a tab click is one ordinary typed line, not a
            // new IPC. Bare `SPACE` never reaches here (it keeps the name-only
            // payload refusal).
            SPACE_SELECTOR => self.space_argument(argument),
            // `TORIENT <angle>` / `TCASE <mode>` (2026-11-07): the selection is
            // still the input; only the rotation/mode rides the payload.
            TORIENT_SELECTOR | TCASE_SELECTOR => {
                self.text_command_argument(selector, argument, text)
            }
            // `PEDIT <option>` (2026-11-07): the one selected polyline is the
            // input; the option travels in the payload.
            PEDIT_SELECTOR => self.pedit_argument(argument, text),
            // The interactive modify option lines (2026-11-09): JOIN's modes,
            // the OFFSET/MIRROR stored options, and the CHAMFER/FILLET stored
            // modes plus their polyline forms.
            JOIN_SELECTOR | OFFSET_SELECTOR | MIRROR_SELECTOR | CHAMFER_SELECTOR
            | FILLET_SELECTOR => self.modify_argument(selector, argument, text),
            // `EXPLODE MODE 0|1`: the typed `EXPLMODE` session switch. A bare
            // `EXPLODE` stays the direct payload-free command.
            EXPLODE_SELECTOR => self.explode_argument(argument, text),
            // `HATCHEDIT <option>` (2026-11-07): the one selected hatch is the
            // input; the typed option travels in the payload.
            HATCHEDIT_SELECTOR => self.hatchedit_argument(argument, text),
            // `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>` (Round 63):
            // the typed option lines of the flatten command. The session owns
            // the grammar and the host named-file write; `cad-app` owns the
            // projection and the bounded DXF bytes.
            super::super::commands::FLATSHOT_SELECTOR => self.flatshot_argument(argument, text),
            // `HATCH PATTERN|PATTERNFILE …` / `-HATCH …`: the selection is the
            // boundary and the typed pattern name travels in the payload (the
            // `hatchPattern` channel is a closed numeric index).
            super::super::HATCH_SELECTOR | super::super::DASH_HATCH_SELECTOR => {
                self.hatch_argument(selector, argument, text)
            }
            // `ARRAY RECT|POLAR …` / `-ARRAY …` / `ARRAYCLASSIC …`: the typed
            // numbers write the session array channel and the ordinary
            // `ArrayRect`/`ArrayPolar` payload runs the existing planner.
            super::super::commands::ARRAY_SELECTOR
            | super::super::commands::DASH_ARRAY_SELECTOR
            | super::super::commands::ARRAYCLASSIC_SELECTOR => {
                self.array_argument(selector, argument, text)
            }
            // `MEASUREGEOM <option>` routes to the existing measurement tools
            // (`DISTANCE`/`ANGLE`/`AREA`/`POLYLINE`) or the report-only `RADIUS`
            // (and the explicit `VOLUME` refusal). It is not a second engine.
            super::super::commands::MEASUREGEOM_SELECTOR => {
                self.measuregeom_argument(argument, text)
            }
            // `MEASURE <distance>`: the drawing command's interval form. The
            // selection is the object and the typed length rides the payload; a
            // value outside the grammar is refused before IPC.
            super::super::commands::MEASURE_SELECTOR => self.measure_argument(argument, text),
            // `PYRAMID …`: the typed regular n-gon base construction of the one
            // 3D primitive that has a real argument grammar.
            super::super::commands::PYRAMID_SELECTOR => self.pyramid_argument(argument, text),
            // The 2026-11-07 2D text batch: `<H> <V>` / factor / edge / run /
            // shape ride the payload; the selection is still the input.
            JUSTIFYTEXT_SELECTOR | TSCALE_SELECTOR | TEXTALIGN_SELECTOR | TCOUNT_SELECTOR
            | TCIRCLE_SELECTOR => self.text_batch_argument(selector, argument, text),
            // The 2026-11-07 layer batch argument forms.
            super::super::commands::LAYERSTATE_SELECTOR => {
                self.layer_state_argument(argument, text)
            }
            // `LAYERSTATESAVE [<name>|?]`: the dialog's command-line form, routed
            // to the same session layer-state store (no second write path).
            super::super::commands::LAYERSTATESAVE_SELECTOR => {
                self.layerstatesave_argument(argument, text)
            }
            super::super::commands::LAYWALK_SELECTOR => self.layer_walk_argument(argument, text),
            super::super::commands::LTSCALE_SELECTOR => {
                self.linetype_scale_argument(argument, text)
            }
            super::super::commands::LAYERPMODE_SELECTOR => {
                self.layer_pmode_argument(argument, text)
            }
            // `LAYFRZ VP [<index>,...]`: the per-viewport freeze scope (AutoCAD's
            // Settings ▸ Viewports). The selection still names the layers.
            super::super::commands::LAYFRZ_SELECTOR => self.layfrz_argument(argument, text),
            // ADR-0055 M3: the typed block-attribute command lines.
            super::super::commands::ATTDEF_SELECTOR
            | super::super::commands::DASH_ATTDEF_SELECTOR
            | super::super::commands::ATTEDIT_SELECTOR
            | super::super::commands::DASH_ATTEDIT_SELECTOR
            | super::super::commands::EATTEDIT_SELECTOR
            | super::super::commands::ATTIPEDIT_SELECTOR
            | super::super::commands::GATTE_SELECTOR
            | super::super::commands::ATTSYNC_SELECTOR
            | super::super::commands::ATTREDEF_SELECTOR
            | super::super::commands::BATTORDER_SELECTOR
            | super::super::commands::BATTMAN_SELECTOR
            | super::super::commands::ATTDISP_SELECTOR
            | super::super::commands::ATTOUT_SELECTOR
            | super::super::commands::ATTIN_SELECTOR
            | super::super::commands::ATTEXT_SELECTOR
            | super::super::commands::DASH_EATTEXT_SELECTOR
            | super::super::commands::EATTEXT_SELECTOR => {
                self.attribute_argument(selector, argument, text)
            }
            // `-LAYER NEW …` / `MAKE` / `ON` … : the command-line layer editor's
            // one-option-per-line write forms (`?` stays the read-only report).
            super::super::commands::DASH_LAYER_SELECTOR => self.dash_layer_argument(argument, text),
            // `-PARAMETERS NEW|SET|RENAME|DELETE …`: the command-line Parameter
            // Manager (`?`/`LIST` is the read-only list; the bare selector is
            // `CommandId::ParamList`).
            super::super::commands::DASH_PARAMETERS_SELECTOR => self.param_argument(argument, text),
            // The 2026-11-07 selection/filter batch: all five are typed argument
            // forms of canonical selectors, never new commands.
            QSELECT_SELECTOR | FILTER_SELECTOR | GETSEL_SELECTOR => {
                self.select_filter_argument(selector, argument, text)
            }
            SSX_SELECTOR => self.ssx_argument(argument, text),
            AUDIT_SELECTOR => self.audit_argument(argument, text),
            FIND_SELECTOR | FIND_REPORT_SELECTOR => self.find_argument(selector, argument, text),
            // `SCALELISTEDIT` / `-SCALELISTEDIT`: the annotation-scale table's
            // typed writes and its `?` report spelling, in one grammar.
            super::super::commands::SCALELIST_SELECTOR
            | super::super::commands::DASH_SCALELIST_SELECTOR => {
                self.scale_list_argument(selector, argument, text)
            }
            // `CANNOSCALE <name>`: the active annotation-scale header write.
            super::super::scale_arguments::CANNOSCALE_SELECTOR => {
                self.cannoscale_argument(argument, text)
            }
            // `BASE <x> <y> [<z>]` / `LIMITS <min_x> <min_y> <max_x> <max_y>`: the
            // two vector-header writes (the bare selectors keep their reports).
            super::super::commands::BASE_SELECTOR => self.base_argument(argument, text),
            super::super::commands::LIMITS_SELECTOR => self.limits_argument(argument, text),
            // The 2026-11-07 utility/named-object batch.
            PURGE_SELECTOR
            | RENAME_SELECTOR
            | SETVAR_SELECTOR
            | MREDO_SELECTOR
            | MULTIPLE_SELECTOR
            | SYSVARMONITOR_SELECTOR
            | JULIAN_SELECTOR
            | super::super::commands::DWGPROPS_SELECTOR
            | super::super::commands::UNITS_SELECTOR
            | super::super::commands::DASH_UNITS_SELECTOR
            | super::super::sysvdlg_dialog::SYSVDLG_SELECTOR
            | super::super::commands::ACADINFO_SELECTOR => {
                self.utility_argument(selector, argument, text)
            }
            // The 2026-11-07 draw/modify batch typed forms.
            DONUT_SELECTOR | SOLID_SELECTOR | HELIX_SELECTOR | MLINE_SELECTOR
            | MLSTYLE_SELECTOR | TREX_SELECTOR | MPEDIT_SELECTOR | DRAWORDER_SELECTOR => {
                self.draw2_argument(selector, argument, text)
            }
            // `ARRAYPATH <count> [ALIGN]`: count/align ride the payload; the
            // selection is the whole input.
            ARRAYPATH_SELECTOR => self.arraypath_argument(argument, text),
            // The raster-image typed forms: the file/pixel/scale, clip rectangle
            // or display transfer ride the payload; the command layer owns every
            // semantic refusal.
            IMAGEATTACH_SELECTOR
            | IMAGECLIP_SELECTOR
            | IMAGEADJUST_SELECTOR
            | DASH_IMAGEADJUST_SELECTOR => self.image_argument(selector, argument, text),
            // `XCLIP <RECT|POLY|ON|OFF|DELETE|INVERT|?>`: the block-local clip
            // boundary/switch rides the existing INSERT selection.
            super::super::commands::XCLIP_SELECTOR => self.xclip_argument(argument, text),
            // `CLIP <RECT|POLY|ON|OFF|DELETE …>`: the generic boundary form over
            // the same image/block clip models. `CLIPIT` takes no argument (its
            // input is the selection), so it never reaches this dispatch.
            super::super::commands::CLIP_SELECTOR => self.clip_argument(argument, text),
            // The table typed forms: `TABLE`/`-TABLE` creation, `TABLEDIT`'s
            // cell-text and merge forms, `MATCHCELL`'s style copy and
            // `TABLESTYLE`'s field list.
            TABLE_SELECTOR | DASH_TABLE_SELECTOR | TABLEDIT_SELECTOR => {
                self.table_argument(selector, argument, text)
            }
            MATCHCELL_SELECTOR => self.matchcell_argument(argument, text),
            TABLESTYLE_SELECTOR => self.tablestyle_argument(argument, text),
            // `TABLEEXPORT <path.csv>`: the destination rides the typed line; the
            // session resolves the one selected table and the host writes the
            // bytes (see `session::table_export`).
            TABLEEXPORT_SELECTOR => self.table_export_argument(argument, text),
            "BOMEXPORT" => self.bom_export_argument(argument, text),
            "DESIGNTABLEEXPORT" => self.design_table_export_argument(argument, text),
            "DESIGNTABLEIMPORT" => self.design_table_import_argument(argument, text),
            "LOADFAMILY" => self.load_family_argument(selector, argument, text),
            "LOADFAMILYTYPE" => self.load_family_argument(selector, argument, text),
            "LOADFAMILYGEOM" => self.load_family_geom_argument(selector, argument, text),
            crate::session::link_model::LINKIFC_SELECTOR
            | crate::session::link_model::LINKIFCMODEL_SELECTOR
            | crate::session::link_model::LINKREVIT_SELECTOR
            | crate::session::link_model::LINKREVITMODEL_SELECTOR => {
                self.link_model_argument(selector, argument, text)
            }
            "WELDCUTLISTEXPORT" => self.weldcutlist_export_argument(argument, text),
            "MATLISTEXPORT" => self.matlist_export_argument(argument, text),
            "SHEETLISTEXPORT" => self.sheetlist_export_argument(argument, text),
            "REVISIONTABLEEXPORT" => self.revisiontable_export_argument(argument, text),
            "BIMEXPORT" => self.bim_export_argument(argument, text),
            "DATAEXTRACTION" => self.data_extraction_argument(argument, text),
            // `EXPORTPDF <path.pdf>`: every non-empty paper layout to one
            // multi-page PDF; the bytes are host-rendered from the project
            // vector path and written through `HostResources::write_named_file`.
            "EXPORTPDF" => self.exportpdf_argument(argument, text),
            // `PUBLISH PDF <path.pdf> [layout...]`: the PDF subset of PUBLISH —
            // the chosen paper layouts, in the requested order, become one
            // multi-page PDF through the same host renderer and file channel.
            // Every other PUBLISH form is refused by name inside the parser;
            // bare PUBLISH keeps its Wave 6 refusal.
            "PUBLISH" => self.publish_argument(argument, text),
            // `EXPORT <TOKEN>` (ADR-0052): the token fixes the writer (and the
            // picker's suggested extension) for one interaction; the chosen
            // target's extension is still the authority.
            super::super::commands::EXPORT_SELECTOR => self.export_argument(argument, text),
            // `WBLOCK <block-name> <path.dxf|path.dwg>` / `-WBLOCK …`: write one
            // block definition to a standalone file through the connector
            // export and the host named-file channel (the drawing is untouched).
            "WBLOCK" | "-WBLOCK" => self.wblock_argument(selector, argument, text),
            // `SPLINEDIT <option>`: bounded NURBS edits of the one selected
            // model-space SPLINE; the host owns the selection and geometry
            // refusals (the bare selector keeps its named refusal).
            super::super::splinedit::SPLINEDIT_SELECTOR => self.splinedit_argument(argument, text),
            // `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]`: the stored
            // document georeference; the host owns the report, the Viewer
            // refusal and the one-revision/one-undo-step write.
            super::super::geographiclocation::GEOGRAPHICLOCATION_SELECTOR => {
                self.geographiclocation_argument(argument)
            }
            // The 2026-11-07 view batch: named views and the camera direction.
            // `-VIEW` normalises to `VIEW` before this dispatch, so it lands on
            // the same arm.
            super::super::commands::VIEW_SELECTOR => self.view_state_argument(argument, text),
            super::super::commands::VIEWGO_SELECTOR => self.view_go_argument(argument, text),
            super::super::commands::VIEWSOURCE_SELECTOR => {
                self.view_source_argument(argument, text)
            }
            super::super::commands::VIEWRANGE_SELECTOR => self.view_range_argument(argument, text),
            // `PAINT <material>`: the SketchUp paint bucket over the selection.
            super::super::commands::PAINT_SELECTOR => self.paint_argument(argument, text),
            // `SCENE <option>`: persisted scenes (SketchUp pages).
            super::super::commands::SCENE_SELECTOR => self.scene_argument(argument, text),
            // `RECTANG <width>,<height>` (or space-separated): the typed extents
            // fill the same two session parameters the Measurements box uses,
            // then the ordinary two-corner capture starts. Negative values are
            // the documented "opposite direction" form.
            super::super::commands::RECTANG_SELECTOR => self.rectang_argument(argument, text),
            // `SLOT` and the two world-axis transforms.
            super::super::commands::SLOT_SELECTOR
            | super::super::commands::SKETCHFILLET_SELECTOR
            | super::super::commands::SKETCHCHAMFER_SELECTOR
            | super::super::commands::MIRROR3D_SELECTOR
            | super::super::commands::ROTATE3D_SELECTOR => {
                self.draw3_argument(selector, argument, text)
            }
            // `SCALE AXES <x> <y> <z>`: the per-axis scale of the current
            // selection (the bare SCALE stays the interactive tool).
            super::super::commands::SCALE_SELECTOR => self.scale_axes_argument(argument, text),
            // `SOFTENEDGES [<angle>]`: the SketchUp soften-edges display write.
            super::super::commands::SOFTENEDGES_SELECTOR => {
                self.softenedges_argument(argument, text)
            }
            // `PROTRACTOR GUIDE`: the guide mode is a named refusal (the bare
            // selector is a measurement selector and never reaches this arm).
            super::super::commands::PROTRACTOR_SELECTOR => self.protractor_argument(argument, text),
            // `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]`: the bounded
            // one-line placement form, straight to the one insert handler.
            super::super::commands::DASH_INSERT_SELECTOR => {
                self.dash_insert_argument(argument, text)
            }
            // `INSERT <name>` / `BLOCK <name>`: start the capture with a pending
            // block name.
            super::super::commands::INSERT_SELECTOR => self.insert_argument(argument, text),
            super::super::commands::BLOCK_SELECTOR => self.block_argument(argument, text),
            // `FLIP X|Y|Z`: the SketchUp in-place axis flip.
            super::super::commands::FLIP_SELECTOR => self.flip_argument(argument, text),
            // `GUIDE [LIST|CLEAR]`: construction-guide management.
            super::super::commands::GUIDE_SELECTOR => self.guide_argument(argument, text),
            // `MATERIAL <name> ...`: one material-table edit.
            super::super::commands::MATERIAL_SELECTOR => self.material_argument(argument, text),
            // `DIST GUIDE`: the Tape Measure's guide mode.
            super::super::commands::DIST_SELECTOR => self.dist_argument(argument, text),
            // `SECTIONPLANE ...`: the persisted section plane.
            super::super::commands::SECTIONPLANE_SELECTOR => self.section_argument(argument, text),
            // `GEOMCONSTRAINT <kind>`: the shared 2D sketch solver.
            "GEOMCONSTRAINT" => self.geomconstraint_argument(argument, text),
            // `DIMCONSTRAINT <length>`: one driving dimension.
            "DIMCONSTRAINT" => self.dimconstraint_argument(argument, text),
            super::super::commands::INSERTCOMPONENT_SELECTOR => {
                self.insertcomponent_argument(argument, text)
            }
            super::super::commands::REPLACECOMPONENT_SELECTOR => {
                self.replacecomponent_argument(argument, text)
            }
            super::super::commands::COMPONENTPATTERN_SELECTOR => {
                self.componentpattern_argument(argument, text)
            }
            super::super::commands::MIRRORCOMPONENT_SELECTOR => {
                self.mirrorcomponent_argument(argument, text)
            }
            super::super::commands::EXPLODEASSEMBLY_SELECTOR => {
                self.explodeassembly_argument(argument, text)
            }
            super::super::commands::MATE_SELECTOR => self.mate_argument(argument, text),
            "MATEFLIP" => self.mateflip_argument(argument, text),
            "LOFT" => self.loft_argument(argument, text),
            super::super::commands::DATUMPLANE_SELECTOR => self.datumplane_argument(argument, text),
            super::super::commands::DATUMAXIS_SELECTOR => self.datumaxis_argument(argument, text),
            super::super::commands::WALL_SELECTOR => self.wall_argument(argument, text),
            super::super::commands::LEVEL_SELECTOR => self.level_argument(argument, text),
            super::super::commands::LEVELEDIT_SELECTOR => self.level_edit_argument(argument, text),
            super::super::commands::GRIDLINE_SELECTOR => self.gridline_argument(argument, text),
            super::super::commands::ROOM_SELECTOR => self.room_argument(argument, text),
            super::super::commands::ELEVATION_SELECTOR => self.elevation_argument(argument, text),
            super::super::commands::DOOR_SELECTOR => self.door_argument(argument, text),
            super::super::commands::WINDOW_SELECTOR => self.window_argument(argument, text),
            super::super::commands::OPENING_SELECTOR => self.opening_argument(argument, text),
            super::super::commands::FLOOR_SELECTOR => self.slab_argument(argument, text, true),
            super::super::commands::ROOF_SELECTOR => self.slab_argument(argument, text, false),
            super::super::commands::BEAM_SELECTOR => self.member_argument(argument, text, false),
            super::super::commands::BRACE_SELECTOR => self.member_argument(argument, text, true),
            super::super::commands::COLUMN_SELECTOR => self.column_argument(argument, text),
            // The 2026-12-16 BIM expansion typed lines.
            super::super::commands::CEILING_SELECTOR => self.ceiling_argument(argument, text),
            super::super::commands::STAIR_SELECTOR => self.stair_argument(argument, text),
            super::super::commands::RAMP_SELECTOR => self.ramp_argument(argument, text),
            super::super::commands::FOOTING_SELECTOR => self.footing_argument(argument, text),
            super::super::commands::DUCT_SELECTOR => self.duct_argument(argument, text, false),
            super::super::commands::CABLETRAY_SELECTOR => self.duct_argument(argument, text, true),
            super::super::commands::PIPE_SELECTOR => self.pipe_argument(argument, text, false),
            super::super::commands::CONDUIT_SELECTOR => self.pipe_argument(argument, text, true),
            super::super::commands::BIMAREA_SELECTOR => self.bim_area_argument(argument, text),
            super::super::commands::BIMSPACE_SELECTOR => self.bim_space_argument(argument, text),
            // The round-1 BIM element typed lines.
            super::super::commands::RAILING_SELECTOR => self.railing_argument(argument, text),
            super::super::commands::TRUSS_SELECTOR => self.truss_argument(argument, text),
            super::super::commands::WALLFOUNDATION_SELECTOR => {
                self.wall_foundation_argument(argument, text)
            }
            super::super::commands::PILEFOUNDATION_SELECTOR => {
                self.pile_foundation_argument(argument, text)
            }
            super::super::commands::REBAR_SELECTOR => self.rebar_argument(argument, text),
            super::super::commands::REBARSET_SELECTOR => self.rebar_set_argument(argument, text),
            super::super::commands::MECHANICALEQUIPMENT_SELECTOR => {
                self.mechanical_equipment_argument(argument, text)
            }
            super::super::commands::PLUMBINGFIXTURE_SELECTOR => {
                self.plumbing_fixture_argument(argument, text)
            }
            super::super::commands::ELECTRICALEQUIPMENT_SELECTOR => {
                self.electrical_equipment_argument(argument, text)
            }
            super::super::commands::LIGHTINGFIXTURE_SELECTOR => {
                self.lighting_fixture_argument(argument, text)
            }
            super::super::commands::DUCTFITTING_SELECTOR => {
                self.duct_fitting_argument(argument, text)
            }
            super::super::commands::PIPEFITTING_SELECTOR => {
                self.pipe_fitting_argument(argument, text)
            }
            super::super::commands::TAG_SELECTOR => self.tag_argument(argument, text),
            super::super::commands::SYMBOL_SELECTOR => self.symbol_argument(argument, text),
            // The round-2 BIM element typed lines.
            super::super::commands::CALLOUT_SELECTOR => self.callout_argument(argument, text),
            super::super::commands::DUPLICATEVIEW_SELECTOR => {
                self.duplicate_view_argument(argument, text)
            }
            super::super::commands::TOPOSURFACE_SELECTOR => {
                self.toposurface_argument(argument, text)
            }
            super::super::commands::BUILDINGPAD_SELECTOR => {
                self.building_pad_argument(argument, text)
            }
            super::super::commands::BIMZONE_SELECTOR => self.bim_zone_argument(argument, text),
            super::super::commands::HVACZONE_SELECTOR => self.hvac_zone_argument(argument, text),
            super::super::commands::MASSINSITU_SELECTOR => self.mass_argument(argument, text),
            super::super::commands::MATERIALTAG_SELECTOR => {
                self.material_tag_argument(argument, text)
            }
            super::super::commands::COLORFILLLEGEND_SELECTOR => {
                self.color_fill_legend_argument(argument, text)
            }
            // The round-3 BIM element typed lines.
            super::super::commands::PLATE_SELECTOR => self.plate_argument(argument, text),
            super::super::commands::BOLTS_SELECTOR => self.bolts_argument(argument, text),
            super::super::commands::WELDS_SELECTOR => self.welds_argument(argument, text),
            // The round-5 BIM element typed lines.
            super::super::commands::PRECASTELEMENT_SELECTOR => {
                self.precast_element_argument(argument, text)
            }
            super::super::commands::PRECASTREBAR_SELECTOR => {
                self.precast_rebar_argument(argument, text)
            }
            super::super::commands::PRECASTCONNECTION_SELECTOR => {
                self.precast_connection_argument(argument, text)
            }
            super::super::commands::PRECASTSEGMENT_SELECTOR => {
                self.precast_segment_argument(argument, text)
            }
            super::super::commands::SITESPLIT_SELECTOR => self.site_split_argument(argument, text),
            // The round-6 BIM typed lines and the work-plane session commands.
            super::super::commands::COVER_SELECTOR => self.cover_argument(argument, text),
            super::super::commands::WALLBYFACE_SELECTOR => {
                self.wall_by_face_argument(argument, text)
            }
            super::super::commands::ROOFBYFACE_SELECTOR => {
                self.roof_by_face_argument(argument, text)
            }
            super::super::commands::WORKPLANESET_SELECTOR => {
                self.work_plane_set_argument(argument, text)
            }
            super::super::commands::WORKPLANESHOW_SELECTOR => {
                self.work_plane_show_argument(argument, text)
            }
            // The round-7 BIM typed lines.
            super::super::commands::PHASING_SELECTOR => self.phasing_argument(argument, text),
            super::super::commands::CURTAINBYFACE_SELECTOR => {
                self.curtain_by_face_argument(argument, text)
            }
            super::super::commands::SHORTEN_SELECTOR => self.shorten_argument(argument, text),
            super::super::commands::MITER_SELECTOR => self.miter_argument(argument, text),
            // The round-8 BIM typed lines.
            super::super::commands::CORNERCUT_SELECTOR => self.corner_cut_argument(argument, text),
            super::super::commands::COPE_SELECTOR => self.cope_argument(argument, text),
            super::super::commands::CONNECTION_SELECTOR => self.connection_argument(argument, text),
            super::super::commands::MODIFYCONNECTION_SELECTOR => {
                self.modify_connection_argument(argument, text)
            }
            super::super::commands::STRUCTURALCONNECTION_SELECTOR => {
                self.structural_connection_argument(argument, text)
            }
            super::super::commands::STEELAUTOMATION_SELECTOR => {
                self.steel_automation_argument(argument, text)
            }
            super::super::commands::COPYMONITOR_SELECTOR => {
                self.copy_monitor_argument(argument, text)
            }
            super::super::commands::COORDINATIONREVIEW_SELECTOR => {
                self.coordination_review_argument(argument, text)
            }
            super::super::commands::COLORSCHEME_SELECTOR => {
                self.color_scheme_argument(argument, text)
            }
            // The round-9 BIM worksharing typed lines.
            super::super::commands::WORKSETS_SELECTOR => self.worksets_argument(argument, text),
            super::super::commands::SYNC_SELECTOR => self.sync_argument(argument, text),
            super::super::commands::RELOADLATEST_SELECTOR => {
                self.reload_latest_argument(argument, text)
            }
            // The round-10 BIM typed lines.
            super::super::commands::OPENINGPROFILE_SELECTOR => {
                self.opening_profile_argument(argument, text)
            }
            super::super::commands::OPENINGFREE_SELECTOR => {
                self.opening_free_argument(argument, text)
            }
            super::super::commands::FAMILYTYPEEDIT_SELECTOR => {
                self.family_type_edit_argument(argument, text)
            }
            // The round-11 BIM typed lines.
            super::super::commands::OPENINGPROFILESLAB_SELECTOR => {
                self.opening_profile_slab_argument(argument, text)
            }
            super::super::commands::SCHEDULE_SELECTOR => self.schedule_argument(argument, text),
            super::super::commands::LEGEND_SELECTOR => self.legend_argument(argument, text),
            // The round-13 BIM view templates.
            super::super::commands::VIEWTEMPLATE_SELECTOR => {
                self.view_template_argument(argument, text)
            }
            // The round-14 BIM design options, datum points and scope box.
            super::super::commands::DESIGNOPTIONS_SELECTOR => {
                self.design_options_argument(argument, text)
            }
            super::super::commands::PROJECTBASEPOINT_SELECTOR => {
                self.project_base_point_argument(argument, text)
            }
            super::super::commands::SURVEYPOINT_SELECTOR => {
                self.survey_point_argument(argument, text)
            }
            super::super::commands::SCOPEBOX_SELECTOR => self.scope_box_argument(argument, text),
            // The round-15 BIM view filters, reference lines and keynote.
            super::super::commands::VIEWFILTER_SELECTOR => {
                self.view_filter_argument(argument, text)
            }
            super::super::commands::ROOMSEPARATOR_SELECTOR => {
                self.room_separator_argument(argument, text)
            }
            super::super::commands::AREABOUNDARY_SELECTOR => {
                self.area_boundary_argument(argument, text)
            }
            super::super::commands::PROPERTYLINE_SELECTOR => {
                self.property_line_argument(argument, text)
            }
            super::super::commands::KEYNOTE_SELECTOR => self.keynote_argument(argument, text),
            // The round-16 BIM typed lines.
            super::super::commands::GLOBALPARAM_SELECTOR => {
                self.global_param_argument(argument, text)
            }
            super::super::commands::SECTIONBOX_SELECTOR => {
                self.section_box_argument(argument, text)
            }
            super::super::commands::SCOPECROP_SELECTOR => self.scope_crop_argument(argument, text),
            super::super::commands::ROOMTAG_SELECTOR => self.room_tag_argument(argument, text),
            // The round-17 BIM typed lines.
            super::super::commands::KEYNOTELEADER_SELECTOR => {
                self.keynote_leader_argument(argument, text)
            }
            super::super::commands::SPOTELEVATION_SELECTOR => {
                self.spot_elevation_argument(argument, text)
            }
            // The round-18 BIM typed lines.
            super::super::commands::KEYNOTEKEY_SELECTOR => {
                self.keynote_key_argument(argument, text)
            }
            super::super::commands::SETTYPE_SELECTOR => self.set_type_argument(argument, text),
            super::super::commands::SPOTCOORDINATE_SELECTOR => {
                self.spot_coordinate_argument(argument, text)
            }
            // The round-20 BIM typed lines.
            super::super::commands::AREATAG_SELECTOR => self.area_tag_argument(argument, text),
            super::super::commands::SPACETAG_SELECTOR => self.space_tag_argument(argument, text),
            // The round-21 BIM typed line.
            super::super::commands::SCHEDULEREFRESH_SELECTOR => {
                self.schedule_refresh_argument(argument, text)
            }
            // The round-22 BIM typed line.
            super::super::commands::LEGENDREFRESH_SELECTOR => {
                self.legend_refresh_argument(argument, text)
            }
            // The round-23 BIM typed line.
            super::super::commands::FAMILYTYPE_SELECTOR => {
                self.family_type_argument(argument, text)
            }
            // The round-25 BIM typed line.
            super::super::commands::PROJECTINFO_SELECTOR => {
                self.project_info_argument(argument, text)
            }
            // The round-26 BIM typed line.
            super::super::commands::ASSEMBLY_SELECTOR => self.assembly_argument(argument, text),
            // The round-27 BIM typed lines.
            super::super::commands::ASSEMBLYDELETE_SELECTOR => {
                self.assembly_delete_argument(argument, text)
            }
            super::super::commands::ASSEMBLYLIST_SELECTOR => {
                self.assembly_list_argument(argument, text)
            }
            // The round-28 BIM typed line.
            super::super::commands::ASSEMBLYRENAME_SELECTOR => {
                self.assembly_rename_argument(argument, text)
            }
            // The round-31 BIM typed line.
            super::super::commands::MULLION_SELECTOR => self.mullion_argument(argument, text),
            // The round-36 BIM typed line.
            super::super::commands::MULLIONH_SELECTOR => self.mullion_h_argument(argument, text),
            // The round-45 BIM typed line.
            super::super::commands::CURTAINGRID_SELECTOR => {
                self.curtaingrid_argument(argument, text)
            }
            // The round-52 BIM typed line.
            super::super::commands::ASSEMBLYVIEW_SELECTOR => {
                self.assemblyview_argument(argument, text)
            }
            super::super::commands::DRAFTCHECK_SELECTOR => self.draftcheck_argument(argument, text),
            super::super::commands::INTERFERENCECHECK_SELECTOR => {
                self.interferencecheck_argument(argument, text)
            }
            super::super::commands::THICKEN_SELECTOR => self.thicken_argument(argument, text),
            super::super::commands::HOLE_SELECTOR => self.hole_argument(argument, text),
            super::super::commands::EXTRUDECUT_SELECTOR => self.extrudecut_argument(argument, text),
            "DRAWTITLE" => self.drawtitle_argument(argument, text),
            "MAKEDRAWING" => self.sheet_format_argument(
                "MAKEDRAWING",
                cad_app::CommandId::MakeDrawing,
                argument,
                text,
            ),
            "NEWSHEET" => {
                self.sheet_format_argument("NEWSHEET", cad_app::CommandId::NewSheet, argument, text)
            }
            "SHEETFORMAT" => self.required_sheet_format_argument(
                "SHEETFORMAT",
                cad_app::CommandId::SheetFormat,
                argument,
                text,
            ),
            "DRAWDIM" => self.drawdim_argument(argument, text),
            "FEATUREEDIT" => self.featureedit_argument(argument, text),
            "FEATURESUPPRESS" => self.feature_suppress_argument(argument, text, true),
            "FEATUREUNSUPPRESS" => self.feature_suppress_argument(argument, text, false),
            "FEATUREDELETE" => self.featuredelete_argument(argument, text),
            "FEATUREREORDER" => self.featurereorder_argument(argument, text),
            "WELDCUTLIST" => self.weldcutlist_argument(argument, text),
            "SHEETLIST" => self.sheetlist_argument(argument, text),
            "MATLIST" => self.matlist_argument(argument, text),
            "BIMTABLE" => self.bimtable_argument(argument, text),
            "REVISION" => self.revision_argument(argument, text),
            "REVISIONTABLE" => self.revisiontable_argument(argument, text),
            "MAKE2D" => self.make2d_argument(argument, text),
            "DRAWVIEW" => self.drawview_argument(argument, text),
            "VIEWBASE" => self.viewbase_argument(argument, text),
            "VIEWPROJ" => self.viewproj_argument(argument, text),
            "SECTIONVIEW" => self.sectionview_argument(argument, text),
            "DETAILVIEW" => self.detailview_argument(argument, text),
            "VIEWDETAIL" => self.viewdetail_argument(argument, text),
            "VIEWSECTION" => self.viewsection_argument(argument, text),
            "DRAWNOTE" => self.drawnote_argument(argument, text),
            "BALLOON" => self.balloon_argument(argument, text),
            "BALLOONSTACK" => self.balloonstack_argument(argument, text),
            "DATUMFEATURE" => self.datumfeature_argument(argument, text),
            "GEOMTOL" => self.geomtol_argument(argument, text),
            "SURFACEFINISH" => self.surfacefinish_argument(argument, text),
            "HOLECALLOUT" => self.holecallout_argument(argument, text),
            "BOMCOLUMN" => self.bomcolumn_argument(argument, text),
            "BOMDERIVED" => self.bomderived_argument(argument, text),
            "ENDTRIM" => self.endtrim_argument(argument, text),
            "WELDSYMBOL" => self.weldsymbol_argument(argument, text),
            "STRUCTURALMEMBER" => self.structuralmember_argument(argument, text),
            "ENDCAP" => self.endcap_argument(argument, text),
            "GUSSET" => self.gusset_argument(argument, text),
            "WELDBEAD" => self.weldbead_argument(argument, text),
            "WELDPROFILE" => self.weldprofile_argument(argument, text),
            "ROLLBACK" => self.rollback_argument(argument, text),
            "ROLLFORWARD" => self.rollforward_argument(argument, text),
            "BOMSET" => self.bomset_argument(argument, text),
            "BOMDELETE" => self.bomdelete_argument(argument, text),
            "BOMINSERT" => self.bominsert_argument(argument, text),
            "BOMCOPY" => self.bomcopy_argument(argument, text),
            "BOMMOVEUP" => self.bommove_argument(argument, text, true),
            "BOMMOVEDOWN" => self.bommove_argument(argument, text, false),
            "BOMSORT" => self.bomsort_argument(argument, text),
            "BOMTEMPLATE" => self.bomtemplate_argument(argument, text),
            "BOMTEMPLATESAVE" => self.bomtemplatepreset_argument("SAVE", argument, text),
            "BOMTEMPLATEAPPLY" => self.bomtemplatepreset_argument("APPLY", argument, text),
            "BOMTEMPLATEDELETE" => self.bomtemplatepreset_argument("DELETE", argument, text),
            // `EDGECOLOR DEFAULT|<r> <g> <b>`: session body edge colour.
            super::super::commands::EDGECOLOR_SELECTOR => self.edge_color_argument(argument, text),
            // `CAMERA TWO-POINT|WALK`: named refusals (the bare selector is a
            // capture and never reaches this arm).
            super::super::commands::CAMERA_SELECTOR => self.camera_argument(argument, text),
            // `WALK <distance>` / `LOOKAROUND <yaw> <pitch>`: typed navigation.
            super::super::commands::WALK_SELECTOR => self.walk_argument(argument, text),
            super::super::commands::LOOKAROUND_SELECTOR => self.lookaround_argument(argument, text),
            // `TEXT3D <x> <y> <z> <height> <extrusion> <text>`: the extruded
            // glyph mesh command.
            super::super::commands::TEXT3D_SELECTOR => self.text3d_argument(argument, text),
            // `SHADOWS`/`FOG`: the per-document display record.
            super::super::commands::SHADOWS_SELECTOR => self.shadows_argument(argument, text),
            super::super::commands::FOG_SELECTOR => self.fog_argument(argument, text),
            super::super::commands::NEWVIEW_SELECTOR => self.newview_argument(argument, text),
            super::super::commands::VPOINT_SELECTOR => self.vpoint_argument(argument, text),
            // The 2026-11-07 layout/viewport batch typed forms, including the
            // real `PAGESETUP`/`PSETUPIN` page-setup writes. Each dash spelling
            // is its own extended selector and shares this grammar.
            super::super::commands::LAYOUT_SELECTOR
            | super::super::commands::LAYOUTMERGE_SELECTOR
            | super::super::commands::LAYOUTWIZARD_SELECTOR
            | super::super::commands::PAGESETUP_SELECTOR
            | super::super::commands::DASH_PAGESETUP_SELECTOR
            | super::super::commands::PSETUPIN_SELECTOR
            | super::super::commands::DASH_PSETUPIN_SELECTOR
            | super::super::commands::VPORTS_SELECTOR
            | super::super::commands::VPCLIP_SELECTOR
            | super::super::commands::VPSCALE_SELECTOR
            | super::super::commands::LAYVPI_SELECTOR
            | super::super::commands::ALIGNSPACE_SELECTOR
            | super::super::commands::VPSYNC_SELECTOR => {
                self.layout_argument(selector, argument, text)
            }
            // `MVIEW <minx> <miny> <maxx> <maxy>` carries a two-corner point
            // payload, so it takes its own typed path.
            super::super::commands::MVIEW_SELECTOR => self.mview_argument(argument, text),

            // `DIMSPACE <spacing>`: the explicit positive row pitch rides the
            // payload; a bare `DIMSPACE` keeps the name-only Auto form.
            DIMSPACE_SELECTOR => self.dimspace_argument(argument, text),
            // `DIMARC <cx> <cy> <r> <start_deg> <end_deg>` and the two typed
            // `DIMJOGGED` forms (selection + jog parameters, or explicit
            // points): the payload rides the existing Extended command ids.
            super::super::dim_arc_jog::DIMARC_SELECTOR
            | super::super::dim_arc_jog::DIMJOGGED_SELECTOR => {
                self.dim_arc_jog_argument(selector, argument, text)
            }

            // The named style tables (`STYLE`/`-STYLE`/`MLEADERSTYLE`).
            super::super::commands::STYLE_SELECTOR
            | super::super::commands::DASH_STYLE_SELECTOR
            | super::super::commands::MLEADERSTYLE_SELECTOR => {
                self.style_argument(selector, argument, text)
            }

            // The 2026-11-07 dimension-editing batch typed forms.
            DIMSTYLE_SELECTOR | DIMTEDIT_SELECTOR | DIMEDIT_SELECTOR | DIMOVERRIDE_SELECTOR
            | DIMJOGLINE_SELECTOR | QDIM_SELECTOR => self.dim_argument(selector, argument, text),

            // The 2026-11-07 annotation/group batch typed forms.
            GROUP_SELECTOR
            | UNGROUP_SELECTOR
            | GROUPEDIT_SELECTOR
            | QLEADER_SELECTOR
            | LEADER_SELECTOR
            | TEXTFIT_SELECTOR
            | HATCHSETORIGIN_SELECTOR
            | CENTERMARK_SELECTOR
            | CENTERLINE_SELECTOR => self.annot_argument(selector, argument, text),
            // The 2026-11-07 extras batch typed forms (`-PAN` normalizes to
            // `PAN` before this dispatch, `-LINETYPE` to `LINETYPE`). `COLOR` and
            // its `-COLOR` prompt spelling are the session current-colour token.
            PAN_SELECTOR
            | TRACE_SELECTOR
            | MOCORO_SELECTOR
            | MSTRETCH_SELECTOR
            | VIEWRES_SELECTOR
            | DETAIL_SELECTOR
            | VSCURRENT_SELECTOR
            | IBL_SELECTOR
            | WIPEOUTFRAME_SELECTOR
            | CVPORT_SELECTOR
            | ELEV_SELECTOR
            | FSMODE_SELECTOR
            | COLOR_SELECTOR
            | DASH_COLOR_SELECTOR
            | LINETYPE_SELECTOR => self.extras_argument(selector, argument, text),
            // `FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]`:
            // the typed creation form of the dynamic-field command. The bare
            // `FIELD` is answered by the desktop chrome (the Field dialog).
            super::super::commands::FIELD_SELECTOR => self.field_argument(argument, text),
            // The 2026-11-12 SHAPE family: SHAPE creation, the MINSERT block
            // array and the ADDSELECTED copy-of-type form.
            super::super::commands::SHAPE_SELECTOR
            | super::super::commands::MINSERT_SELECTOR
            | super::super::commands::ADDSELECTED_SELECTOR => {
                self.shape_block_argument(selector, argument, text)
            }
            // The 2026-11-12 MULTILEADER edits, the MLEDIT two-LINE subset and the
            // TOLERANCE frame. Each payload rides the existing selection. `MLEADER`
            // joins them: its typed line is the *creation* form (four coordinates,
            // the text last and the optional DOGLEG/DOGLEGANGLE/ATTACH prefix).
            super::super::commands::MLEDIT_SELECTOR
            | super::super::commands::DASH_MLEDIT_SELECTOR
            | super::super::commands::MLEADER_SELECTOR
            | super::super::commands::MLEADERALIGN_SELECTOR
            | super::super::commands::MLEADEREDIT_SELECTOR
            | super::super::commands::TOLERANCE_SELECTOR => {
                self.mleader_argument(selector, argument, text)
            }
            // The 2026-11 P3 option batch: the payloads already exist, only the
            // typed argument grammar/dispatch was missing.
            OVERKILL_SELECTOR | REVCLOUD_SELECTOR | WIPEOUT_SELECTOR | TEXTMASK_SELECTOR
            | TXT2MTXT_SELECTOR => self.payload_option_argument(selector, argument, text),
            // The bounded in-place block edit's option lines: `REFSET ADD|REMOVE`
            // and `REFCLOSE SAVE|DISCARD` (case-insensitive). A bare `REFSET` is
            // the application's ADD default; a bare `REFCLOSE` needs an option.
            super::super::commands::REFSET_SELECTOR => self.refset_argument(argument, text),
            super::super::commands::REFCLOSE_SELECTOR => self.refclose_argument(argument, text),
            // The bounded block-definition editor (Round 62): `BEDIT <block-name>`
            // and `-BEDIT <block-name>` open one named definition, and
            // `BCLOSE SAVE|DISCARD` closes the session. The block name keeps its
            // typed case; the application owns name resolution and every
            // `bedit.*`/`bclose.*` refusal.
            super::super::commands::BEDIT_SELECTOR
            | super::super::commands::DASH_BEDIT_SELECTOR => {
                self.bedit_argument(selector, argument, text)
            }
            super::super::commands::BCLOSE_SELECTOR => self.bclose_argument(argument, text),
            // `BSAVEAS <new-name>` (Round 63): save the block-edit working set
            // as a new named block definition. The name keeps its typed case;
            // the application owns name validation, duplicates and every
            // `bsaveas.*` refusal (`BSAVE` itself takes no argument and reaches
            // the payload-free command table directly).
            super::super::commands::BSAVEAS_SELECTOR => self.bsaveas_argument(argument, text),
            // `-XREF DETACH|UNLOAD|RELOAD|PATH|ATTACH ...`: detach, unload,
            // reload, change the path of or attach external references; the
            // application owns every semantic refusal.
            crate::session::xref_arguments::DASH_XREF_SELECTOR => {
                self.dash_xref_argument(argument, text)
            }
            // `ADCINSERT <path> <kind> <name> [REDEFINE]`: copy one source block
            // and its dependencies into the current drawing, or redefine an
            // existing block in place (the host supplies the bounded user-named
            // drawing reader).
            crate::session::design_center_insert_arguments::ADCINSERT_SELECTOR => {
                self.design_center_insert_argument(argument, text)
            }
            // `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]` and its dash
            // spelling: the session owns the host file read (like ATTIN).
            super::super::commands::POINTCLOUDATTACH_SELECTOR
            | super::super::commands::DASH_POINTCLOUDATTACH_SELECTOR => {
                self.pointcloud_attach_argument(selector, argument, text)
            }
            // The typed UCS lines: `UCS <option>`, `UCSMAN <option>`,
            // `PLAN <option>` and `UCSICON ON|OFF|TOGGLE`.
            super::super::commands::UCS_SELECTOR => self.ucs_argument(argument, text),
            super::super::commands::UCSMAN_SELECTOR => self.ucsman_argument(argument, text),
            super::super::commands::PLAN_SELECTOR => self.plan_argument(argument, text),
            super::super::commands::UCSICON_SELECTOR => self.ucsicon_argument(argument, text),
            // The paper-space/session/point-style typed forms: `VPLAYER`,
            // `MVSETUP`, `APERTURE`, `PTYPE` and `REVCLOUDPROPERTIES`.
            super::super::commands::VPLAYER_SELECTOR
            | super::super::commands::MVSETUP_SELECTOR
            | super::super::commands::APERTURE_SELECTOR
            | super::super::commands::PTYPE_SELECTOR
            | super::super::commands::REVCLOUDPROPERTIES_SELECTOR
            | super::super::commands::SPACETRANS_SELECTOR => {
                self.paper_argument(selector, argument, text)
            }

            // The ADR-0056 action-recorder lines. `CadSession::command` already
            // intercepts them before this dispatch; this arm keeps a direct
            // `argument_command` call total instead of hitting the debug assert.
            super::super::action_recorder::ACTRECORD_SELECTOR
            | super::super::action_recorder::ACTSTOP_SELECTOR
            | super::super::action_recorder::DASH_ACTSTOP_SELECTOR
            | super::super::action_recorder::ACTUSERINPUT_SELECTOR
            | super::super::action_recorder::ACTUSERMESSAGE_SELECTOR
            | super::super::action_recorder::DASH_ACTUSERMESSAGE_SELECTOR
            | super::super::action_recorder::ACTMANAGER_SELECTOR => {
                match self.action_recorder_command(text) {
                    Some(outcome) => outcome,
                    None => self.refuse_argument(super::super::unsupported_command_reason(text)),
                }
            }

            // The session-only vocabulary controls. `CadSession::command`
            // intercepts them before this dispatch, so this arm only keeps the
            // typed path total (a direct `argument_command` call is still
            // answered by the same handler, never by a fabricated default).
            UNDEFINE_SELECTOR | REDEFINE_SELECTOR | ALIASEDIT_SELECTOR => {
                match self.vocabulary_command(text) {
                    Some(outcome) => outcome,
                    None => self.refuse_argument(super::super::unsupported_command_reason(text)),
                }
            }

            _ => {
                debug_assert_eq!(selector, ARGUMENT_SELECTOR);
                self.typed_argument_command(selector, argument, text)
            }
        }
    }
}
