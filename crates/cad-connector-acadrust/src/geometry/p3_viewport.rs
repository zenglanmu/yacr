
pub(crate) fn p3(v: acadrust::Vector3) -> Point3 {
    Point3 {
        x: v.x,
        y: v.y,
        z: v.z,
    }
}

/// Stable importer diagnostics for paper-viewport state this build cannot store.
pub(crate) mod viewport_reason {
    /// A DXF 331 frozen-layer handle resolves to no layer table record.
    pub const FROZEN_LAYER_UNRESOLVED: &str = "import.viewport_frozen_layer_unresolved";
    /// A per-viewport plot style sheet is present but not modeled.
    pub const STYLE_SHEET_UNSUPPORTED: &str = "import.viewport_style_sheet_unsupported";
    /// A per-viewport layer color override is present but not modeled.
    pub const LAYER_COLOR_OVERRIDE_UNSUPPORTED: &str =
        "import.viewport_layer_color_override_unsupported";
    /// A per-viewport layer linetype override is present but not modeled.
    pub const LAYER_LINETYPE_OVERRIDE_UNSUPPORTED: &str =
        "import.viewport_layer_linetype_override_unsupported";
    /// A per-viewport layer lineweight override is present but not modeled.
    pub const LAYER_LINEWEIGHT_OVERRIDE_UNSUPPORTED: &str =
        "import.viewport_layer_lineweight_override_unsupported";
    /// A per-viewport layer transparency override is present but not modeled.
    pub const LAYER_TRANSPARENCY_OVERRIDE_UNSUPPORTED: &str =
        "import.viewport_layer_transparency_override_unsupported";
    /// A hidden per-viewport layer-property record is present but not modeled.
    pub const LAYER_PROPERTY_OVERRIDE_UNSUPPORTED: &str =
        "import.viewport_layer_property_override_unsupported";
    /// A per-viewport override record targets no imported content viewport.
    pub const LAYER_OVERRIDE_UNRESOLVED: &str = "import.viewport_layer_override_unresolved";
}

/// One unmodeled per-viewport layer property override carried by the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewportPropertyOverrideKind {
    Color,
    Linetype,
    Lineweight,
    Transparency,
    /// A hidden `<base layer> @ <viewport handle>` layer table record (DWG).
    ShadowRecord,
}

impl ViewportPropertyOverrideKind {
    fn acad_kind(self) -> Option<acadrust::objects::KnownXRecordKind> {
        use acadrust::objects::KnownXRecordKind;
        match self {
            Self::Color => Some(KnownXRecordKind::LayerViewportColorOverride),
            Self::Linetype => Some(KnownXRecordKind::LayerViewportLinetypeOverride),
            Self::Lineweight => Some(KnownXRecordKind::LayerViewportLineweightOverride),
            Self::Transparency => Some(KnownXRecordKind::LayerViewportAlphaOverride),
            Self::ShadowRecord => None,
        }
    }

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Color => viewport_reason::LAYER_COLOR_OVERRIDE_UNSUPPORTED,
            Self::Linetype => viewport_reason::LAYER_LINETYPE_OVERRIDE_UNSUPPORTED,
            Self::Lineweight => viewport_reason::LAYER_LINEWEIGHT_OVERRIDE_UNSUPPORTED,
            Self::Transparency => viewport_reason::LAYER_TRANSPARENCY_OVERRIDE_UNSUPPORTED,
            Self::ShadowRecord => viewport_reason::LAYER_PROPERTY_OVERRIDE_UNSUPPORTED,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Color => "VP color",
            Self::Linetype => "VP linetype",
            Self::Lineweight => "VP lineweight",
            Self::Transparency => "VP transparency",
            Self::ShadowRecord => "hidden per-viewport layer-property record",
        }
    }
}

/// Recognize a DWG hidden per-viewport override layer name
/// (`<base layer> @ <decimal viewport handle>`), the storage acadrust preserves
/// verbatim in the layer table.
fn viewport_override_base_layer(name: &str) -> Option<&str> {
    let (base, viewport) = name.rsplit_once(" @ ")?;
    (!base.is_empty() && !viewport.is_empty() && viewport.bytes().all(|byte| byte.is_ascii_digit()))
        .then_some(base)
}

