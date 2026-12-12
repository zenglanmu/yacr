#![allow(unused_imports, unused_macros)]
use super::*;

impl Scene {
    /// A scene named `name` over `view` (the view's own name is overwritten).
    pub fn named(name: impl Into<String>, mut view: NamedView) -> Self {
        // Visibility is the scene's top-level `hidden` capture, never the
        // nested view's; clear it so a caller cannot create a row that decodes
        // differently than it was written.
        view.hidden = None;
        Scene {
            view: NamedView {
                name: name.into(),
                ..view
            },
            style: SceneVisualStyle::default(),
            tags: None,
            display: None,
            soften: None,
            soften_cleared: None,
            hidden: None,
            section: None,
        }
    }

    /// The stored name.
    pub fn name(&self) -> &str {
        &self.view.name
    }

    /// Whether `name` resolves to this row (case-insensitive, trimmed).
    pub fn has_name(&self, name: &str) -> bool {
        self.view.name.eq_ignore_ascii_case(name.trim())
    }

    /// The row's single validation point (delegates the camera/space half and
    /// checks the tag snapshot).
    pub fn validate(&self) -> Result<(), SceneError> {
        self.view
            .validate()
            .map_err(|error| SceneError::Invalid(markers::SCENE_INVALID_VIEW, error.to_string()))?;
        if let Some(display) = &self.display {
            display.validate().map_err(|error| {
                SceneError::Invalid(markers::SCENE_DISPLAY_INVALID, error.to_string())
            })?;
        }
        if let Some(cleared) = &self.soften_cleared {
            if cleared.len() > SCENE_SOFTEN_CLEARED_CAP {
                return Err(SceneError::Invalid(
                    markers::SCENE_SOFTEN_CLEARED_INVALID,
                    format!(
                        "soften_cleared: {} rows, over the {SCENE_SOFTEN_CLEARED_CAP}-row budget",
                        cleared.len()
                    ),
                ));
            }
            let mut seen = Vec::with_capacity(cleared.len());
            for entity in cleared {
                if entity.0 == 0 || u64::try_from(entity.0).is_err() {
                    return Err(SceneError::Invalid(
                        markers::SCENE_SOFTEN_CLEARED_INVALID,
                        format!(
                            "soften_cleared: entity {} is not a persistable id",
                            entity.0
                        ),
                    ));
                }
                if seen.contains(entity) {
                    return Err(SceneError::Invalid(
                        markers::SCENE_SOFTEN_CLEARED_INVALID,
                        format!("soften_cleared: entity {} appears twice", entity.0),
                    ));
                }
                if self
                    .soften
                    .as_ref()
                    .is_some_and(|soften| soften.iter().any(|entry| entry.entity == *entity))
                {
                    return Err(SceneError::Invalid(
                        markers::SCENE_SOFTEN_CLEARED_INVALID,
                        format!(
                            "entity {} is both explicitly softened and in soften_cleared",
                            entity.0
                        ),
                    ));
                }
                seen.push(*entity);
            }
        }
        if let Some(Some(plane)) = &self.section {
            plane.validate().map_err(|error| {
                SceneError::Invalid(markers::SCENE_SECTION_INVALID, error.to_string())
            })?;
        }
        if let Some(hidden) = &self.hidden {
            if hidden.len() > SCENE_HIDDEN_CAP {
                return Err(SceneError::Invalid(
                    markers::SCENE_HIDDEN_INVALID,
                    format!(
                        "hidden: {} rows, over the {SCENE_HIDDEN_CAP}-row budget",
                        hidden.len()
                    ),
                ));
            }
            let mut seen = Vec::with_capacity(hidden.len());
            for entity in hidden {
                if entity.0 == 0 || u64::try_from(entity.0).is_err() {
                    return Err(SceneError::Invalid(
                        markers::SCENE_HIDDEN_INVALID,
                        format!("hidden: entity {} is not a persistable id", entity.0),
                    ));
                }
                if seen.contains(entity) {
                    return Err(SceneError::Invalid(
                        markers::SCENE_HIDDEN_INVALID,
                        format!("hidden: entity {} appears twice", entity.0),
                    ));
                }
                seen.push(*entity);
            }
        }
        if let Some(soften) = &self.soften {
            if soften.len() > SCENE_SOFTEN_CAP {
                return Err(SceneError::Invalid(
                    markers::SCENE_SOFTEN_INVALID,
                    format!(
                        "soften: {} rows, over the {SCENE_SOFTEN_CAP}-row budget",
                        soften.len()
                    ),
                ));
            }
            let mut seen = Vec::with_capacity(soften.len());
            for entry in soften {
                if entry.entity.0 == 0 || u64::try_from(entry.entity.0).is_err() {
                    return Err(SceneError::Invalid(
                        markers::SCENE_SOFTEN_INVALID,
                        format!("soften: entity {} is not a persistable id", entry.entity.0),
                    ));
                }
                if !entry.angle.is_finite() || !(0.0..=180.0).contains(&entry.angle) {
                    return Err(SceneError::Invalid(
                        markers::SCENE_SOFTEN_INVALID,
                        format!(
                            "soften: entity {} angle {} is not in 0..=180",
                            entry.entity.0, entry.angle
                        ),
                    ));
                }
                if seen.contains(&entry.entity) {
                    return Err(SceneError::Invalid(
                        markers::SCENE_SOFTEN_INVALID,
                        format!("soften: entity {} appears twice", entry.entity.0),
                    ));
                }
                seen.push(entry.entity);
            }
        }
        if let Some(tags) = &self.tags {
            if tags.len() > SCENE_TAG_CAP {
                return Err(SceneError::Invalid(
                    markers::SCENE_TAGS_INVALID,
                    format!(
                        "tags: {} rows, over the {SCENE_TAG_CAP}-row budget",
                        tags.len()
                    ),
                ));
            }
            let mut seen = Vec::with_capacity(tags.len());
            for tag in tags {
                let name = tag.name.trim();
                if name.is_empty() {
                    return Err(SceneError::Invalid(
                        markers::SCENE_TAGS_INVALID,
                        "tags: a captured tag needs a non-empty name".into(),
                    ));
                }
                if name.chars().count() > SCENE_TAG_NAME_MAX_CHARS {
                    return Err(SceneError::Invalid(
                        markers::SCENE_TAGS_INVALID,
                        format!(
                            "tags: `{name}` is longer than {SCENE_TAG_NAME_MAX_CHARS} characters"
                        ),
                    ));
                }
                if tag.name != name {
                    return Err(SceneError::Invalid(
                        markers::SCENE_TAGS_INVALID,
                        format!("tags: `{}` has untrimmed whitespace", tag.name),
                    ));
                }
                let key = name.to_ascii_lowercase();
                if seen.contains(&key) {
                    return Err(SceneError::Invalid(
                        markers::SCENE_TAGS_INVALID,
                        format!("tags: duplicate tag name `{name}`"),
                    ));
                }
                seen.push(key);
            }
        }
        Ok(())
    }

