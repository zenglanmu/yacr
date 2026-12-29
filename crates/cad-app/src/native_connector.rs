pub(crate) use framing::MemberKind;
pub(crate) use mep::MepKind;
pub(crate) use opening::OpeningKind;
pub(crate) use opening_slab::SlabOpeningHost;
pub(crate) use region::RegionKind;
pub(crate) use slab::SlabKind;

/// The unit token native-created BIM properties carry.
///
/// The document owns the display unit (`UNITS`); storing a measure type here
/// would claim an IFC/Revit declaration this command never made.
const NATIVE_CONNECTOR: &str = "native";
/// Longest accepted architecture element name, in characters.
const MAX_ELEMENT_NAME: usize = 64;
/// Largest absolute coordinate/thickness/height an architecture command accepts.
const MAX_ELEMENT_EXTENT: f64 = 1_000_000.0;
/// The declared default wall thickness (drawing units) the bare `WALL` uses.
const DEFAULT_WALL_THICKNESS: f64 = 0.2;
/// The declared default wall height (drawing units) the bare `WALL` uses.
const DEFAULT_WALL_HEIGHT: f64 = 3.0;

/// The `WALL` input for one captured baseline with the declared defaults.
///
/// Shared by the selected-LINE path, the interactive two-point capture and the
/// host's `DrawIntent::Wall` mapping, so the default thickness/height have one
/// authority and the three entry points cannot drift.
pub(crate) fn default_wall_input(start: Point3, end: Point3) -> WallInput {
    WallInput {
        start,
        end,
        thickness: DEFAULT_WALL_THICKNESS,
        height: DEFAULT_WALL_HEIGHT,
        name: None,
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// A finite, positive, bounded length.
pub(crate) fn validate_length(code: &str, what: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value <= 0.0 || value > MAX_ELEMENT_EXTENT {
        return Err(invalid(
            code,
            format!("{what} must be finite and in (0, {MAX_ELEMENT_EXTENT}], got {value}"),
        ));
    }
    Ok(value)
}

/// A finite point whose coordinates lie within the architecture extent bound.
pub(crate) fn require_point(point: Point3, marker: &str, what: &str) -> CadResult<()> {
    if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
        return Err(invalid(marker, format!("the {what} point is not finite")));
    }
    let bound = MAX_ELEMENT_EXTENT;
    if point.x.abs() > bound || point.y.abs() > bound || point.z.abs() > bound {
        return Err(invalid(
            marker,
            format!("the {what} point is outside ±{bound}"),
        ));
    }
    Ok(())
}

/// A non-empty, bounded, control-character-free name.
pub(crate) fn validate_name(code: &str, name: &str) -> CadResult<String> {
    let name = name.trim();
    if name.is_empty()
        || name.chars().count() > MAX_ELEMENT_NAME
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            code,
            format!(
                "{name:?} must be 1..={MAX_ELEMENT_NAME} characters without control characters"
            ),
        ));
    }
    Ok(name.to_string())
}

pub(crate) fn real_property(name: &str, value: f64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Real {
            value,
            ifc_type: None,
            unit: None,
        },
    }
}

pub(crate) fn text_property(name: &str, value: impl Into<String>) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Text(value.into()),
    }
}

fn pset(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.to_string(),
        properties,
    }
}

/// One natively-created BIM element: its category, name and declared psets.
pub(crate) fn native_element(category: &str, name: &str, psets: Vec<BimPropertySet>) -> BimElement {
    BimElement {
        category: Some(category.to_string()),
        name: Some(name.to_string()),
        source: BimSource {
            connector: NATIVE_CONNECTOR.to_string(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets,
        evidence: BimEvidence::Declared,
    }
}

/// Elevation tolerance used to associate a native element with a level.
///
/// The work plane, a selected LINE and a level's stored elevation are all
/// document-unit values produced by the same commands, so an exact match is
/// enough; the tolerance only absorbs a serialized f64 round trip.
pub(crate) const LEVEL_ASSOCIATION_TOLERANCE: f64 = 1e-6;

/// The native level whose elevation matches `z`, if one exists.
///
/// Imported `BimDefinition::Level` rows are deliberately not returned: they are
/// read-only definitions, not native datum entities, and `LEVELEDIT` cannot move
/// them. The caller stores the returned entity id in the element's `Level` pset.
pub(crate) fn native_level_at(
    drawing: &cad_db::DrawingDatabase,
    z: f64,
) -> Option<(EntityId, String, f64)> {
    let mut best: Option<(EntityId, String, f64, f64)> = None;
    for (id, element) in drawing.bim_elements() {
        if element.category.as_deref() != Some("level") {
            continue;
        }
        let (Some(name), Some(elevation)) = (
            element.pset_text("Level Data", "Name"),
            element.pset_real("Level Data", "Elevation"),
        ) else {
            continue;
        };
        let distance = (elevation - z).abs();
        if !distance.is_finite() || distance > LEVEL_ASSOCIATION_TOLERANCE {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|(_, _, _, best_distance)| distance < *best_distance)
        {
            best = Some((*id, name.to_string(), elevation, distance));
        }
    }
    best.map(|(id, name, elevation, _)| (id, name, elevation))
}

/// The `Level` pset an element created at elevation `z` should carry.
pub(crate) fn level_pset_for_z(
    drawing: &cad_db::DrawingDatabase,
    z: f64,
) -> Option<BimPropertySet> {
    let (id, name, elevation) = native_level_at(drawing, z)?;
    Some(pset(
        "Level",
        vec![
            text_property("Id", id.0.to_string()),
            text_property("Name", &name),
            real_property("BaseOffset", z - elevation),
        ],
    ))
}

/// Copy a host element's `Level` pset onto a hosted element (a door/window).
pub(crate) fn level_pset_from_element(element: &BimElement) -> Option<BimPropertySet> {
    let id = element.pset_text("Level", "Id")?;
    let name = element.pset_text("Level", "Name")?;
    let offset = element.pset_real("Level", "BaseOffset")?;
    Some(pset(
        "Level",
        vec![
            text_property("Id", id),
            text_property("Name", name),
            real_property("BaseOffset", offset),
        ],
    ))
}

/// The next free `<prefix> <n>` name for a category, counting stored elements.
pub(crate) fn auto_name(drawing: &cad_db::DrawingDatabase, category: &str, prefix: &str) -> String {
    let taken = drawing
        .bim_elements()
        .values()
        .filter(|element| element.category.as_deref() == Some(category))
        .count();
    format!("{prefix} {}", taken + 1)
}

/// One entity to insert, with its optional BIM identity and explicit type key.
pub(crate) struct ArchitectureEntry {
    pub(crate) geometry: SemanticGeometry,
    pub(crate) element: Option<BimElement>,
    pub(crate) type_key: Option<&'static str>,
}

impl ArchitectureEntry {
    pub(crate) fn new(geometry: SemanticGeometry) -> Self {
        Self {
            geometry,
            element: None,
            type_key: None,
        }
    }

    pub(crate) fn typed(geometry: SemanticGeometry, type_key: &'static str) -> Self {
        Self {
            geometry,
            element: None,
            type_key: Some(type_key),
        }
    }

    pub(crate) fn with_element(mut self, element: BimElement) -> Self {
        self.element = Some(element);
        self
    }
}

/// One plane text label (the room/grid/level annotation).
pub(crate) fn text_entry(position: Point3, text: String, height: f64) -> ArchitectureEntry {
    ArchitectureEntry::typed(
        SemanticGeometry::Text {
            text,
            position,
            style: cad_domain::StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Bottom,
            wrap_width: None,
            width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        "AcDbText",
    )
}
