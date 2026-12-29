
/// Maximum source rows retained per document.
///
/// A real RVT project can be large (the local 2024 sample has 165 views, 8
/// sheets and 161 viewports); the cap is a refusal, never a truncation.
pub const SOURCE_SURFACE_CAP: usize = 4096;
/// Maximum stored name / number / class length, in characters.
const MAX_TEXT: usize = 256;
/// Maximum connector token length.
const MAX_SOURCE: usize = 32;

/// Stable refusal markers.
pub mod markers {
    pub const SOURCE_SURFACE_INVALID: &str = "source_surface.invalid";
    pub const SOURCE_SURFACE_DUPLICATE: &str = "source_surface.duplicate";
    pub const SOURCE_SURFACE_CAP: &str = "source_surface.cap_exceeded";
}

/// What kind of source record a row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceSurfaceKind {
    /// A `DBView*` view.
    View,
    /// A sheet.
    Sheet,
    /// A viewport placed on a sheet.
    Viewport,
}

impl SourceSurfaceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SourceSurfaceKind::View => "view",
            SourceSurfaceKind::Sheet => "sheet",
            SourceSurfaceKind::Viewport => "viewport",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "view" => Some(SourceSurfaceKind::View),
            "sheet" => Some(SourceSurfaceKind::Sheet),
            "viewport" => Some(SourceSurfaceKind::Viewport),
            _ => None,
        }
    }
}

/// A derived view for an imported source view that can be opened even though
/// the source record carried no 3D camera.
///
/// The camera and work plane are derived by the importer from the source
/// view's own plane and crop extent (plan, section/elevation or drafting
/// record). It is a derived 2D view, not a Revit-authored camera: the source
/// view range, V/G overrides and crop clipping are not applied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceSurfaceView {
    /// The derived 2D camera in metres.
    pub camera: ViewCamera,
    /// The source view's own plane, used as the drawing work plane.
    pub work_plane: WorkPlane,
}

/// One imported source view/sheet/viewport row.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceSurface {
    /// The source file's own element id.
    pub id: u64,
    pub kind: SourceSurfaceKind,
    /// The source view's name (or the viewport's detail number / view name).
    pub name: String,
    /// A sheet number, for `kind = sheet`.
    pub number: Option<String>,
    /// The owning sheet's source id, for `kind = viewport`.
    pub parent: Option<u64>,
    /// The source class token (`DBView3d`, `Viewport`, …).
    pub class: Option<String>,
    /// `Some(true)` only for a `DBView3d`.
    pub is_3d: Option<bool>,
    /// Whether the source record carried a readable camera. The camera itself is
    /// deliberately not stored.
    pub has_camera: bool,
    /// The connector token (`rvt`).
    pub source: String,
    /// An existing Yacr named view this source row can restore, when the source
    /// camera was readable and had a target. `None` means the row is
    /// informational only.
    pub restore: Option<String>,
    /// A derived 2D camera and work plane this row can restore through
    /// `VIEWSOURCE`, when the source view's plane/crop were readable.
    ///
    /// A row restores **either** a named view (`restore`) **or** a derived
    /// camera (`view`), never both. Plan/section/drafting rows use this;
    /// camera-bearing 3D rows keep the named-view link.
    pub view: Option<SourceSurfaceView>,
}