    /// Encode one row: the named-view object plus a `style` key.
    ///
    /// The nested view never carries its own `hidden` key: a scene owns the
    /// top-level snapshot, and duplicating it inside the view would not decode
    /// back to the same row (the scene decoder strips the top-level key first).
    pub fn to_json(&self) -> Value {
        let mut view = self.view.clone();
        view.hidden = None;
        let Value::Object(mut row) = view.to_json() else {
            // `NamedView::to_json` is an object by construction; this arm is
            // unreachable and exists so the codec never fabricates a shape.
            let mut row = Map::new();
            row.insert(
                "note".to_string(),
                Value::String("scene.encode: named view is not an object".into()),
            );
            return Value::Object(row);
        };
        row.insert(
            "style".to_string(),
            Value::String(self.style.token().into()),
        );
        if let Some(tags) = &self.tags {
            let rows = tags
                .iter()
                .map(|tag| {
                    let mut row = Map::new();
                    row.insert("name".to_string(), Value::String(tag.name.clone()));
                    row.insert("visible".to_string(), Value::Bool(tag.visible));
                    Value::Object(row)
                })
                .collect();
            row.insert("tags".to_string(), Value::Array(rows));
        }
        if let Some(display) = &self.display {
            row.insert("display".to_string(), display.to_json());
        }
        if let Some(soften) = &self.soften {
            if !soften.is_empty() {
                let rows = soften
                    .iter()
                    .map(|entry| {
                        let mut row = Map::new();
                        row.insert(
                            "entity".to_string(),
                            Value::from(u64::try_from(entry.entity.0).unwrap_or(0)),
                        );
                        row.insert("angle".to_string(), Value::from(entry.angle));
                        Value::Object(row)
                    })
                    .collect();
                row.insert("soften".to_string(), Value::Array(rows));
            }
        }
        if let Some(cleared) = &self.soften_cleared {
            if !cleared.is_empty() {
                row.insert(
                    "soften_cleared".to_string(),
                    Value::Array(
                        cleared
                            .iter()
                            .map(|entity| Value::from(u64::try_from(entity.0).unwrap_or(0)))
                            .collect(),
                    ),
                );
            }
        }
        if let Some(section) = &self.section {
            row.insert(
                "section".to_string(),
                match section {
                    Some(plane) => plane.to_json(),
                    None => Value::Null,
                },
            );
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
}
