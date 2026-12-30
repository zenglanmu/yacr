//! The document/view/selection projection behind `CadSession::snapshot`.
//!
//! Split out of `snapshot.rs` for the code-size gate. This is the same
//! controller read: it clones the authoritative drawing handle and projects the
//! current camera, selection, paper layouts, active space, drawing BOM and view
//! orientation. No state is stored or mutated here.

use std::sync::Arc;

use cad_db::DrawingDatabase;

use super::super::status::{
    CadActiveScaleStatus, CadBomColumn, CadBomDerivedColumn, CadBomRow, CadDrawingBom,
    CadMultilineStyleStatus, CadProjectInfoStatus, CadRevisionStatus, CadRuntimeAliasStatus,
    CadScaleStatus, CadSystemVariableStatus, CadTableCellFormatStatus, CadTableCellStatus,
    CadTableStyleRowStatus, CadTableStyleStatus, CadUcs,
};
use super::super::*;

/// Everything the status snapshot reads from the controller in one borrow.
pub(super) struct DrawingStatus {
    pub(super) drawing: Option<Arc<DrawingDatabase>>,
    pub(super) label: String,
    pub(super) camera: Option<CadCamera>,
    pub(super) selection: CadSelection,
    pub(super) layouts: Vec<CadLayoutTab>,
    pub(super) active_space: CadActiveSpace,
    pub(super) drawing_bom: Option<CadDrawingBom>,
    pub(super) revisions: Vec<CadRevisionStatus>,
    pub(super) view: Option<CadViewOrientation>,
    /// The active 2D viewport's plan range, or `None`.
    pub(super) view_range: Option<cad_domain::ViewRange>,
    /// The active UCS (work plane + display name + icon flag), or `None` without
    /// a document/viewport or when any basis component is non-finite.
    pub(super) ucs: Option<CadUcs>,
    /// The session-scoped named UCS rows.
    pub(super) named_ucs: Vec<CadNamedUcsStatus>,
    /// The drawing's stored annotation scales (`ACAD_SCALELIST`).
    pub(super) scales: Vec<CadScaleStatus>,
    /// The drawing's active annotation scale (`CANNOSCALE`), when set.
    pub(super) active_scale: Option<CadActiveScaleStatus>,
    /// The drawing's active project workset (`tables/worksets.json` active
    /// name), or `None` without a worksets record/document.
    pub(super) active_workset: Option<String>,
    /// The drawing's ordered project workset list (`tables/worksets.json`
    /// `worksets`), or `None` without a worksets record/document.
    pub(super) worksets: Option<Vec<String>>,
    /// The drawing's view-template names (`tables/view-templates.json` rows,
    /// sorted by name), or `None` without a view template table/document.
    pub(super) view_templates: Option<Vec<String>>,
    /// The drawing's view-filter names (`tables/view-filters.json` rows, sorted
    /// by name), or `None` without a view filter table/document.
    pub(super) view_filters: Option<Vec<String>>,
    /// The session's active view-filter names (sorted by name, unique), or
    /// `None` when no filter is active.
    pub(super) active_view_filters: Option<Vec<String>>,
    /// The drawing's keynote library (`tables/keynote-library.json` rows,
    /// sorted by key) as `key = text` entries, or `None` without a keynote
    /// library table/document.
    pub(super) keynote_library: Option<Vec<String>>,
    /// The drawing's stored project information
    /// (`tables/project-info.json`), or `None` without a project information
    /// record/document (or when every field is unset).
    pub(super) project_info: Option<CadProjectInfoStatus>,
    /// The drawing's global parameters (`tables/global-parameters.json` rows,
    /// sorted by name) as `name = value` entries, or `None` without a global
    /// parameter table/document.
    pub(super) global_parameters: Option<Vec<String>>,
    /// The drawing's active design option (`tables/design-options.json` active
    /// name), or `None` without a design options record/document.
    pub(super) active_design_option: Option<String>,
    /// The drawing's ordered design option list (`tables/design-options.json`
    /// `options`), or `None` without a design options record/document.
    pub(super) design_options: Option<Vec<String>>,
    /// The session-only multiline style store rows, with the current flag.
    pub(super) multiline_styles: Vec<CadMultilineStyleStatus>,
    /// The durable runtime command aliases (`ALIASEDIT ADD`).
    pub(super) runtime_aliases: Vec<CadRuntimeAliasStatus>,
    /// The closed modelled system-variable set with live values/absent reasons.
    pub(super) system_variables: Vec<CadSystemVariableStatus>,
    /// The selected single TABLE's style snapshot, when one is selected.
    pub(super) table_style: Option<CadTableStyleStatus>,
    /// The table cell the user is pointing at, when the stored cell still
    /// belongs to the current single selection.
    pub(super) table_cell: Option<CadTableCellStatus>,
}