impl SourceSurface {
    /// Check one row. Nothing is clamped and no default is invented.
    pub fn validate(&self) -> CadResult<()> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > MAX_TEXT || name.chars().any(char::is_control)
        {
            return Err(invalid(
                "name",
                format!("{:?} is not a usable source-surface name", self.name),
            ));
        }
        if self.source.trim().is_empty()
            || self.source.chars().count() > MAX_SOURCE
            || self.source.chars().any(char::is_control)
        {
            return Err(invalid(
                "source",
                format!("{:?} is not a connector token", self.source),
            ));
        }
        if let Some(restore) = self.restore.as_deref() {
            if self.kind != SourceSurfaceKind::View || restore.trim().is_empty() {
                return Err(invalid(
                    "restore",
                    "only a named source view may point at a restorable named view",
                ));
            }
        }
        if let Some(view) = self.view.as_ref() {
            if self.kind != SourceSurfaceKind::View {
                return Err(invalid(
                    "view",
                    "only a source view may carry a derived camera",
                ));
            }
            if self.restore.is_some() {
                return Err(invalid(
                    "view",
                    "a source view restores either a named view or a derived camera, not both",
                ));
            }
            validate_camera(&view.camera, &self.name)?;
            validate_work_plane(&view.work_plane, &self.name)?;
        }
        for (field, value) in [
            ("number", &self.number),
            ("class", &self.class),
            ("restore", &self.restore),
        ] {
            if let Some(value) = value {
                if value.chars().count() > MAX_TEXT || value.chars().any(char::is_control) {
                    return Err(invalid(
                        field,
                        format!("{value:?} is too long or has controls"),
                    ));
                }
            }
        }
        match self.kind {
            SourceSurfaceKind::Sheet => {
                if self.number.as_deref().unwrap_or("").trim().is_empty() {
                    return Err(invalid("number", "a sheet row needs its sheet number"));
                }
                if self.parent.is_some() {
                    return Err(invalid("parent", "a sheet is not placed on another sheet"));
                }
            }
            SourceSurfaceKind::View => {
                if self.parent.is_some() {
                    return Err(invalid("parent", "a view has no sheet parent"));
                }
            }
            SourceSurfaceKind::Viewport => {
                if self.has_camera {
                    return Err(invalid("has_camera", "a viewport is not a camera view"));
                }
            }
        }
        Ok(())
    }

    /// Encode one row.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("kind".into(), Value::from(self.kind.as_str()));
        row.insert("name".into(), Value::from(self.name.as_str()));
        row.insert(
            "number".into(),
            self.number.as_deref().map_or(Value::Null, Value::from),
        );
        row.insert(
            "parent".into(),
            self.parent.map_or(Value::Null, Value::from),
        );
        row.insert(
            "class".into(),
            self.class.as_deref().map_or(Value::Null, Value::from),
        );
        row.insert("is_3d".into(), self.is_3d.map_or(Value::Null, Value::from));
        row.insert("has_camera".into(), Value::from(self.has_camera));
        row.insert("source".into(), Value::from(self.source.as_str()));
        row.insert(
            "restore".into(),
            self.restore.as_deref().map_or(Value::Null, Value::from),
        );
        // Omitting the field when absent keeps a metadata-only row readable by a
        // minor-58 reader: that reader refuses unknown fields, so writing
        // `"view": null` at minor 58 would make it reject a resaved document.
        if let Some(view) = self.view.as_ref() {
            let mut encoded = Map::new();
            encoded.insert("camera".into(), camera_to_json(&view.camera));
            encoded.insert("work_plane".into(), work_plane_to_json(view.work_plane));
            row.insert("view".into(), Value::Object(encoded));
        }
        Value::Object(row)
    }

    /// Decode one row strictly (unknown and missing fields are refused).
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(map) = value else {
            return Err(invalid("row", "expected a JSON object"));
        };
        let mut map = map.clone();
        let id = take_u64(&mut map, "id")?;
        let kind_text = take_string(&mut map, "kind")?;
        let kind = SourceSurfaceKind::parse(&kind_text)
            .ok_or_else(|| invalid("kind", format!("unknown source-surface kind {kind_text:?}")))?;
        let name = take_string(&mut map, "name")?;
        let number = take_opt_string(&mut map, "number")?;
        let parent = take_opt_u64(&mut map, "parent")?;
        let class = take_opt_string(&mut map, "class")?;
        let is_3d = match map.remove("is_3d") {
            Some(Value::Null) => None,
            Some(Value::Bool(value)) => Some(value),
            Some(other) => {
                return Err(invalid(
                    "is_3d",
                    format!("expected a bool or null, got {other:?}"),
                ))
            }
            None => return Err(invalid("is_3d", "missing field")),
        };
        let has_camera = match map.remove("has_camera") {
            Some(Value::Bool(value)) => value,
            Some(other) => {
                return Err(invalid(
                    "has_camera",
                    format!("expected a bool, got {other:?}"),
                ))
            }
            None => return Err(invalid("has_camera", "missing field")),
        };
        let source = take_string(&mut map, "source")?;
        let restore = take_opt_string(&mut map, "restore")?;
        let view = match map.remove("view") {
            Some(Value::Null) => None,
            Some(Value::Object(mut encoded)) => {
                let camera = decode_camera(
                    encoded
                        .remove("camera")
                        .ok_or_else(|| invalid("view.camera", "missing field"))?,
                    "view.camera",
                )
                .map_err(|error| invalid("view.camera", error))?;
                let work_plane = decode_work_plane(
                    encoded
                        .remove("work_plane")
                        .ok_or_else(|| invalid("view.work_plane", "missing field"))?,
                )
                .map_err(|error| invalid("view.work_plane", error))?;
                if let Some(key) = encoded.keys().min() {
                    return Err(invalid(
                        "view",
                        format!("unknown field {key:?} (this writer cannot preserve it)"),
                    ));
                }
                Some(SourceSurfaceView { camera, work_plane })
            }
            Some(other) => {
                return Err(invalid(
                    "view",
                    format!("expected an object or null, got {other:?}"),
                ))
            }
            // A minor-58 row predates the derived camera; it is not an error.
            None => None,
        };
        if let Some(key) = map.keys().min() {
            return Err(invalid(
                "row",
                format!("unknown field {key:?} (this writer cannot preserve it)"),
            ));
        }
        let row = SourceSurface {
            id,
            kind,
            name,
            number,
            parent,
            class,
            is_3d,
            has_camera,
            source,
            restore,
            view,
        };
        row.validate()?;
        Ok(row)
    }
}

