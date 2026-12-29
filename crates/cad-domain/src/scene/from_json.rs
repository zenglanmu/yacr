#![allow(unused_imports, unused_macros)]
use super::*;

impl Scene {
    /// Decode one row strictly: `style` is lifted out, then the named-view codec
    /// (which refuses every other unknown field) decodes the rest.
    pub fn from_json(value: &Value) -> Result<Self, SceneError> {
        let Value::Object(map) = value else {
            return Err(SceneError::Invalid(
                markers::SCENE_INVALID_VIEW,
                "row: expected a JSON object".into(),
            ));
        };
        let mut map = map.clone();
        let style = match map.remove("style") {
            Some(Value::String(token)) => {
                SceneVisualStyle::from_token(&token).ok_or_else(|| {
                    SceneError::Invalid(
                        markers::SCENE_STYLE_INVALID,
                        format!("style: {token:?} is not WIREFRAME, SHADED or XRAY"),
                    )
                })?
            }
            Some(_) => {
                return Err(SceneError::Invalid(
                    markers::SCENE_STYLE_INVALID,
                    "style: expected a string".into(),
                ))
            }
            None => {
                return Err(SceneError::Invalid(
                    markers::SCENE_STYLE_INVALID,
                    "style: a scene row needs a style token".into(),
                ))
            }
        };
        let tags = match map.remove("tags") {
            Some(Value::Array(rows)) => {
                let mut tags = Vec::with_capacity(rows.len());
                for (index, row) in rows.iter().enumerate() {
                    let Value::Object(row) = row else {
                        return Err(SceneError::Invalid(
                            markers::SCENE_TAGS_INVALID,
                            format!("tags[{index}]: expected an object"),
                        ));
                    };
                    let name = match row.get("name") {
                        Some(Value::String(name)) => name.trim().to_string(),
                        _ => {
                            return Err(SceneError::Invalid(
                                markers::SCENE_TAGS_INVALID,
                                format!("tags[{index}].name: expected a string"),
                            ))
                        }
                    };
                    let visible = match row.get("visible") {
                        Some(Value::Bool(visible)) => *visible,
                        _ => {
                            return Err(SceneError::Invalid(
                                markers::SCENE_TAGS_INVALID,
                                format!("tags[{index}].visible: expected a boolean"),
                            ))
                        }
                    };
                    if row.len() != 2 {
                        return Err(SceneError::Invalid(
                            markers::SCENE_TAGS_INVALID,
                            format!("tags[{index}]: unknown key"),
                        ));
                    }
                    tags.push(SceneTag { name, visible });
                }
                Some(tags)
            }
            Some(_) => {
                return Err(SceneError::Invalid(
                    markers::SCENE_TAGS_INVALID,
                    "tags: expected an array".into(),
                ))
            }
            None => None,
        };
        let display = match map.remove("display") {
            Some(value) => Some(DisplaySettings::from_json(&value).map_err(|error| {
                SceneError::Invalid(markers::SCENE_DISPLAY_INVALID, error.to_string())
            })?),
            None => None,
        };
        let soften = match map.remove("soften") {
            Some(Value::Array(rows)) => {
                let mut soften = Vec::with_capacity(rows.len());
                for (index, row) in rows.iter().enumerate() {
                    let Value::Object(row) = row else {
                        return Err(SceneError::Invalid(
                            markers::SCENE_SOFTEN_INVALID,
                            format!("soften[{index}]: expected an object"),
                        ));
                    };
                    if row.len() != 2 {
                        return Err(SceneError::Invalid(
                            markers::SCENE_SOFTEN_INVALID,
                            format!("soften[{index}]: expected exactly `entity` and `angle`"),
                        ));
                    }
                    let entity = row
                        .get("entity")
                        .and_then(Value::as_u64)
                        .filter(|raw| *raw > 0)
                        .ok_or_else(|| {
                            SceneError::Invalid(
                                markers::SCENE_SOFTEN_INVALID,
                                format!("soften[{index}].entity: expected a positive id"),
                            )
                        })?;
                    let angle = row
                        .get("angle")
                        .and_then(Value::as_f64)
                        .filter(|angle| angle.is_finite())
                        .ok_or_else(|| {
                            SceneError::Invalid(
                                markers::SCENE_SOFTEN_INVALID,
                                format!("soften[{index}].angle: expected a finite number"),
                            )
                        })?;
                    soften.push(SceneSoften {
                        entity: EntityId(u128::from(entity)),
                        angle,
                    });
                }
                Some(soften)
            }
            Some(_) => {
                return Err(SceneError::Invalid(
                    markers::SCENE_SOFTEN_INVALID,
                    "soften: expected an array".into(),
                ))
            }
            None => None,
        };
        let soften_cleared = match map.remove("soften_cleared") {
            Some(Value::Array(rows)) => {
                let mut cleared = Vec::with_capacity(rows.len());
                for (index, row) in rows.iter().enumerate() {
                    let entity = row.as_u64().filter(|raw| *raw > 0).ok_or_else(|| {
                        SceneError::Invalid(
                            markers::SCENE_SOFTEN_CLEARED_INVALID,
                            format!("soften_cleared[{index}]: expected a positive entity id"),
                        )
                    })?;
                    cleared.push(EntityId(u128::from(entity)));
                }
                Some(cleared)
            }
            Some(_) => {
                return Err(SceneError::Invalid(
                    markers::SCENE_SOFTEN_CLEARED_INVALID,
                    "soften_cleared: expected an array of entity ids".into(),
                ))
            }
            None => None,
        };
        let section = match map.remove("section") {
            Some(Value::Null) => Some(None),
            Some(value) => Some(Some(SectionPlane::from_json(&value).map_err(|error| {
                SceneError::Invalid(markers::SCENE_SECTION_INVALID, error.to_string())
            })?)),
            None => None,
        };
        let hidden = match map.remove("hidden") {
            Some(Value::Array(rows)) => {
                let mut hidden = Vec::with_capacity(rows.len());
                for (index, row) in rows.iter().enumerate() {
                    let entity = row.as_u64().filter(|raw| *raw > 0).ok_or_else(|| {
                        SceneError::Invalid(
                            markers::SCENE_HIDDEN_INVALID,
                            format!("hidden[{index}]: expected a positive entity id"),
                        )
                    })?;
                    hidden.push(EntityId(u128::from(entity)));
                }
                Some(hidden)
            }
            Some(_) => {
                return Err(SceneError::Invalid(
                    markers::SCENE_HIDDEN_INVALID,
                    "hidden: expected an array of entity ids".into(),
                ))
            }
            None => None,
        };
        let view = NamedView::from_json(&Value::Object(map))?;
        let scene = Scene {
            view,
            style,
            tags,
            display,
            soften,
            soften_cleared,
            hidden,
            section,
        };
        scene.validate()?;
        Ok(scene)
    }
}
/// A bounded scene table, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneTable {
    scenes: Vec<Scene>,
}
impl SceneTable {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many scenes are retained.
    pub fn len(&self) -> usize {
        self.scenes.len()
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.scenes.is_empty()
    }