impl CadSession {
    pub(super) fn drawing_status(&self) -> DrawingStatus {
        let c = self.core.controller.borrow();
        let drawing = c.drawing();
        let label = c.document_name_hint.clone();
        let camera = c
            .application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .and_then(|viewport| viewport.camera.camera2d_params().ok())
            .and_then(camera_status);
        // The real current selection, read from the authoritative
        // controller each time the snapshot is built. Without a document
        // there is no property source, so only the real ref count travels
        // (never an omitted block and never fabricated rows).
        let selection = c
            .selection_properties()
            .map(|properties| CadSelection::from_properties(&properties))
            .unwrap_or_else(|_| CadSelection::refs_only(c.selection().len()));
        // One tab per **paper-space** layout, in the authoritative
        // descriptor order. The synthetic `LayoutId(0)` "Model" descriptor
        // is filtered out: model space is its own tab, represented by
        // `CadActiveSpace::Model`, not a paper sheet.
        let layouts: Vec<CadLayoutTab> = drawing
            .as_ref()
            .map(|database| {
                cad_app::render_scene::layout_descriptors(database.as_ref())
                    .into_iter()
                    .filter(|descriptor| descriptor.id.0 != 0)
                    .map(|descriptor| {
                        let title_fields =
                            cad_app::drawing_title_fields(database.as_ref(), descriptor.id)
                                .into_iter()
                                .map(|value| CadTitleField {
                                    field: value.field,
                                    value: value.value,
                                })
                                .collect();
                        let plot = database.plot_settings_for(descriptor.id);
                        let rotation = match plot.rotation {
                            cad_db::PlotRotation::None => 0,
                            cad_db::PlotRotation::Degrees90 => 90,
                            cad_db::PlotRotation::Degrees180 => 180,
                            cad_db::PlotRotation::Degrees270 => 270,
                        };
                        let provenance = match plot.provenance {
                            cad_db::PlotProvenance::Imported => "imported",
                            cad_db::PlotProvenance::Authored => "authored",
                            cad_db::PlotProvenance::DefaultPage { .. } => "default",
                        };
                        CadLayoutTab::new(
                            descriptor.id.0,
                            descriptor.name,
                            descriptor.supported,
                            descriptor.reason,
                            descriptor.viewport_count,
                        )
                        .with_title_fields(title_fields)
                        .with_paper(CadLayoutPaperStatus {
                            name: plot.paper_size_name,
                            width: plot.paper_width,
                            height: plot.paper_height,
                            scale_numerator: plot.scale_numerator,
                            scale_denominator: plot.scale_denominator,
                            rotation,
                            provenance: provenance.to_string(),
                            plot_device: plot.device_name,
                            plot_style: plot.plot_style_sheet,
                            plot_type: Some(cad_db::plot_type_token(plot.plot_type).to_string()),
                            margins: Some(CadPlotMargins {
                                left: plot.margins.left,
                                top: plot.margins.top,
                                right: plot.margins.right,
                                bottom: plot.margins.bottom,
                            }),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        // The session's real active space through the controller's pure
        // getter — the one projection point, never a UI-side "current tab".
        let active_space = CadActiveSpace::from_space_id(&c.active_space());
        let active_layout = match c.active_space() {
            cad_domain::SpaceId::Paper(layout) => Some(layout),
            _ => None,
        };
        let drawing_bom = c
            .session
            .drawing_bom
            .iter()
            .find(|table| Some(table.sheet) == active_layout)
            .map(|table| CadDrawingBom {
                sheet: table.sheet.0,
                rows: table
                    .rows
                    .iter()
                    .map(|row| CadBomRow {
                        item: row.item,
                        part: row.part.clone(),
                        quantity: row.quantity,
                        derived: c
                            .session
                            .bom_derived
                            .iter()
                            .filter_map(|column| {
                                column
                                    .value(row)
                                    .map(|value| (column.key.clone(), format!("{value:.2}")))
                            })
                            .collect(),
                        values: row.values.clone(),
                    })
                    .collect(),
                headers: table.template.headers.clone(),
                widths: table.template.widths,
                text_height: table.template.text_height,
                templates: c
                    .session
                    .bom_templates
                    .iter()
                    .map(|preset| preset.name.clone())
                    .collect(),
                derived_columns: c
                    .session
                    .bom_derived
                    .iter()
                    .map(|column| CadBomDerivedColumn {
                        key: column.key.clone(),
                        header: column.header.clone(),
                        width: cad_app::DEFAULT_DERIVED_WIDTH,
                        source: column.source.clone(),
                    })
                    .collect(),
                extra_columns: c
                    .session
                    .bom_columns
                    .iter()
                    .map(|column| CadBomColumn {
                        key: column.key.clone(),
                        header: column.header.clone(),
                        width: table
                            .template
                            .extra_widths
                            .get(&column.key)
                            .copied()
                            .unwrap_or(cad_app::DEFAULT_EXTRA_WIDTH),
                    })
                    .collect(),
                rollup: table.rollup,
                sources: table.sources.len(),
            });
        let revisions = c
            .session
            .revisions
            .iter()
            .map(|row| CadRevisionStatus {
                label: row.label.clone(),
                description: row.description.clone(),
                date: row.date.clone(),
                approved: row.approved.clone(),
            })
            .collect();
        // The current view's real orientation: the host's observation mode,
        // the camera's real projection and its world basis. Only a fully
        // finite basis is reported; otherwise `null` (never a fabricated
        // orientation). A 2D plan view is a real orthographic camera, so it
        // reports its basis like any other view.
        let view = c
            .application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .and_then(|viewport| {
                let finite = |point: cad_domain::Point3| {
                    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
                };
                let camera = viewport.camera;
                if !(finite(camera.eye) && finite(camera.target) && finite(camera.up)) {
                    return None;
                }
                let mode = match viewport.view_mode.kind() {
                    cad_app::ProjectionKind::TwoD => "2d",
                    cad_app::ProjectionKind::ThreeD => "3d",
                };
                let projection = match camera.projection {
                    cad_app::Projection::Orthographic { .. } => "orthographic",
                    cad_app::Projection::Perspective { .. } => "perspective",
                };
                Some(CadViewOrientation {
                    mode: mode.to_string(),
                    projection: projection.to_string(),
                    eye: [camera.eye.x, camera.eye.y, camera.eye.z],
                    target: [camera.target.x, camera.target.y, camera.target.z],
                    up: [camera.up.x, camera.up.y, camera.up.z],
                })
            });
        // The plan range belongs to the 2D observation only; a stored value in 3D
        // never reports as active.
        let view_range = c
            .application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .and_then(|viewport| {
                (viewport.view_mode.kind() == cad_app::ProjectionKind::TwoD)
                    .then_some(viewport.view_range)
                    .flatten()
            });
        // The active UCS: projected from the active viewport's authoritative
        // work plane plus the session's current name and icon flag. No
        // document/viewport or a non-finite basis reports `None` (never a
        // fabricated default).
        let ucs = drawing.as_ref().and_then(|_| {
            let viewport = c.application.workspace.viewports.get(&c.viewport_id)?;
            let plane = viewport.work_plane;
            let finite = |point: cad_domain::Point3| {
                point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
            };
            let normal = plane.normal()?;
            if !(finite(plane.origin) && finite(plane.u) && finite(plane.v) && finite(normal)) {
                return None;
            }
            Some(CadUcs {
                name: c.session.ucs.current_name().to_string(),
                origin: [plane.origin.x, plane.origin.y, plane.origin.z],
                x_axis: [plane.u.x, plane.u.y, plane.u.z],
                y_axis: [plane.v.x, plane.v.y, plane.v.z],
                z_axis: [normal.x, normal.y, normal.z],
                icon_visible: c.session.drafting_extras.ucsicon(),
                work_plane_visible: c.session.view_extras.work_plane_visible(),
            })
        });
        let named_ucs = if drawing.is_some() {
            c.session
                .ucs
                .named()
                .iter()
                .filter_map(|row| {
                    let normal = row.plane.normal()?;
                    let origin = row.plane.origin;
                    let u = row.plane.u;
                    let v = row.plane.v;
                    if !(origin.x.is_finite()
                        && origin.y.is_finite()
                        && origin.z.is_finite()
                        && u.x.is_finite()
                        && u.y.is_finite()
                        && u.z.is_finite()
                        && v.x.is_finite()
                        && v.y.is_finite()
                        && v.z.is_finite()
                        && normal.x.is_finite()
                        && normal.y.is_finite()
                        && normal.z.is_finite())
                    {
                        return None;
                    }
                    Some(CadNamedUcsStatus {
                        name: row.name.clone(),
                        origin: [origin.x, origin.y, origin.z],
                        x_axis: [u.x, u.y, u.z],
                        y_axis: [v.x, v.y, v.z],
                        z_axis: [normal.x, normal.y, normal.z],
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        let scales = drawing
            .as_deref()
            .map(|database| {
                let mut stored: Vec<&cad_db::Scale> = database.scales().collect();
                stored.sort_by_key(|scale| scale.id.0);
                stored
                    .into_iter()
                    .filter_map(CadScaleStatus::from_scale)
                    .collect()
            })
            .unwrap_or_default();
        let active_scale = drawing
            .as_deref()
            .and_then(|database| database.active_annotation_scale())
            .and_then(CadActiveScaleStatus::from_active);
        let worksets_record = drawing.as_deref().and_then(|database| database.worksets());
        let active_workset = worksets_record
            .as_ref()
            .map(|worksets| worksets.active.clone());
        let worksets = worksets_record.map(|worksets| worksets.worksets);
        let view_templates = drawing
            .as_deref()
            .and_then(|database| database.view_templates())
            .map(|table| table.names());
        let view_filters = drawing
            .as_deref()
            .and_then(|database| database.view_filters())
            .map(|table| table.names());
        let active_view_filters = {
            let active = &c.session.active_view_filters;
            if active.is_empty() {
                None
            } else {
                let mut sorted = active.clone();
                sorted.sort();
                sorted.dedup();
                Some(sorted)
            }
        };
        let keynote_library = drawing
            .as_deref()
            .and_then(|database| database.keynote_library())
            .map(|table| table.listed_rows());
        let project_info = drawing
            .as_deref()
            .and_then(|database| database.project_info())
            .and_then(|info| CadProjectInfoStatus::from_project_info(&info));
        let global_parameters = drawing
            .as_deref()
            .and_then(|database| database.global_parameters())
            .map(|table| table.listed_rows());
        let design_options_record = drawing
            .as_deref()
            .and_then(|database| database.design_options());
        let active_design_option = design_options_record
            .as_ref()
            .map(|options| options.active.clone());
        let design_options = design_options_record.map(|options| options.options);
        let multiline_styles = if drawing.is_some() {
            let current = c.session.ml_styles.current_name().to_string();
            c.session
                .ml_styles
                .styles()
                .iter()
                .filter_map(|style| CadMultilineStyleStatus::from_style(style, &current))
                .collect()
        } else {
            Vec::new()
        };
        let runtime_aliases = self
            .runtime_command_aliases()
            .into_iter()
            .map(|(alias, command)| CadRuntimeAliasStatus { alias, command })
            .collect();
        let system_variables = match drawing.as_deref() {
            Some(database) => {
                let session = &c.session;
                cad_app::MODELLED_SYSTEM_VARIABLES
                    .iter()
                    .filter_map(|name| {
                        let watched = session.sysvar_monitor.contains(name);
                        let (value, kind, absent) =
                            match cad_app::modelled_system_variable(database, session, name)? {
                                cad_app::ModelledValue::Value(value, kind) => {
                                    (Some(value), Some(kind.to_string()), None)
                                }
                                cad_app::ModelledValue::Absent(reason) => {
                                    (None, None, Some(reason))
                                }
                            };
                        Some(CadSystemVariableStatus {
                            name: (*name).to_string(),
                            value,
                            kind,
                            absent,
                            watched,
                        })
                    })
                    .collect()
            }
            // No document: `VPLAYEROVERRIDES` is still a documented `0`
            // (there is no paper layout or current viewport to inspect), so it
            // is projected rather than omitted; every drawing-bound variable
            // stays absent with the empty projection.
            None => vec![CadSystemVariableStatus {
                name: "VPLAYEROVERRIDES".to_string(),
                value: Some("0".to_string()),
                kind: Some("integer".to_string()),
                absent: None,
                watched: c.session.sysvar_monitor.contains("VPLAYEROVERRIDES"),
            }],
        };
        let table_style = drawing.as_deref().and_then(|database| {
            let refs = c.session.selection.refs();
            if refs.len() != 1 {
                return None;
            }
            let reference = &refs[0];
            if reference.document != c.document_id
                || !reference.instance.0.is_empty()
                || reference.sub_element.is_some()
            {
                return None;
            }
            let entity = database.entity(reference.entity)?;
            let cad_domain::SemanticGeometry::Table(table) = &entity.geometry else {
                return None;
            };
            let style = table.style();
            Some(CadTableStyleStatus {
                table_id: entity.id.0.to_string(),
                name: style.name.clone(),
                description: style.description.clone(),
                horizontal_margin: style.horizontal_margin,
                vertical_margin: style.vertical_margin,
                data_row: CadTableStyleRowStatus::from_row(&style.data_row()),
                title_row: style
                    .title_row
                    .as_ref()
                    .map(CadTableStyleRowStatus::from_row),
                header_row: style
                    .header_row
                    .as_ref()
                    .map(CadTableStyleRowStatus::from_row),
                title_suppressed: style.title_suppressed,
                header_suppressed: style.header_suppressed,
                direction: style.direction.label().to_string(),
            })
        });
        // The current table cell: the host's stored pick, re-validated here
        // against the **current** single selection and the live grid. Replacing
        // the selection drops it, so a window selection of the same table cannot
        // resurrect an address nobody pointed at; a grid that can no longer hold
        // the stored address drops it too, never a clamped neighbour.
        let table_cell = drawing.as_deref().and_then(|database| {
            let cell = c.session.table_cell()?;
            let refs = c.session.selection.refs();
            let [reference] = refs else {
                return None;
            };
            if reference.document != c.document_id
                || !reference.instance.0.is_empty()
                || reference.sub_element.is_some()
                || reference.entity != cell.entity
            {
                return None;
            }
            let entity = database.entity(reference.entity)?;
            let cad_domain::SemanticGeometry::Table(table) = &entity.geometry else {
                return None;
            };
            let rows = u32::try_from(table.rows().len()).ok()?;
            let cols = u32::try_from(table.columns().len()).ok()?;
            if cell.row == 0 || cell.column == 0 || cell.row > rows || cell.column > cols {
                return None;
            }
            let picked = table.cell((cell.row - 1) as usize, (cell.column - 1) as usize)?;
            let state = picked.state.bits();
            Some(CadTableCellStatus {
                entity_id: entity.id.0.to_string(),
                row: cell.row,
                col: cell.column,
                rows: Some(rows),
                cols: Some(cols),
                state: (state != 0).then_some(state),
                format: CadTableCellFormatStatus {
                    data_type: picked.format.data_type.clone(),
                    unit_type: picked.format.unit_type.clone(),
                    format_string: picked.format.format_string.clone(),
                },
            })
        });
        DrawingStatus {
            drawing,
            label,
            camera,
            selection,
            layouts,
            active_space,
            drawing_bom,
            revisions,
            view,
            view_range,
            ucs,
            named_ucs,
            scales,
            active_scale,
            active_workset,
            worksets,
            view_templates,
            view_filters,
            active_view_filters,
            keynote_library,
            project_info,
            global_parameters,
            active_design_option,
            design_options,
            multiline_styles,
            runtime_aliases,
            system_variables,
            table_style,
            table_cell,
        }
    }
}