/// The bounded source-surface table.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceSurfaceTable {
    rows: Vec<SourceSurface>,
}

impl SourceSurfaceTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn rows(&self) -> &[SourceSurface] {
        &self.rows
    }

    /// Resolve one row by its source id.
    pub fn resolve(&self, id: u64) -> Option<&SourceSurface> {
        self.rows.iter().find(|row| row.id == id)
    }

    /// Clear a restore link that did not produce a named view.
    pub fn clear_restore(&mut self, id: u64) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.id == id) {
            row.restore = None;
        }
    }

    /// Set or clear one row's derived camera. The row is validated again.
    pub fn set_view(&mut self, id: u64, view: Option<SourceSurfaceView>) -> CadResult<()> {
        let Some(row) = self.rows.iter_mut().find(|row| row.id == id) else {
            return Err(CadError::InvalidInput(format!(
                "{}: source id {id} is not in the table",
                markers::SOURCE_SURFACE_INVALID
            )));
        };
        row.view = view;
        row.validate()
    }

    /// Build a table from already-validated rows, refusing duplicates and the cap.
    pub fn from_rows(rows: Vec<SourceSurface>) -> CadResult<Self> {
        if rows.len() > SOURCE_SURFACE_CAP {
            return Err(CadError::InvalidInput(format!(
                "{}: {} rows exceed the {SOURCE_SURFACE_CAP}-row cap",
                markers::SOURCE_SURFACE_CAP,
                rows.len()
            )));
        }
        let mut seen = std::collections::BTreeSet::new();
        for row in &rows {
            row.validate()?;
            if !seen.insert(row.id) {
                return Err(CadError::InvalidInput(format!(
                    "{}: source id {} appears twice",
                    markers::SOURCE_SURFACE_DUPLICATE,
                    row.id
                )));
            }
        }
        Ok(Self { rows })
    }

    /// Encode every row, in stored order.
    pub fn to_json(&self) -> Vec<Value> {
        self.rows.iter().map(SourceSurface::to_json).collect()
    }

    /// Decode a strict JSON row array.
    pub fn from_json(rows: &[Value]) -> CadResult<Self> {
        let mut decoded = Vec::with_capacity(rows.len());
        for value in rows {
            decoded.push(SourceSurface::from_json(value)?);
        }
        Self::from_rows(decoded)
    }
}

fn invalid(field: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!(
        "{}: {field}: {detail}",
        markers::SOURCE_SURFACE_INVALID
    ))
}

fn take_string(map: &mut Map<String, Value>, field: &str) -> CadResult<String> {
    match map.remove(field) {
        Some(Value::String(value)) => Ok(value),
        Some(other) => Err(invalid(field, format!("expected a string, got {other:?}"))),
        None => Err(invalid(field, "missing field")),
    }
}

fn take_opt_string(map: &mut Map<String, Value>, field: &str) -> CadResult<Option<String>> {
    match map.remove(field) {
        Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value)),
        Some(other) => Err(invalid(
            field,
            format!("expected a string or null, got {other:?}"),
        )),
        None => Err(invalid(field, "missing field")),
    }
}

fn take_u64(map: &mut Map<String, Value>, field: &str) -> CadResult<u64> {
    match map.remove(field) {
        Some(Value::Number(value)) => value
            .as_u64()
            .ok_or_else(|| invalid(field, format!("expected a u64, got {value}"))),
        Some(other) => Err(invalid(field, format!("expected a number, got {other:?}"))),
        None => Err(invalid(field, "missing field")),
    }
}

fn take_opt_u64(map: &mut Map<String, Value>, field: &str) -> CadResult<Option<u64>> {
    match map.remove(field) {
        Some(Value::Null) => Ok(None),
        Some(Value::Number(value)) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| invalid(field, format!("expected a u64 or null, got {value}"))),
        Some(other) => Err(invalid(
            field,
            format!("expected a number or null, got {other:?}"),
        )),
        None => Err(invalid(field, "missing field")),
    }
}