    /// The retained scenes in save order, oldest first.
    pub fn scenes(&self) -> impl Iterator<Item = &Scene> + '_ {
        self.scenes.iter()
    }

    /// Resolve a name: exact first, then a unique case-insensitive match.
    pub fn resolve(&self, name: &str) -> Option<&Scene> {
        let name = name.trim();
        if let Some(found) = self.scenes.iter().find(|scene| scene.name() == name) {
            return Some(found);
        }
        let mut matches = self.scenes.iter().filter(|scene| scene.has_name(name));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    /// Save (or replace, case-insensitively) one scene and return whether an
    /// existing row was replaced. A replacement moves to the newest position.
    pub fn save(&mut self, scene: Scene) -> Result<bool, SceneError> {
        scene.validate()?;
        let name = scene.view.name.trim().to_string();
        if let Some(index) = self
            .scenes
            .iter()
            .position(|candidate| candidate.has_name(&name))
        {
            self.scenes.remove(index);
            self.scenes.push(Scene {
                view: NamedView { name, ..scene.view },
                style: scene.style,
                tags: scene.tags,
                display: scene.display,
                soften: scene.soften,
                soften_cleared: scene.soften_cleared,
                hidden: scene.hidden,
                section: scene.section,
            });
            return Ok(true);
        }
        if self.scenes.len() >= SCENE_CAP {
            return Err(SceneError::Invalid(
                markers::SCENE_CAP_EXCEEDED,
                format!(
                    "`{name}` would be scene {}, but the table holds at most {SCENE_CAP} rows",
                    self.scenes.len() + 1
                ),
            ));
        }
        self.scenes.push(Scene {
            view: NamedView { name, ..scene.view },
            style: scene.style,
            tags: scene.tags,
            display: scene.display,
            soften: scene.soften,
            soften_cleared: scene.soften_cleared,
            hidden: scene.hidden,
            section: scene.section,
        });
        Ok(false)
    }

    /// Remove one row, returning it when it existed.
    pub fn remove(&mut self, name: &str) -> Option<Scene> {
        let index = self.scenes.iter().position(|scene| scene.has_name(name))?;
        Some(self.scenes.remove(index))
    }

    /// Encode every row, oldest first.
    pub fn to_json(&self) -> Vec<Value> {
        self.scenes.iter().map(Scene::to_json).collect()
    }

    /// Decode a row table strictly (duplicates, cap and every row validated).
    pub fn from_json(rows: &[Value]) -> Result<Self, SceneError> {
        if rows.len() > SCENE_CAP {
            return Err(SceneError::Invalid(
                markers::SCENE_TABLE_TOO_LARGE,
                format!(
                    "tables/scenes.json holds {} rows, over the {SCENE_CAP}-row budget",
                    rows.len()
                ),
            ));
        }
        let mut scenes = Vec::with_capacity(rows.len());
        let mut names: Vec<String> = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let scene = Scene::from_json(row).map_err(|error| match error {
                SceneError::Invalid(marker, detail) => {
                    SceneError::Invalid(marker, format!("row {index}: {detail}"))
                }
            })?;
            let name = scene.view.name.to_ascii_lowercase();
            if names.contains(&name) {
                return Err(SceneError::Invalid(
                    markers::SCENE_DUPLICATE_NAME,
                    format!("row {index}: duplicate scene name {:?}", scene.view.name),
                ));
            }
            names.push(name);
            scenes.push(scene);
        }
        Ok(SceneTable { scenes })
    }
}
