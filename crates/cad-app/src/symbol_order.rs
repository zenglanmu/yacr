
/// The symbol run sits above notes (`800`) and below the BOM table (`1000`).
pub(crate) const SYMBOL_ORDER: i64 = 810;
/// The balloon/datum/feature-control text height on paper.
pub(crate) const SYMBOL_TEXT_HEIGHT: f64 = 3.0;
/// Paper `draw_order` of the optional balloon leader line: directly above the
/// circle/text band (`810`) and below the weld-symbol leader band (`890`).
pub(crate) const BALLOON_LEADER_ORDER: i64 = 811;
/// First paper `draw_order` of the two V arrowhead legs (812 then 813).
pub(crate) const BALLOON_ARROW_ORDER: i64 = 812;
/// The datum-feature square side (paper millimetres).
const DATUM_FRAME: f64 = 6.0;
/// Paper `draw_order` of the optional datum-feature leader line: directly
/// above the balloon leader band (`811..=813`) and below the weld-symbol
/// leader band (`890`).
const DATUM_LEADER_ORDER: i64 = 821;
/// First paper `draw_order` of the datum feature's two V arrowhead legs (822
/// then 823).
const DATUM_ARROW_ORDER: i64 = 822;
/// Paper `draw_order` of the optional geom-tol leader line: directly above the
/// datum leader band (`821..=823`) and below the weld-symbol leader band (`890`).
const GEOMTOL_LEADER_ORDER: i64 = 831;
/// First paper `draw_order` of the geom-tol frame's two V arrowhead legs (832
/// then 833).
const GEOMTOL_ARROW_ORDER: i64 = 832;
/// Paper `draw_order` of the optional surface-finish leader line (above 831..=833, below 890).
const SURFACE_LEADER_ORDER: i64 = 841;
/// First paper `draw_order` of the surface-finish's two V arrowhead legs (842/843).
const SURFACE_ARROW_ORDER: i64 = 842;
/// Paper `draw_order` of the optional hole-callout leader line (above 841..=843, below 890).
const HOLECALLOUT_LEADER_ORDER: i64 = 851;
/// First paper `draw_order` of the hole-callout's two V arrowhead legs (852/853).
const HOLECALLOUT_ARROW_ORDER: i64 = 852;
/// The feature-control frame height (paper millimetres).
const GEOMTOL_HEIGHT: f64 = 5.0;
/// The minimum feature-control frame width (paper millimetres).
const GEOMTOL_MIN_WIDTH: f64 = 4.0;
/// The width one feature-control text character contributes.
const GEOMTOL_CHAR_WIDTH: f64 = 2.4;
/// The feature-control text cap.
const GEOMTOL_MAX_BYTES: usize = 128;
/// The surface-finish text cap.
const SURFACEFINISH_MAX_BYTES: usize = 64;
/// The hole-callout text cap.
const HOLECALLOUT_MAX_BYTES: usize = 128;
/// The shared height of the two new paper annotations (millimetres).
const CALLOUT_TEXT_HEIGHT: f64 = 3.5;
/// The surface-finish underline length and its offset below the text origin.
const SURFACEFINISH_UNDERLINE: f64 = 8.0;
const SURFACEFINISH_UNDERLINE_DROP: f64 = 1.2;
/// The hole-callout leader endpoint offset from the text origin.
const HOLECALLOUT_LEADER_END: (f64, f64) = (12.0, 8.0);

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

pub(crate) fn circle(id: EntityId, layout: LayoutId, x: f64, y: f64, radius: f64) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Circle {
            center: Point3 { x, y, z: 0.0 },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: SYMBOL_ORDER,
    }
}

pub(crate) fn line(id: EntityId, layout: LayoutId, start: (f64, f64), end: (f64, f64)) -> DbEntity {
    paper_line_at(id, layout, start, end, SYMBOL_ORDER)
}

pub(crate) fn centered_text(
    id: EntityId,
    layout: LayoutId,
    x: f64,
    y: f64,
    text: String,
) -> DbEntity {
    text_at(id, layout, x, y, text, SYMBOL_TEXT_HEIGHT)
}

fn text_at(id: EntityId, layout: LayoutId, x: f64, y: f64, text: String, height: f64) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Text {
            text,
            position: Point3 { x, y, z: 0.0 },
            style: StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Center,
            v_align: TextAlignV::Middle,
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: SYMBOL_ORDER,
    }
}
