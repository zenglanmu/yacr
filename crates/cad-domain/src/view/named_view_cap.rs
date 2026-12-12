#![allow(unused_imports, unused_macros)]
use super::*;

use crate::EntityId;

/// How many session-hidden top-level entities one named view may capture.
///
/// The same budget the scene snapshot uses: both rows are session-visibility
/// snapshots, and a document cannot carry more hidden ids than the renderer can
/// meaningfully hold.
pub const VIEW_HIDDEN_CAP: usize = 1024;

/// How many named views one document retains.
pub const NAMED_VIEW_CAP: usize = 32;
/// Longest accepted view name, in characters.
///
/// AutoCAD's symbol-table names are bounded; the command line already refuses an
/// empty name, and the table refuses an unbounded one so a persisted document
/// cannot carry an arbitrarily large name.
pub const MAX_NAMED_VIEW_NAME_CHARS: usize = 255;
/// A camera projection, persisted without the renderer type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewProjection {
    /// World units per logical pixel (the plan path).
    Orthographic { scale: f64 },
    /// Full vertical field of view, in radians.
    Perspective { vertical_fov_radians: f64 },
}
/// A camera, persisted without the renderer type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewCamera {
    pub eye: Point3,
    pub target: Point3,
    pub up: Point3,
    pub projection: ViewProjection,
}
/// One saved named view.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedView {
    /// Stored name, trimmed and non-empty.
    pub name: String,
    /// The camera the viewport showed at save time.
    pub camera: ViewCamera,
    /// Whether the viewport was in the 3D observation mode.
    pub is_3d: bool,
    /// The 2D camera a switch back to plan restores.
    pub saved_2d_camera: ViewCamera,
    /// The plan work plane at save time.
    pub work_plane: WorkPlane,
    /// The active drawing space at save time.
    pub space: SpaceId,
    /// The plan view range at save time, or `None` for a view written before
    /// view-range capture (or a 3D view).
    pub view_range: Option<super::ViewRange>,
    /// Session-hidden top-level model-space entities at save time (minor 61).
    ///
    /// `Some([])` is a real capture ("nothing was hidden") and restores by
    /// clearing the document's top-level hidden set; `None` is a view written
    /// before hidden capture and leaves the session hidden set untouched. Only
    /// whole top-level entities are stored (no INSERT instance paths and no
    /// sub-elements), matching what a row can address by id.
    pub hidden: Option<Vec<EntityId>>,
}
/// One named-view table row failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamedViewError {
    /// A stable marker plus a detail, ready for a `CadError`/snapshot error.
    Invalid(&'static str, String),
}
impl fmt::Display for NamedViewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NamedViewError::Invalid(marker, detail) => write!(formatter, "{marker}: {detail}"),
        }
    }
}
impl std::error::Error for NamedViewError {}
impl NamedView {
    /// Check the row before it is written or applied.
    ///
    /// Every refusal names the row and the field; nothing is clamped and no
    /// default camera is invented.
    pub fn validate(&self) -> CadResult<()> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAMED_VIEW_NAME_CHARS {
            return Err(CadError::InvalidInput(format!(
                "{}: `{}` is not a usable view name",
                markers::VIEW_NAME_INVALID,
                self.name
            )));
        }
        if name.chars().any(char::is_control) {
            return Err(CadError::InvalidInput(format!(
                "{}: `{name}` contains a control character",
                markers::VIEW_NAME_INVALID
            )));
        }
        validate_camera(&self.camera, &self.name)?;
        validate_camera(&self.saved_2d_camera, &self.name)?;
        validate_work_plane(&self.work_plane, &self.name)?;
        if let Some(range) = self.view_range {
            range.validate()?;
        }
        if let Some(hidden) = &self.hidden {
            if hidden.len() > VIEW_HIDDEN_CAP {
                return Err(CadError::InvalidInput(format!(
                    "{}: hidden has {} rows, over the {VIEW_HIDDEN_CAP}-row budget",
                    markers::VIEW_HIDDEN_INVALID,
                    hidden.len()
                )));
            }
            let mut seen = Vec::with_capacity(hidden.len());
            for entity in hidden {
                if entity.0 == 0 || u64::try_from(entity.0).is_err() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: entity {} is not a persistable id",
                        markers::VIEW_HIDDEN_INVALID,
                        entity.0
                    )));
                }
                if seen.contains(entity) {
                    return Err(CadError::InvalidInput(format!(
                        "{}: entity {} appears twice",
                        markers::VIEW_HIDDEN_INVALID,
                        entity.0
                    )));
                }
                seen.push(*entity);
            }
        }
        Ok(())
    }

    /// Encode one row.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("name".to_string(), Value::String(self.name.clone()));
        row.insert("camera".to_string(), camera_to_json(&self.camera));
        row.insert(
            "mode".to_string(),
            Value::String(if self.is_3d { "3d" } else { "2d" }.to_string()),
        );
        row.insert(
            "saved_2d_camera".to_string(),
            camera_to_json(&self.saved_2d_camera),
        );
        row.insert(
            "work_plane".to_string(),
            work_plane_to_json(self.work_plane),
        );
        row.insert("space".to_string(), space_to_json(&self.space));
        if let Some(range) = self.view_range {
            row.insert("view_range".to_string(), range.to_json());
        }
        if let Some(hidden) = &self.hidden {
            // `Some([])` is a real capture and stays on the row so a restore
            // clears the session hidden set; `None` omits the key.
            row.insert(
                "hidden".to_string(),
                Value::Array(
                    hidden
                        .iter()
                        .map(|entity| Value::from(u64::try_from(entity.0).unwrap_or(0)))
                        .collect(),
                ),
            );
        }
        Value::Object(row)
    }

    /// Decode one row strictly.
    pub fn from_json(value: &Value) -> Result<Self, NamedViewError> {
        let Value::Object(map) = value else {
            return Err(invalid("row", "expected a JSON object"));
        };
        let mut map = map.clone();
        let name = take_string(&mut map, "name")?;
        let camera = decode_camera(take(&mut map, "camera")?, "camera")?;
        let mode = take_string(&mut map, "mode")?;
        let is_3d = match mode.as_str() {
            "2d" => false,
            "3d" => true,
            other => {
                return Err(invalid(
                    "mode",
                    format!("expected \"2d\" or \"3d\", found {other:?}"),
                ))
            }
        };
        let saved_2d_camera = decode_camera(take(&mut map, "saved_2d_camera")?, "saved_2d_camera")?;
        let work_plane = decode_work_plane(take(&mut map, "work_plane")?)?;
        let space = decode_space(take(&mut map, "space")?)?;
        let view_range = map
            .remove("view_range")
            .map(|value| super::ViewRange::from_json(&value))
            .transpose()
            .map_err(|detail| invalid("view_range", detail))?;
        let hidden = match map.remove("hidden") {
            Some(Value::Array(rows)) => {
                let mut hidden = Vec::with_capacity(rows.len());
                for (index, row) in rows.iter().enumerate() {
                    let entity = row.as_u64().filter(|raw| *raw > 0).ok_or_else(|| {
                        invalid_hidden(format!("hidden[{index}]: expected a positive entity id"))
                    })?;
                    hidden.push(EntityId(u128::from(entity)));
                }
                Some(hidden)
            }
            Some(_) => {
                return Err(invalid_hidden(
                    "hidden: expected an array of entity ids".to_string(),
                ))
            }
            None => None,
        };
        if let Some(key) = map.keys().min() {
            return Err(invalid(
                "row",
                format!("unknown field {key:?} (this writer cannot preserve it)"),
            ));
        }
        let view = NamedView {
            name,
            camera,
            is_3d,
            saved_2d_camera,
            work_plane,
            space,
            view_range,
            hidden,
        };
        view.validate().map_err(|error| match error {
            CadError::InvalidInput(detail) if detail.starts_with(markers::VIEW_HIDDEN_INVALID) => {
                NamedViewError::Invalid(markers::VIEW_HIDDEN_INVALID, detail)
            }
            CadError::InvalidInput(detail) | CadError::Unsupported(detail) => {
                NamedViewError::Invalid(markers::VIEW_INVALID_CAMERA, detail)
            }
            other => NamedViewError::Invalid(markers::VIEW_INVALID_CAMERA, other.to_string()),
        })?;
        Ok(view)
    }
}
/// A bounded named-view table, newest last.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NamedViewTable {
    views: Vec<NamedView>,
}
impl NamedViewTable {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many views are retained.
    pub fn len(&self) -> usize {
        self.views.len()
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }

