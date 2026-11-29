//! The typed `PDMODE <n>` / `PDSIZE <n>` lines: the drawing POINT display style
//! sysvars.
//!
//! Both are **document writes**, unlike the session-scoped `SNAPUNIT`: the value
//! goes into the open drawing's header (`$PDMODE` / `$PDSIZE`) through the
//! ordinary command funnel, so it bumps the document revision (which is what
//! refreshes the cached marker style) and records **no** undo entry (`cad-history`
//! has no header patch kind). The command layer owns the validation; this module
//! only parses the typed argument with the one grammar in
//! [`super::parse_pdmode_argument`] / [`super::parse_pdsize_argument`] and
//! dispatches the corresponding payload.
//!
//! `PDMODE` is an **integer** field: a fractional `PDMODE 3.5` is refused with a
//! stable reason rather than rounded, because `$PDMODE` is a bit field and
//! rounding would draw a marker nobody asked for.
//!
//! Kept in its own module only to keep `session/mod.rs` within the file-size
//! budget; the argument-selector dispatch
//! ([`CadSession::argument_command`]) lives here for the same reason.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::annot_arguments::{
    CENTERLINE_SELECTOR, CENTERMARK_SELECTOR, GROUPEDIT_SELECTOR, GROUP_SELECTOR,
    HATCHSETORIGIN_SELECTOR, LEADER_SELECTOR, QLEADER_SELECTOR, TEXTFIT_SELECTOR, UNGROUP_SELECTOR,
};
use super::commands::{
    parse_color_argument, parse_cvport_argument, parse_elev_argument, parse_fsmode_argument,
    parse_ibl_argument, parse_linetype_argument, parse_mocoro_argument, parse_mstretch_argument,
    parse_pan_argument, parse_trace_argument, parse_viewres_argument, parse_vscurrent_argument,
    parse_wipeoutframe_argument, ARRAYPATH_SELECTOR, AUDIT_SELECTOR, CHAMFER_SELECTOR,
    COLOR_SELECTOR, CVPORT_SELECTOR, DASH_COLOR_SELECTOR, DASH_IMAGEADJUST_SELECTOR,
    DASH_TABLE_SELECTOR, DONUT_SELECTOR, DRAWORDER_SELECTOR, ELEV_SELECTOR, EXPLODE_SELECTOR,
    FILLET_SELECTOR, FILTER_SELECTOR, FIND_REPORT_SELECTOR, FIND_SELECTOR, FSMODE_SELECTOR,
    GETSEL_SELECTOR, HELIX_SELECTOR, IBL_SELECTOR, IMAGEADJUST_SELECTOR, IMAGEATTACH_SELECTOR,
    IMAGECLIP_SELECTOR, JOIN_SELECTOR, JULIAN_SELECTOR, LINETYPE_SELECTOR, MATCHCELL_SELECTOR,
    MIRROR_SELECTOR, MLINE_SELECTOR, MLSTYLE_SELECTOR, MOCORO_SELECTOR, MPEDIT_SELECTOR,
    MREDO_SELECTOR, MSTRETCH_SELECTOR, MULTIPLE_SELECTOR, OFFSET_SELECTOR, OVERKILL_SELECTOR,
    PAN_SELECTOR, PURGE_SELECTOR, QSELECT_SELECTOR, RENAME_SELECTOR, REVCLOUD_SELECTOR,
    SETVAR_SELECTOR, SOLID_SELECTOR, SSX_SELECTOR, SYSVARMONITOR_SELECTOR, TABLEDIT_SELECTOR,
    TABLEEXPORT_SELECTOR, TABLESTYLE_SELECTOR, TABLE_SELECTOR, TEXTMASK_SELECTOR, TRACE_SELECTOR,
    TREX_SELECTOR, TXT2MTXT_SELECTOR, VIEWRES_SELECTOR, VSCURRENT_SELECTOR, WIPEOUTFRAME_SELECTOR,
    WIPEOUT_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::dim_arguments::{
    DIMEDIT_SELECTOR, DIMJOGLINE_SELECTOR, DIMOVERRIDE_SELECTOR, DIMSPACE_SELECTOR,
    DIMSTYLE_SELECTOR, DIMTEDIT_SELECTOR, QDIM_SELECTOR,
};
use super::{
    CadSession, ALIASEDIT_SELECTOR, ARGUMENT_SELECTOR, HATCHEDIT_SELECTOR, JUSTIFYTEXT_SELECTOR,
    PDMODE_SELECTOR, PDSIZE_SELECTOR, PEDIT_SELECTOR, REDEFINE_SELECTOR, SNAPUNIT_SELECTOR,
    SPACE_SELECTOR, TCASE_SELECTOR, TCIRCLE_SELECTOR, TCOUNT_SELECTOR, TEXTALIGN_SELECTOR,
    TORIENT_SELECTOR, TSCALE_SELECTOR, UNDEFINE_SELECTOR,
};

impl CadSession {
    /// Dispatch one typed `SELECTOR <argument>` line to its own command path.
    ///
    /// The splitter ([`super::typed_command_argument`]) has already admitted the
    /// base selector and kept the argument text verbatim, so this is the single
    /// place that decides which path an argument-taking selector takes. An
    /// unlisted selector keeps the `ZOOM` path, which is the only remaining
    /// argument-taking selector by contract (`ARGUMENT_SELECTORS`).
    pub(super) fn argument_command(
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
            // `HATCH PATTERN|PATTERNFILE …` / `-HATCH …`: the selection is the
            // boundary and the typed pattern name travels in the payload (the
            // `hatchPattern` channel is a closed numeric index).
            super::HATCH_SELECTOR | super::DASH_HATCH_SELECTOR => {
                self.hatch_argument(selector, argument, text)
            }
            // `ARRAY RECT|POLAR …` / `-ARRAY …` / `ARRAYCLASSIC …`: the typed
            // numbers write the session array channel and the ordinary
            // `ArrayRect`/`ArrayPolar` payload runs the existing planner.
            super::commands::ARRAY_SELECTOR
            | super::commands::DASH_ARRAY_SELECTOR
            | super::commands::ARRAYCLASSIC_SELECTOR => {
                self.array_argument(selector, argument, text)
            }
            // `MEASUREGEOM <option>` routes to the existing measurement tools
            // (`DISTANCE`/`ANGLE`/`AREA`/`POLYLINE`) or the report-only `RADIUS`
            // (and the explicit `VOLUME` refusal). It is not a second engine.
            super::commands::MEASUREGEOM_SELECTOR => self.measuregeom_argument(argument, text),
            // `PYRAMID …`: the typed regular n-gon base construction of the one
            // 3D primitive that has a real argument grammar.
            super::commands::PYRAMID_SELECTOR => self.pyramid_argument(argument, text),
            // The 2026-11-07 2D text batch: `<H> <V>` / factor / edge / run /
            // shape ride the payload; the selection is still the input.
            JUSTIFYTEXT_SELECTOR | TSCALE_SELECTOR | TEXTALIGN_SELECTOR | TCOUNT_SELECTOR
            | TCIRCLE_SELECTOR => self.text_batch_argument(selector, argument, text),
            // The 2026-11-07 layer batch argument forms.
            super::commands::LAYERSTATE_SELECTOR => self.layer_state_argument(argument, text),
            // `LAYERSTATESAVE [<name>|?]`: the dialog's command-line form, routed
            // to the same session layer-state store (no second write path).
            super::commands::LAYERSTATESAVE_SELECTOR => {
                self.layerstatesave_argument(argument, text)
            }
            super::commands::LAYWALK_SELECTOR => self.layer_walk_argument(argument, text),
            super::commands::LTSCALE_SELECTOR => self.linetype_scale_argument(argument, text),
            super::commands::LAYERPMODE_SELECTOR => self.layer_pmode_argument(argument, text),
            // `LAYFRZ VP [<index>,...]`: the per-viewport freeze scope (AutoCAD's
            // Settings ▸ Viewports). The selection still names the layers.
            super::commands::LAYFRZ_SELECTOR => self.layfrz_argument(argument, text),
            // ADR-0055 M3: the typed block-attribute command lines.
            super::commands::ATTDEF_SELECTOR
            | super::commands::DASH_ATTDEF_SELECTOR
            | super::commands::ATTEDIT_SELECTOR
            | super::commands::DASH_ATTEDIT_SELECTOR
            | super::commands::EATTEDIT_SELECTOR
            | super::commands::ATTIPEDIT_SELECTOR
            | super::commands::GATTE_SELECTOR
            | super::commands::ATTSYNC_SELECTOR
            | super::commands::ATTREDEF_SELECTOR
            | super::commands::BATTORDER_SELECTOR
            | super::commands::ATTDISP_SELECTOR => {
                self.attribute_argument(selector, argument, text)
            }
            // `-LAYER NEW …` / `MAKE` / `ON` … : the command-line layer editor's
            // one-option-per-line write forms (`?` stays the read-only report).
            super::commands::DASH_LAYER_SELECTOR => self.dash_layer_argument(argument, text),
            // `-PARAMETERS NEW|SET|RENAME|DELETE …`: the command-line Parameter
            // Manager (`?`/`LIST` is the read-only list; the bare selector is
            // `CommandId::ParamList`).
            super::commands::DASH_PARAMETERS_SELECTOR => self.param_argument(argument, text),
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
            super::commands::SCALELIST_SELECTOR | super::commands::DASH_SCALELIST_SELECTOR => {
                self.scale_list_argument(selector, argument, text)
            }
            // `BASE <x> <y> [<z>]` / `LIMITS <min_x> <min_y> <max_x> <max_y>`: the
            // two vector-header writes (the bare selectors keep their reports).
            super::commands::BASE_SELECTOR => self.base_argument(argument, text),
            super::commands::LIMITS_SELECTOR => self.limits_argument(argument, text),
            // The 2026-11-07 utility/named-object batch.
            PURGE_SELECTOR
            | RENAME_SELECTOR
            | SETVAR_SELECTOR
            | MREDO_SELECTOR
            | MULTIPLE_SELECTOR
            | SYSVARMONITOR_SELECTOR
            | JULIAN_SELECTOR
            | super::commands::DWGPROPS_SELECTOR
            | super::commands::UNITS_SELECTOR
            | super::commands::DASH_UNITS_SELECTOR
            | super::sysvdlg_dialog::SYSVDLG_SELECTOR
            | super::commands::ACADINFO_SELECTOR => self.utility_argument(selector, argument, text),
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
            super::commands::XCLIP_SELECTOR => self.xclip_argument(argument, text),
            // `CLIP <RECT|POLY|ON|OFF|DELETE …>`: the generic boundary form over
            // the same image/block clip models. `CLIPIT` takes no argument (its
            // input is the selection), so it never reaches this dispatch.
            super::commands::CLIP_SELECTOR => self.clip_argument(argument, text),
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
            // `EXPORT <TOKEN>` (ADR-0052): the token fixes the writer (and the
            // picker's suggested extension) for one interaction; the chosen
            // target's extension is still the authority.
            super::commands::EXPORT_SELECTOR => self.export_argument(argument, text),
            // The 2026-11-07 view batch: named views and the camera direction.
            // `-VIEW` normalises to `VIEW` before this dispatch, so it lands on
            // the same arm.
            super::commands::VIEW_SELECTOR => self.view_state_argument(argument, text),
            super::commands::VIEWGO_SELECTOR => self.view_go_argument(argument, text),
            // `PAINT <material>`: the SketchUp paint bucket over the selection.
            super::commands::PAINT_SELECTOR => self.paint_argument(argument, text),
            // `SCENE <option>`: persisted scenes (SketchUp pages).
            super::commands::SCENE_SELECTOR => self.scene_argument(argument, text),
            // `SOFTENEDGES [<angle>]`: the SketchUp soften-edges display write.
            super::commands::SOFTENEDGES_SELECTOR => self.softenedges_argument(argument, text),
            // `PROTRACTOR GUIDE`: the guide mode is a named refusal (the bare
            // selector is a measurement selector and never reaches this arm).
            super::commands::PROTRACTOR_SELECTOR => self.protractor_argument(argument, text),
            // `INSERT <name>` / `BLOCK <name>`: start the capture with a pending
            // block name.
            super::commands::INSERT_SELECTOR => self.insert_argument(argument, text),
            super::commands::BLOCK_SELECTOR => self.block_argument(argument, text),
            // `FLIP X|Y|Z`: the SketchUp in-place axis flip.
            super::commands::FLIP_SELECTOR => self.flip_argument(argument, text),
            // `GUIDE [LIST|CLEAR]`: construction-guide management.
            super::commands::GUIDE_SELECTOR => self.guide_argument(argument, text),
            // `MATERIAL <name> ...`: one material-table edit.
            super::commands::MATERIAL_SELECTOR => self.material_argument(argument, text),
            // `DIST GUIDE`: the Tape Measure's guide mode.
            super::commands::DIST_SELECTOR => self.dist_argument(argument, text),
            // `SECTIONPLANE ...`: the persisted section plane.
            super::commands::SECTIONPLANE_SELECTOR => self.section_argument(argument, text),
            // `GEOMCONSTRAINT <kind>`: the shared 2D sketch solver.
            "GEOMCONSTRAINT" => self.geomconstraint_argument(argument, text),
            // `DIMCONSTRAINT <length>`: one driving dimension.
            "DIMCONSTRAINT" => self.dimconstraint_argument(argument, text),
            "INSERTCOMPONENT" => self.insertcomponent_argument(argument, text),
            "MATE" => self.mate_argument(argument, text),
            "DRAWTITLE" => self.drawtitle_argument(argument, text),
            "DRAWDIM" => self.drawdim_argument(argument, text),
            "FEATUREEDIT" => self.featureedit_argument(argument, text),
            "FEATURESUPPRESS" => self.feature_suppress_argument(argument, text, true),
            "FEATUREUNSUPPRESS" => self.feature_suppress_argument(argument, text, false),
            "DRAWVIEW" => self.drawview_argument(argument, text),
            "SECTIONVIEW" => self.sectionview_argument(argument, text),
            "DETAILVIEW" => self.detailview_argument(argument, text),
            "DRAWNOTE" => self.drawnote_argument(argument, text),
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
            "BOMTEMPLATE" => self.bomtemplate_argument(argument, text),
            "BOMTEMPLATESAVE" => self.bomtemplatepreset_argument("SAVE", argument, text),
            "BOMTEMPLATEAPPLY" => self.bomtemplatepreset_argument("APPLY", argument, text),
            "BOMTEMPLATEDELETE" => self.bomtemplatepreset_argument("DELETE", argument, text),
            // `EDGECOLOR DEFAULT|<r> <g> <b>`: session body edge colour.
            super::commands::EDGECOLOR_SELECTOR => self.edge_color_argument(argument, text),
            // `CAMERA TWO-POINT|WALK`: named refusals (the bare selector is a
            // capture and never reaches this arm).
            super::commands::CAMERA_SELECTOR => self.camera_argument(argument, text),
            // `WALK <distance>` / `LOOKAROUND <yaw> <pitch>`: typed navigation.
            super::commands::WALK_SELECTOR => self.walk_argument(argument, text),
            super::commands::LOOKAROUND_SELECTOR => self.lookaround_argument(argument, text),
            // `TEXT3D <x> <y> <z> <height> <extrusion> <text>`: the extruded
            // glyph mesh command.
            super::commands::TEXT3D_SELECTOR => self.text3d_argument(argument, text),
            // `SHADOWS`/`FOG`: the per-document display record.
            super::commands::SHADOWS_SELECTOR => self.shadows_argument(argument, text),
            super::commands::FOG_SELECTOR => self.fog_argument(argument, text),
            super::commands::NEWVIEW_SELECTOR => self.newview_argument(argument, text),
            super::commands::VPOINT_SELECTOR => self.vpoint_argument(argument, text),
            // The 2026-11-07 layout/viewport batch typed forms, including the
            // real `PAGESETUP`/`PSETUPIN` page-setup writes. Each dash spelling
            // is its own extended selector and shares this grammar.
            super::commands::LAYOUT_SELECTOR
            | super::commands::LAYOUTMERGE_SELECTOR
            | super::commands::LAYOUTWIZARD_SELECTOR
            | super::commands::PAGESETUP_SELECTOR
            | super::commands::DASH_PAGESETUP_SELECTOR
            | super::commands::PSETUPIN_SELECTOR
            | super::commands::DASH_PSETUPIN_SELECTOR
            | super::commands::VPORTS_SELECTOR
            | super::commands::VPCLIP_SELECTOR
            | super::commands::VPSCALE_SELECTOR
            | super::commands::LAYVPI_SELECTOR
            | super::commands::ALIGNSPACE_SELECTOR
            | super::commands::VPSYNC_SELECTOR => self.layout_argument(selector, argument, text),
            // `MVIEW <minx> <miny> <maxx> <maxy>` carries a two-corner point
            // payload, so it takes its own typed path.
            super::commands::MVIEW_SELECTOR => self.mview_argument(argument, text),

            // `DIMSPACE <spacing>`: the explicit positive row pitch rides the
            // payload; a bare `DIMSPACE` keeps the name-only Auto form.
            DIMSPACE_SELECTOR => self.dimspace_argument(argument, text),

            // The named style tables (`STYLE`/`-STYLE`/`MLEADERSTYLE`).
            super::commands::STYLE_SELECTOR
            | super::commands::DASH_STYLE_SELECTOR
            | super::commands::MLEADERSTYLE_SELECTOR => {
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
            | VSCURRENT_SELECTOR
            | IBL_SELECTOR
            | WIPEOUTFRAME_SELECTOR
            | CVPORT_SELECTOR
            | ELEV_SELECTOR
            | FSMODE_SELECTOR
            | COLOR_SELECTOR
            | DASH_COLOR_SELECTOR
            | LINETYPE_SELECTOR => self.extras_argument(selector, argument, text),
            // The 2026-11-12 SHAPE family: SHAPE creation, the MINSERT block
            // array and the ADDSELECTED copy-of-type form.
            super::commands::SHAPE_SELECTOR
            | super::commands::MINSERT_SELECTOR
            | super::commands::ADDSELECTED_SELECTOR => {
                self.shape_block_argument(selector, argument, text)
            }
            // The 2026-11-12 MULTILEADER edits, the MLEDIT two-LINE subset and the
            // TOLERANCE frame. Each payload rides the existing selection. `MLEADER`
            // joins them: its typed line is the *creation* form (four coordinates,
            // the text last and the optional DOGLEG/DOGLEGANGLE/ATTACH prefix).
            super::commands::MLEDIT_SELECTOR
            | super::commands::DASH_MLEDIT_SELECTOR
            | super::commands::MLEADER_SELECTOR
            | super::commands::MLEADERALIGN_SELECTOR
            | super::commands::MLEADEREDIT_SELECTOR
            | super::commands::TOLERANCE_SELECTOR => {
                self.mleader_argument(selector, argument, text)
            }
            // The 2026-11 P3 option batch: the payloads already exist, only the
            // typed argument grammar/dispatch was missing.
            OVERKILL_SELECTOR | REVCLOUD_SELECTOR | WIPEOUT_SELECTOR | TEXTMASK_SELECTOR
            | TXT2MTXT_SELECTOR => self.payload_option_argument(selector, argument, text),
            // The bounded in-place block edit's option lines: `REFSET ADD|REMOVE`
            // and `REFCLOSE SAVE|DISCARD` (case-insensitive). A bare `REFSET` is
            // the application's ADD default; a bare `REFCLOSE` needs an option.
            super::commands::REFSET_SELECTOR => self.refset_argument(argument, text),
            super::commands::REFCLOSE_SELECTOR => self.refclose_argument(argument, text),
            // The paper-space/session/point-style typed forms: `VPLAYER`,
            // `MVSETUP`, `APERTURE`, `PTYPE` and `REVCLOUDPROPERTIES`.
            super::commands::VPLAYER_SELECTOR
            | super::commands::MVSETUP_SELECTOR
            | super::commands::APERTURE_SELECTOR
            | super::commands::PTYPE_SELECTOR
            | super::commands::REVCLOUDPROPERTIES_SELECTOR
            | super::commands::SPACETRANS_SELECTOR => self.paper_argument(selector, argument, text),

            // The ADR-0056 action-recorder lines. `CadSession::command` already
            // intercepts them before this dispatch; this arm keeps a direct
            // `argument_command` call total instead of hitting the debug assert.
            super::action_recorder::ACTRECORD_SELECTOR
            | super::action_recorder::ACTSTOP_SELECTOR
            | super::action_recorder::DASH_ACTSTOP_SELECTOR
            | super::action_recorder::ACTUSERINPUT_SELECTOR
            | super::action_recorder::ACTUSERMESSAGE_SELECTOR
            | super::action_recorder::DASH_ACTUSERMESSAGE_SELECTOR
            | super::action_recorder::ACTMANAGER_SELECTOR => {
                match self.action_recorder_command(text) {
                    Some(outcome) => outcome,
                    None => self.refuse_argument(super::unsupported_command_reason(text)),
                }
            }

            // The session-only vocabulary controls. `CadSession::command`
            // intercepts them before this dispatch, so this arm only keeps the
            // typed path total (a direct `argument_command` call is still
            // answered by the same handler, never by a fabricated default).
            UNDEFINE_SELECTOR | REDEFINE_SELECTOR | ALIASEDIT_SELECTOR => {
                match self.vocabulary_command(text) {
                    Some(outcome) => outcome,
                    None => self.refuse_argument(super::unsupported_command_reason(text)),
                }
            }

            _ => {
                debug_assert_eq!(selector, ARGUMENT_SELECTOR);
                self.typed_argument_command(selector, argument, text)
            }
        }
    }

    /// Apply one typed `PDMODE <n>` / `PDSIZE <n>` line.
    ///
    /// | argument | behaviour |
    /// | --- | --- |
    /// | `PDMODE` whole number in `i16` (`0`, `3`, `35`, `-1`) | store the **raw** `$PDMODE` in the drawing header |
    /// | `PDSIZE` finite decimal (`2.5`, `0`, `-20`) | store the **raw** `$PDSIZE` in the drawing header (`> 0` absolute, `0` viewport-relative, `< 0` percent of the viewport height) |
    /// | anything else (`PDMODE 3.5`, `PDMODE 40000`, `PDMODE abc`, `PDSIZE NaN`, `PDSIZE 2 3`) | the stable [`super::invalid_pdmode_argument_reason`] / [`super::invalid_pdsize_argument_reason`], recorded in [`CadSession`]'s error; nothing changes |
    ///
    /// A bare `PDMODE`/`PDSIZE` never reaches this method: it has no argument, so
    /// it keeps the name-only payload refusal of the application layer (an
    /// explicit "needs one numeric argument" error, never a fabricated default).
    fn point_style_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let payload = if selector == PDMODE_SELECTOR {
            match super::parse_pdmode_argument(argument) {
                Some(mode) => CommandPayload::PointDisplayMode(mode),
                None => return self.refuse_argument(super::invalid_pdmode_argument_reason(text)),
            }
        } else {
            match super::parse_pdsize_argument(argument) {
                Some(size) => CommandPayload::PointDisplaySize(size),
                None => return self.refuse_argument(super::invalid_pdsize_argument_reason(text)),
            }
        };
        let id = if selector == PDMODE_SELECTOR {
            CommandId::SetPointDisplayMode
        } else {
            CommandId::SetPointDisplaySize
        };
        // Echo the admitted selector name (never the typed value), exactly like
        // the name-only path.
        self.core.record_command(selector);
        match self.core.command(id, payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Apply one typed line of the 2026-11-07 extras batch.
    ///
    /// The parser is the authority for syntax and range; the application layer
    /// re-validates every payload it receives. A refusal is recorded in
    /// [`CadSession`]'s error and changes nothing.
    fn extras_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let (id, payload) = match selector {
            PAN_SELECTOR => (
                CommandId::Pan,
                parse_pan_argument(argument)
                    .ok_or_else(|| invalid_extras_argument_reason(selector, text)),
            ),
            TRACE_SELECTOR => (
                CommandId::Trace,
                parse_trace_argument(argument)
                    .ok_or_else(|| invalid_extras_argument_reason(selector, text)),
            ),
            MOCORO_SELECTOR => (CommandId::Mocoro, parse_mocoro_argument(argument)),
            VIEWRES_SELECTOR => (CommandId::ViewRes, parse_viewres_argument(argument)),
            VSCURRENT_SELECTOR => (CommandId::VisualStyle, parse_vscurrent_argument(argument)),
            IBL_SELECTOR => (CommandId::Ibl, parse_ibl_argument(argument)),
            WIPEOUTFRAME_SELECTOR => (
                CommandId::WipeoutFrame,
                parse_wipeoutframe_argument(argument),
            ),
            CVPORT_SELECTOR => (CommandId::Cvport, parse_cvport_argument(argument)),
            // `ELEV <height>` / `FSMODE ON|OFF`: the two session tokens of the
            // create funnel and of `FS`. Both bare selectors are read-only
            // reports, so only their argument forms reach this dispatch.
            ELEV_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::Elev),
                parse_elev_argument(argument),
            ),
            FSMODE_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::FsMode),
                parse_fsmode_argument(argument),
            ),
            // `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> …`:
            // the typed line mirrors the payload the STRETCH planner already took.
            MSTRETCH_SELECTOR => (CommandId::MStretch, parse_mstretch_argument(argument)),
            // `COLOR <aci>|BYLAYER|BYBLOCK` (2026-11 Wave 10 token): one session
            // current-colour value, carried by the extended `Color` command. The
            // `-COLOR` prompt spelling is the same token, so both selectors ride
            // this one arm (only the echoed name differs, and it never carries
            // the typed value).
            COLOR_SELECTOR | DASH_COLOR_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::Color),
                parse_color_argument(argument),
            ),
            _ => {
                debug_assert_eq!(selector, LINETYPE_SELECTOR);
                (CommandId::Linetype, parse_linetype_argument(argument))
            }
        };
        let payload = match payload {
            Ok(payload) => payload,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.core.record_command(selector);
        match self.core.command(id, payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Record a stable argument refusal and return it (nothing changes).
    ///
    /// Shared by every typed-argument selector module (`point_style`, `space`).
    pub(super) fn refuse_argument(&self, reason: String) -> Result<(), String> {
        *self.error.borrow_mut() = Some(reason.clone());
        Err(reason)
    }
}

/// The stable refusal for an argument outside an extras selector's grammar.
fn invalid_extras_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported or malformed {selector} argument in `{}`: the typed form is documented in \
         the command contract; nothing was changed",
        text.trim()
    )
}
