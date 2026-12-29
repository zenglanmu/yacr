
/// The default note text height on paper (millimetres).
const NOTE_HEIGHT: f64 = 3.5;
/// Largest accepted note text height on paper (millimetres).
const NOTE_MAX_HEIGHT: f64 = 1000.0;
/// Paper `draw_order` of the optional leader line: below the note TEXT (800)
/// and the symbol band (810), above the sheet frame rows.
const NOTE_LEADER_ORDER: i64 = 790;
/// First paper `draw_order` of the two V arrowhead legs (791 then 792).
const NOTE_ARROW_ORDER: i64 = 791;
/// Length of each arrowhead leg on paper (millimetres).
const NOTE_ARROW_LENGTH: f64 = 3.0;
/// Half of the V arrowhead opening (15°, so the two legs span 30°).
const NOTE_ARROW_HALF_ANGLE: f64 = std::f64::consts::PI / 12.0;
/// Smallest note-to-target distance (paper millimetres) that counts as distinct.
const NOTE_LEADER_MIN_DISTANCE: f64 = 1e-6;
/// The BOM table owns `draw_order >= 1000`; notes stay below it.
const NOTE_ORDER: i64 = 800;
/// Paper `draw_order` shared by the four optional border LINEs: above the
/// leader band (`790..=792`), below the note TEXT (`800`) and the symbol band
/// (`810`).
const NOTE_BORDER_ORDER: i64 = 795;
/// Default padding between the estimated text box and the border (paper
/// millimetres); an explicit `PADDING` overrides it.
const NOTE_BORDER_PADDING: f64 = 1.0;
/// Largest accepted explicit border padding on paper (millimetres).
const NOTE_MAX_PADDING: f64 = 1000.0;
/// Declared advance of one character in the border width estimate: every
/// character counts `0.7 × NOTE_HEIGHT`. There are no font metrics, so this is
/// a deterministic estimate, never a measured advance.
const NOTE_BORDER_WIDTH_FACTOR: f64 = 0.7;
const NOTE_MAX_BYTES: usize = 256;

/// Optional border outline style selected by
/// `DRAWNOTE BORDER [BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON]`.
/// The default/legacy `BORDER` form is [`BorderShape::Box`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderShape {
    Box,
    Circle,
    Triangle,
    Hexagon,
    Diamond,
    Pentagon,
}

/// The payload of one `DRAWNOTE` placement.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawNoteInput {
    pub x: f64,
    pub y: f64,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the note.
    pub leader: Option<[f64; 2]>,
    pub text: String,
    /// `true` writes four paper LINEs around the estimated text box.
    pub border: bool,
    /// Optional border outline style; `None` and `Some(BorderShape::Box)`
    /// both keep the legacy four-LINE rectangular border. It has no effect
    /// when `border` is `false`.
    pub border_shape: Option<BorderShape>,
    /// Optional text height on paper (millimetres); `None` keeps the default
    /// 3.5 mm. It must be finite and `0 < height <= 1000`.
    pub height: Option<f64>,
    /// Optional text rotation on paper (degrees); `None` keeps the default
    /// 0.0. It must be finite; stored as `angle.to_radians()` on the TEXT and
    /// on the border (four corners rotated about `(x, y)`), never on the
    /// leader geometry.
    pub angle: Option<f64>,
    /// Optional horizontal text alignment (`JUSTIFY LEFT|CENTER|RIGHT`);
    /// `None` and `Some(TextAlignH::Left)` both keep the legacy left-aligned
    /// geometry. It is stored as the TEXT `h_align` and anchors the border
    /// estimate: `CENTER` centers it on `x`, `RIGHT` ends it at `x`.
    pub justify: Option<TextAlignH>,
    /// Optional border padding on paper (millimetres); `None` keeps the
    /// default 1.0 mm. It must be finite and `0 <= padding <= 1000`; it only
    /// changes the four border LINEs (no border means it has no effect).
    pub padding: Option<f64>,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// One paper-space LINE on layer 0 (z = 0) with its own draw order.
fn paper_line(
    id: EntityId,
    layout: LayoutId,
    start: (f64, f64),
    end: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: start.0,
                y: start.1,
                z: 0.0,
            },
            end: Point3 {
                x: end.0,
                y: end.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

/// Rotate a point about `origin` by `rotation` (radians, counter-clockwise).
fn rotate_point(point: (f64, f64), origin: (f64, f64), rotation: f64) -> (f64, f64) {
    if rotation == 0.0 {
        return point;
    }
    let (sin, cos) = rotation.sin_cos();
    let dx = point.0 - origin.0;
    let dy = point.1 - origin.1;
    (
        origin.0 + dx * cos - dy * sin,
        origin.1 + dx * sin + dy * cos,
    )
}

/// Rotate a direction vector by `rotation` (radians, counter-clockwise).
fn rotate_vector(vector: (f64, f64), rotation: f64) -> (f64, f64) {
    if rotation == 0.0 {
        return vector;
    }
    let (sin, cos) = rotation.sin_cos();
    (
        vector.0 * cos - vector.1 * sin,
        vector.0 * sin + vector.1 * cos,
    )
}

/// Push the closed LINE loop through `vertices` (rotated about `origin` when
/// the angle is non-zero) in vertex order.
fn push_polygon(
    entities: &mut Vec<DbEntity>,
    candidate: &mut cad_db::DrawingDatabase,
    layout: LayoutId,
    vertices: &[(f64, f64)],
    origin: (f64, f64),
    rotation: f64,
) {
    for index in 0..vertices.len() {
        let start = rotate_point(vertices[index], origin, rotation);
        let end = rotate_point(vertices[(index + 1) % vertices.len()], origin, rotation);
        entities.push(paper_line(
            candidate.allocate_entity_id(),
            layout,
            start,
            end,
            NOTE_BORDER_ORDER,
        ));
    }
}