    /// The retained views in save order, oldest first.
    pub fn views(&self) -> impl Iterator<Item = &NamedView> + '_ {
        self.views.iter()
    }

    /// Resolve a name: exact match first, then a unique case-insensitive one.
    pub fn resolve(&self, name: &str) -> Option<&NamedView> {
        let name = name.trim();
        if let Some(found) = self.views.iter().find(|view| view.name == name) {
            return Some(found);
        }
        let mut matches = self
            .views
            .iter()
            .filter(|view| view.name.eq_ignore_ascii_case(name));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    /// Save (or replace, case-insensitively) one view and return whether an
    /// existing row was replaced.
    ///
    /// A replacement moves to the newest position. Adding a **new** name at
    /// [`NAMED_VIEW_CAP`] is [`markers::VIEW_CAP_EXCEEDED`] rather than an
    /// eviction, so a `VIEW SAVE` undo never has to resurrect a row the command
    /// silently dropped.
    pub fn save(&mut self, view: NamedView) -> Result<bool, NamedViewError> {
        let name = view.name.trim().to_string();
        if let Some(index) = self
            .views
            .iter()
            .position(|candidate| candidate.name.eq_ignore_ascii_case(&name))
        {
            self.views.remove(index);
            self.views.push(NamedView { name, ..view });
            return Ok(true);
        }
        if self.views.len() >= NAMED_VIEW_CAP {
            return Err(NamedViewError::Invalid(
                markers::VIEW_CAP_EXCEEDED,
                format!(
                    "`{name}` would be view {}, but the table holds at most {NAMED_VIEW_CAP} rows",
                    self.views.len() + 1
                ),
            ));
        }
        self.views.push(NamedView { name, ..view });
        Ok(false)
    }

    /// Remove one row, returning it when it existed.
    pub fn remove(&mut self, name: &str) -> Option<NamedView> {
        let name = name.trim();
        let index = self
            .views
            .iter()
            .position(|view| view.name.eq_ignore_ascii_case(name))?;
        Some(self.views.remove(index))
    }

    /// Encode every row, oldest first.
    pub fn to_json(&self) -> Vec<Value> {
        self.views.iter().map(NamedView::to_json).collect()
    }

    /// Decode a row table strictly (duplicates, cap and every row validated).
    pub fn from_json(rows: &[Value]) -> Result<Self, NamedViewError> {
        if rows.len() > NAMED_VIEW_CAP {
            return Err(NamedViewError::Invalid(
                markers::VIEW_TABLE_TOO_LARGE,
                format!(
                    "tables/views.json holds {} rows, over the {NAMED_VIEW_CAP}-row budget",
                    rows.len()
                ),
            ));
        }
        let mut table = NamedViewTable::new();
        for (index, row) in rows.iter().enumerate() {
            let view = NamedView::from_json(row)
                .map_err(|error| with_context(format!("row {index}"), error))?;
            if table
                .views
                .iter()
                .any(|candidate| candidate.name.eq_ignore_ascii_case(&view.name))
            {
                return Err(NamedViewError::Invalid(
                    markers::VIEW_DUPLICATE_NAME,
                    format!(
                        "row {index}: the name `{}` is stored more than once",
                        view.name
                    ),
                ));
            }
            table.views.push(view);
        }
        Ok(table)
    }
}
pub(crate) fn with_context(context: String, error: NamedViewError) -> NamedViewError {
    match error {
        NamedViewError::Invalid(marker, detail) => {
            NamedViewError::Invalid(marker, format!("{context}: {detail}"))
        }
    }
}
pub(crate) fn invalid(field: &str, detail: impl fmt::Display) -> NamedViewError {
    NamedViewError::Invalid(markers::VIEW_INVALID_CAMERA, format!("{field}: {detail}"))
}
/// A hidden-snapshot row failure keeps its own marker instead of the camera tag.
fn invalid_hidden(detail: impl fmt::Display) -> NamedViewError {
    NamedViewError::Invalid(markers::VIEW_HIDDEN_INVALID, detail.to_string())
}
pub(crate) fn take(map: &mut Map<String, Value>, key: &str) -> Result<Value, NamedViewError> {
    map.remove(key)
        .ok_or_else(|| invalid(key, "required field is missing"))
}
pub(crate) fn take_string(
    map: &mut Map<String, Value>,
    key: &str,
) -> Result<String, NamedViewError> {
    match take(map, key)? {
        Value::String(value) => Ok(value),
        _ => Err(invalid(key, "expected a string")),
    }
}
pub(crate) fn take_number(map: &mut Map<String, Value>, key: &str) -> Result<f64, NamedViewError> {
    json::decode_f64(&take(map, key)?).map_err(|error| invalid(key, error))
}
pub(crate) fn take_point(
    map: &mut Map<String, Value>,
    key: &str,
) -> Result<Point3, NamedViewError> {
    json::decode_point3(&take(map, key)?).map_err(|error| invalid(key, error))
}
pub(crate) fn validate_camera(camera: &ViewCamera, name: &str) -> CadResult<()> {
    for (label, point) in [
        ("eye", camera.eye),
        ("target", camera.target),
        ("up", camera.up),
    ] {
        for (axis, value) in [("x", point.x), ("y", point.y), ("z", point.z)] {
            if !value.is_finite() {
                return Err(CadError::InvalidInput(format!(
                    "{}: view `{name}` camera {label} has the non-finite {axis} {value}",
                    markers::VIEW_INVALID_CAMERA
                )));
            }
        }
    }
    let up_length =
        (camera.up.x * camera.up.x + camera.up.y * camera.up.y + camera.up.z * camera.up.z).sqrt();
    if up_length <= 1e-12 {
        return Err(CadError::InvalidInput(format!(
            "{}: view `{name}` camera up hint is the zero vector",
            markers::VIEW_INVALID_CAMERA
        )));
    }
    match camera.projection {
        ViewProjection::Orthographic { scale } => {
            if !scale.is_finite() || scale <= 0.0 {
                return Err(CadError::InvalidInput(format!(
                    "{}: view `{name}` orthographic scale must be finite and positive",
                    markers::VIEW_INVALID_PROJECTION
                )));
            }
        }
        ViewProjection::Perspective {
            vertical_fov_radians,
        } => {
            if !vertical_fov_radians.is_finite()
                || !(0.0..std::f64::consts::PI).contains(&vertical_fov_radians)
                || vertical_fov_radians <= 0.0
            {
                return Err(CadError::InvalidInput(format!(
                    "{}: view `{name}` perspective FOV must be finite and in (0, pi)",
                    markers::VIEW_INVALID_PROJECTION
                )));
            }
        }
    }
    Ok(())
}
pub(crate) fn validate_work_plane(plane: &WorkPlane, name: &str) -> CadResult<()> {
    for (label, point) in [("origin", plane.origin), ("u", plane.u), ("v", plane.v)] {
        for (axis, value) in [("x", point.x), ("y", point.y), ("z", point.z)] {
            if !value.is_finite() {
                return Err(CadError::InvalidInput(format!(
                    "{}: view `{name}` work plane {label} has the non-finite {axis} {value}",
                    markers::VIEW_INVALID_CAMERA
                )));
            }
        }
    }
    Ok(())
}
pub(crate) fn camera_to_json(camera: &ViewCamera) -> Value {
    let mut map = Map::new();
    map.insert("eye".to_string(), json::encode_point3(camera.eye));
    map.insert("target".to_string(), json::encode_point3(camera.target));
    map.insert("up".to_string(), json::encode_point3(camera.up));
    let mut projection = Map::new();
    match camera.projection {
        ViewProjection::Orthographic { scale } => {
            projection.insert(
                "kind".to_string(),
                Value::String("orthographic".to_string()),
            );
            projection.insert("scale".to_string(), json::encode_f64(scale));
        }
        ViewProjection::Perspective {
            vertical_fov_radians,
        } => {
            projection.insert("kind".to_string(), Value::String("perspective".to_string()));
            projection.insert(
                "vertical_fov".to_string(),
                json::encode_f64(vertical_fov_radians),
            );
        }
    }
    map.insert("projection".to_string(), Value::Object(projection));
    Value::Object(map)
}