/// Every unmodeled per-viewport layer-property override in the source, keyed by
/// the decimal source handle of the viewport it applies to.
///
/// The four property kinds are read through acadrust's typed
/// `CadDocument::layer_viewport_overrides` (DXF/DWG extension-dictionary
/// `ADSK_XREC_LAYER_*_OVR` XRECORDs). DWG files may additionally carry hidden
/// `<base layer> @ <viewport handle>` layer records; those are reported too.
pub(crate) fn viewport_property_overrides(
    acad: &acadrust::CadDocument,
) -> std::collections::HashMap<u64, Vec<(String, ViewportPropertyOverrideKind)>> {
    let mut by_viewport: std::collections::HashMap<
        u64,
        Vec<(String, ViewportPropertyOverrideKind)>,
    > = std::collections::HashMap::new();
    for layer in acad.layers.iter() {
        if let Some((_base, viewport_handle)) = hidden_override_layer(&layer.name) {
            by_viewport.entry(viewport_handle).or_default().push((
                layer.name.clone(),
                ViewportPropertyOverrideKind::ShadowRecord,
            ));
        }
        for kind in [
            ViewportPropertyOverrideKind::Color,
            ViewportPropertyOverrideKind::Linetype,
            ViewportPropertyOverrideKind::Lineweight,
            ViewportPropertyOverrideKind::Transparency,
        ] {
            let Some(acad_kind) = kind.acad_kind() else {
                continue;
            };
            for (viewport, _value) in acad.layer_viewport_overrides(layer.handle, acad_kind) {
                if viewport.is_null() {
                    continue;
                }
                by_viewport
                    .entry(viewport.value())
                    .or_default()
                    .push((layer.name.clone(), kind));
            }
        }
    }
    by_viewport
}

/// Split a DWG hidden override layer name into `(base, viewport handle decimal)`.
fn hidden_override_layer(name: &str) -> Option<(&str, u64)> {
    viewport_override_base_layer(name)?;
    let (base, viewport) = name.rsplit_once(" @ ")?;
    let handle = viewport.parse::<u64>().ok()?;
    Some((base, handle))
}

