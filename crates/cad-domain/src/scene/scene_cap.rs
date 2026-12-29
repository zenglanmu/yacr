#![allow(unused_imports, unused_macros)]
use super::*;

/// How many scenes one document retains.
pub const SCENE_CAP: usize = 32;
/// How many tag rows one scene may capture.
pub const SCENE_TAG_CAP: usize = 1024;
/// How many per-entity soften values one scene may capture.
pub const SCENE_SOFTEN_CAP: usize = 1024;
/// How many body ids a scene may record as "no explicit soften at save".
pub const SCENE_SOFTEN_CLEARED_CAP: usize = 1024;
/// How many session-hidden top-level entity ids one scene may capture.
pub const SCENE_HIDDEN_CAP: usize = 1024;
/// The longest captured tag name (layer names are short in practice).
pub const SCENE_TAG_NAME_MAX_CHARS: usize = 255;
/// The visual style a scene restores.
///
/// The three values this build implements, spelled exactly like the app's
/// `VisualStyleToken`; another style is never silently mapped onto one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SceneVisualStyle {
    /// 3D body wireframe: edges only.
    Wireframe,
    /// 3D body X-Ray: translucent fill plus an opaque edge overlay.
    XRay,
    /// 3D body shaded display: filled mesh plus stored edges (the default).
    #[default]
    Shaded,
}
impl SceneVisualStyle {
    /// The stable token spelling stored in the archive.
    pub fn token(self) -> &'static str {
        match self {
            Self::Wireframe => "WIREFRAME",
            Self::XRay => "XRAY",
            Self::Shaded => "SHADED",
        }
    }

    /// Decode a stored token (exact spelling; the writer emits uppercase).
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "WIREFRAME" => Some(Self::Wireframe),
            "XRAY" => Some(Self::XRay),
            "SHADED" => Some(Self::Shaded),
            _ => None,
        }
    }
}
/// One scene-table row failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneError {
    /// A stable marker plus a detail, ready for a `CadError`/snapshot error.
    Invalid(&'static str, String),
}
impl SceneError {
    /// The stable marker.
    pub fn marker(&self) -> &'static str {
        match self {
            SceneError::Invalid(marker, _) => marker,
        }
    }
}
impl fmt::Display for SceneError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SceneError::Invalid(marker, detail) => write!(formatter, "{marker}: {detail}"),
        }
    }
}
impl std::error::Error for SceneError {}
impl From<NamedViewError> for SceneError {
    fn from(error: NamedViewError) -> Self {
        SceneError::Invalid(markers::SCENE_INVALID_VIEW, error.to_string())
    }
}
/// One explicit per-entity soften angle captured with a scene.
///
/// Only entities with an **explicit** `render_attributes.soften` override are
/// captured; an entity without one is left untouched by restore (the bounded
/// row cannot record every body in a large document).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneSoften {
    /// The entity whose display attribute was captured.
    pub entity: EntityId,
    /// Degrees in `0..=180`.
    pub angle: f64,
}
/// One tag/layer visibility captured with a scene.
///
/// The name is the layer's own name (the stable user-facing identity); restore
/// resolves it against the **current** layer table, so a renamed or deleted
/// layer is simply not matched and nothing is fabricated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneTag {
    /// Layer name as stored in the layer table.
    pub name: String,
    /// Effective visibility at save time (database flag plus the session override).
    pub visible: bool,
}
/// One persisted scene: a named view plus the display state it restores.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    /// The camera/space half (its `name` is the scene name).
    pub view: NamedView,
    /// The display style restored with the view.
    pub style: SceneVisualStyle,
    /// The visible tags/layers captured at save time, or `None` for a scene
    /// written by a build without tag capture (minor 20..22).
    pub tags: Option<Vec<SceneTag>>,
    /// The document Shadows/Fog record at save time, or `None` for a scene
    /// written before scene display capture (minor 20..23).
    pub display: Option<DisplaySettings>,
    /// Explicit per-entity soften angles at save time, or `None` for a scene
    /// written before soften capture (minor 20..27). An empty capture is stored
    /// as `None` so a scene with no explicit soften keeps the lower tier.
    pub soften: Option<Vec<SceneSoften>>,
    /// Body entities that had **no** explicit soften at save time (minor 29).
    ///
    /// Restoring the scene clears their `render_attributes.soften`, so a body
    /// softened after the save goes back to "no explicit value". Bounded like
    /// the explicit snapshot; absent for older scenes (nothing is cleared).
    pub soften_cleared: Option<Vec<EntityId>>,
    /// The document section plane at save time (minor 32): the outer `None`
    /// is a pre-section scene, `Some(None)` a real "no plane" capture, and
    /// `Some(Some(plane))` the stored plane.
    pub section: Option<Option<crate::section::SectionPlane>>,
    /// Session-hidden top-level model-space entities at save time (minor 31).
    ///
    /// `Some([])` is a real capture ("nothing was hidden") and restores by
    /// clearing the document's top-level hidden set; `None` is a scene written
    /// before hidden capture and leaves the session hidden set untouched. Only
    /// whole top-level entities are stored (no INSERT instance paths and no
    /// sub-elements), matching what a scene row can address by id.
    pub hidden: Option<Vec<EntityId>>,
}