/// Append a reason to a viewport's completeness, creating `Partial` when it was
/// still `Complete`/`Unverified`.
pub(crate) fn add_viewport_reason(completeness: &mut Completeness, reason: String) {
    match completeness {
        Completeness::Complete | Completeness::Unverified => {
            *completeness = Completeness::Partial(vec![reason]);
        }
        Completeness::Partial(reasons) | Completeness::Missing(reasons) => reasons.push(reason),
    }
}
/// The world-Z direction, for the common `(0, 0, 1)` extrusion.
#[cfg(test)]
pub(crate) fn world_z() -> Point3 {
    Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    }
}
/// Convert a paper-space VIEWPORT entity into a database [`PaperViewport`].
///
/// Returns `None` only for the sheet viewport (`id == 1`), which frames the
/// paper sheet itself rather than a model-space window. An off viewport is a
/// real viewport row: it is imported with [`PaperViewport::off`] set so the
/// display/plot rule hides its model content while its frame stays visible.
///
/// The clip is the boundary the file carries. Without a clip-boundary handle it
/// is the viewport's own paper rectangle (`center ± (width/2, height/2)`); with
/// one, [`read_clip_boundary`] resolves the referenced entity and stores that
/// polygon verbatim — a rectangle as its canonical four corners (the bytes the
/// rectangle-only reader stored) or an `N`-point simple polygon. A boundary this
/// build cannot represent keeps the rectangle **and** makes the viewport
/// `Partial` with a named refusal code, so the representation layer refuses it
/// instead of drawing a rectangle the file does not have. `model_to_paper`
/// is the real paper→model map
/// `model = (paper - paper_center) * model_per_paper + anchor`,
/// where `anchor` is the model point shown at the viewport centre, so the
/// representation layer recovers the view centre from the stored transform
/// (audit B22) even when the clip rectangle differs from the viewport
/// rectangle.
///
/// The anchor comes from the DXF *view centre* (group 12/22, DCS), not the
/// 3D `view_target` (group 17/27/37, WCS): QCAD and other writers put the real
/// 2D centre in 12/22 and leave 17/27/37 at `(0, 0, 0)`, so anchoring on
/// `view_target` degenerates every such viewport to "model origin at the
/// viewport centre". Only the anchor's z stays on `view_target.z`. Files that
/// populate just group 17 are kept working by a compatibility fallback: when
/// the view centre is exactly `(0, 0)` and the target's x/y is not, the
/// target's x/y become the anchor.
///
/// Exact only for a top/plan view with a representable boundary: a tilted view
/// direction, a view twist, a perspective projection or a clip boundary this
/// build cannot store is reported `Partial` with the specific reason. The
/// representation layer then refuses it with a stable code instead of drawing
/// model space wrong.
pub(crate) fn paper_viewport(
    v: &acadrust::entities::Viewport,
    acad: &acadrust::CadDocument,
) -> Option<PaperViewport> {
    if v.id == 1 {
        return None;
    }
    let mut reasons: Vec<String> = Vec::new();
    // VPCLIP stores its boundary as a separate entity. The file's own polygon is
    // stored verbatim; a boundary that cannot be represented is a named refusal
    // (never a squared-off or chorded approximation, and never a silent Partial
    // that a caller cannot see).
    let boundary = match read_clip_boundary(v, acad) {
        ClipBoundary::ViewportRectangle => None,
        ClipBoundary::Area(points) => Some(points),
        ClipBoundary::Refused(refusal) => {
            reasons.push(refusal.reason());
            None
        }
    };
    if !is_world_z(p3(v.view_direction)) {
        reasons.push("viewport view direction is not perpendicular to the paper plane".into());
    }
    if v.twist_angle.abs() > 1e-12 {
        reasons.push("viewport has a view twist".into());
    }
    if v.status.perspective {
        reasons.push("perspective viewport is not supported".into());
    }
    let view_height = v.view_height;
    let model_per_paper = if view_height.is_finite() && view_height.abs() > 1e-12 {
        view_height / v.height
    } else {
        reasons.push("viewport view_height is missing, zero or non-finite".into());
        0.0
    };
    let paper_center = p3(v.center);
    let view_center = p3(v.view_center);
    let view_target = p3(v.view_target);
    // DXF group 12/22 carries the 2D view centre (DCS); group 17/27/37 the 3D
    // WCS target. QCAD leaves the target at the origin, so anchor on the view
    // centre and only fall back to the target for files that populate just 17.
    let anchor = if view_center.x == 0.0
        && view_center.y == 0.0
        && (view_target.x != 0.0 || view_target.y != 0.0)
    {
        Point3 {
            x: view_target.x,
            y: view_target.y,
            z: view_target.z,
        }
    } else {
        Point3 {
            x: view_center.x,
            y: view_center.y,
            z: view_target.z,
        }
    };
    let finite = [paper_center, view_center, view_target]
        .iter()
        .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
        && v.width.is_finite()
        && v.height.is_finite();
    if !finite {
        reasons.push("viewport geometry is non-finite".into());
    }
    let half_w = v.width / 2.0;
    let half_h = v.height / 2.0;
    let clip = boundary.unwrap_or_else(|| {
        rectangle_corners(
            paper_center.x - half_w,
            paper_center.y - half_h,
            paper_center.x + half_w,
            paper_center.y + half_h,
        )
    });
    // A per-viewport plot style sheet has no typed model in `PaperViewport`;
    // report the source value by name instead of silently applying the default.
    let style_sheet = v.style_sheet.trim();
    if !style_sheet.is_empty() {
        reasons.push(format!(
            "{}: viewport plot style sheet {:?} is not stored by this build; the viewport keeps \
             the default plot style and the source value is reported, not applied",
            viewport_reason::STYLE_SHEET_UNSUPPORTED,
            style_sheet
        ));
    }
    // DXF group 331 (`Viewport.frozen_layers`) is the real VP Freeze state.
    // Each handle addresses a layer table record; the database stores that
    // layer's id with `true` in `layer_overrides`. A dangling handle is not
    // guessed or dropped: it is reported and makes the viewport `Partial`.
    let mut layer_overrides = std::collections::BTreeMap::new();
    for handle in &v.frozen_layers {
        if handle.is_null() {
            reasons.push(format!(
                "{}: frozen layer handle 0 is not a layer handle; the VP freeze override is \
                 reported, not applied",
                viewport_reason::FROZEN_LAYER_UNRESOLVED
            ));
            continue;
        }
        let Some((found_index, found_layer)) = acad
            .layers
            .iter()
            .enumerate()
            .find(|(_, layer)| layer.handle == *handle)
        else {
            reasons.push(format!(
                "{}: frozen layer handle {:X} resolves to no layer in the layer table; the VP \
                 freeze override is reported, not applied",
                viewport_reason::FROZEN_LAYER_UNRESOLVED,
                handle.value()
            ));
            continue;
        };
        let layer_index = match viewport_override_base_layer(&found_layer.name) {
            Some(base) => match acad
                .layers
                .iter()
                .position(|layer| layer.name.eq_ignore_ascii_case(base))
            {
                Some(index) => index,
                None => {
                    reasons.push(format!(
                        "{}: frozen layer handle {:X} names the per-viewport override record \
                         {:?}, but its base layer {:?} is absent from the layer table; the VP \
                         freeze override is reported, not applied",
                        viewport_reason::FROZEN_LAYER_UNRESOLVED,
                        handle.value(),
                        found_layer.name,
                        base
                    ));
                    continue;
                }
            },
            None => found_index,
        };
        layer_overrides.insert(cad_domain::LayerId(layer_index as u128), true);
    }
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = model_per_paper;
    matrix[1][1] = model_per_paper;
    matrix[0][3] = anchor.x - model_per_paper * paper_center.x;
    matrix[1][3] = anchor.y - model_per_paper * paper_center.y;
    matrix[2][3] = anchor.z;
    let completeness = if reasons.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial(reasons)
    };
    Some(PaperViewport {
        clip,
        model_to_paper: Transform3 { matrix },
        completeness,
        layer_overrides,
        // The frame link is filled by a post-entity pass once every source
        // handle has an imported entity id (the layout row is created before
        // the entity walk).
        frame: None,
        source_handle: None,
        // Both flags are real source status bits (DXF group 90): display
        // locked and hide-plot. They are stored as data; the plot rule and the
        // scale lock are applied by their consumers, not guessed here.
        locked: v.status.locked,
        hide_plot: v.status.hide_plot,
        // Display on/off comes from the explicit group-90 off bit (0x20000)
        // and the DXF group-68 status field (0 = off, -1 = on but not active,
        // positive = on/active stacking order). A viewport without a recorded
        // group-68 value falls back to the legacy on bit.
        off: viewport_is_off(v),
    })
}
/// Whether an imported viewport is switched off (`MVIEW OFF`).
///
/// The source carries the state in two places, and both are honoured:
///
/// * group 90 bit `0x20000` (`acadrust::ViewportStatusFlags::is_off`) is the
///   explicit "turns the viewport off" flag and wins over the legacy on bit;
/// * DXF group 68 (`acadrust::Viewport::dxf_status`) is `0` for off, `-1` for
///   on but not active (off-screen or over `$MAXACTVP`), and a positive value
///   for on/active with the viewport's stacking order.
///
/// A file without a recorded group-68 value (in-memory viewport, format without
/// the field) uses the legacy group-90 `0x8000` on bit (`is_on`). `-1` is
/// **not** off: the viewport is on and only inactive, so its stored state keeps
/// `off = false`.
pub(crate) fn viewport_is_off(v: &acadrust::entities::Viewport) -> bool {
    if v.status.is_off {
        return true;
    }
    match v.dxf_status {
        Some(0) => true,
        Some(_) => false,
        None => !v.status.is_on,
    }
}
/// Whether a viewport carries a shade-plot or render-mode value this build
/// cannot store (minor 67 stores no per-viewport shade plot).
///
/// The importer reports this by name instead of silently dropping it. The
/// default viewport fields (`shade_plot_mode == 0`, `render_mode ==
/// Wireframe2D`, null handles) are the pre-existing 2D wireframe state and
/// need no report. `hidden`/`rendered`/visual-style selections are not faked as
/// wireframe output.
pub(crate) fn viewport_shade_plot_unsupported(v: &acadrust::entities::Viewport) -> bool {
    v.shade_plot_mode != 0
        || v.render_mode != acadrust::entities::ViewportRenderMode::Wireframe2D
        || !v.shade_plot_handle.is_null()
        || !v.visual_style_handle.is_null()
}
/// True when an extrusion/direction is parallel to the world Z axis.
///
/// A zero vector is treated as world Z: acadrust defaults an absent normal to
/// `UNIT_Z`, and a degenerate normal has no other meaningful plane.
pub(crate) fn is_world_z(normal: Point3) -> bool {
    let n = cad_geometry::normalize(normal);
    n.x.abs() <= 1e-9 && n.y.abs() <= 1e-9
}
/// True when the extrusion is the world Z axis pointing *down*.
///
/// The OCS that `(0, 0, -1)` defines is the x-mirror of world XY: the
/// arbitrary-axis frame is `ax = -X`, `ay = +Y`, `az = -Z`, so an OCS point
/// `(x, y)` at elevation `e` lands at `(-x, y, -e)`. The identity fast path is
/// therefore only valid for `+Z`.
pub(crate) fn is_negative_world_z(normal: Point3) -> bool {
    is_world_z(normal) && cad_geometry::normalize(normal).z < 0.0
}
/// Map a 2D OCS (object coordinate system) point to WCS.
///
/// A 2D polyline's vertices live in the plane defined by its extrusion
/// (`normal`); `elevation` offsets the plane along that normal. The AutoCAD
/// arbitrary-axis algorithm supplies the in-plane axes. The previous importer
/// ignored the extrusion and used `(x, y, elevation)` for every polyline,
/// treating a tilted OCS entity as if it were flat on the WCS XY plane.
pub(crate) fn ocs_to_wcs(normal: Point3, elevation: f64, x: f64, y: f64) -> Point3 {
    let (ax, ay, az) = arbitrary_axis(normal);
    cad_geometry::add(
        cad_geometry::scale(az, elevation),
        cad_geometry::add(cad_geometry::scale(ax, x), cad_geometry::scale(ay, y)),
    )
}
/// Normalise a 2D polyline's OCS vertices to WCS.
pub(crate) fn polyline_ocs_points(
    normal: Point3,
    elevation: f64,
    vertices: impl IntoIterator<Item = (f64, f64)>,
) -> Vec<Point3> {
    if is_world_z(normal) && !is_negative_world_z(normal) {
        // Fast/identity path: the common drawing keeps `z = elevation` exactly.
        return vertices
            .into_iter()
            .map(|(x, y)| Point3 { x, y, z: elevation })
            .collect();
    }
    vertices
        .into_iter()
        .map(|(x, y)| ocs_to_wcs(normal, elevation, x, y))
        .collect()
}
/// Bulges matching the vertices returned by [`polyline_ocs_points`].
///
/// A `-Z` extrusion mirrors the OCS plane, and a mirror reverses the direction
/// of every arc: with the vertices already mirrored, each bulge's sign must
/// flip as well, or the arc bows to the side the unmirrored file used.
pub(crate) fn polyline_ocs_bulges(normal: Point3, bulges: &[f64]) -> Vec<f64> {
    if is_negative_world_z(normal) {
        bulges.iter().map(|b| -b).collect()
    } else {
        bulges.to_vec()
    }
}
/// Map a TEXT-family insertion point and rotation from its OCS to world XY.
///
/// A single-line TEXT stores its alignment point in OCS (DXF group 10) and its
/// rotation in the OCS plane; `+Z` is already world XY. A `-Z` extrusion
/// mirrors that plane, so the world point mirrors `x`/`z` and the baseline
/// angle becomes `PI - rotation` (the mirror of a direction).
///
/// The planar text domain stores no extrusion normal, so a tilted (non-Z)
/// extrusion is left untouched here: representing it would need a domain
/// change, not an import-only mapping.
pub(crate) fn text_ocs_placement(normal: Point3, position: Point3, rotation: f64) -> (Point3, f64) {
    if is_negative_world_z(normal) {
        (
            ocs_to_wcs(normal, position.z, position.x, position.y),
            std::f64::consts::PI - rotation,
        )
    } else {
        (position, rotation)
    }
}
