//! Persisted scenes (`tables/scenes.json`, `.ymodel` minor 20; a row with the
//! `tags` visible-layer snapshot makes the writer stamp minor 23, a row with the
//! `display` Shadows/Fog snapshot minor 24).
//!
//! Document content like the named-view table: held by [`DrawingDatabase`],
//! written by `snapshot` when it holds a row, decoded by `from_snapshot`. The
//! two write paths mirror the view table exactly:
//!
//! * [`DrawingDatabase::plan_save_scene`] / [`DrawingDatabase::plan_delete_scene`]
//!   / [`DrawingDatabase::plan_rename_scene`] validate against the current
//!   table and return the reversible [`ScenePatch`] before anything mutates
//!   (an identical save or rename is `None`: no revision);
//! * [`DrawingDatabase::apply_scene_patches`] applies the patches as **one**
//!   revision and one `tables/scenes.json` dirty mark.
//!
//! Undo/redo swaps the patch sides and replays through the same apply method.
//! A scene is presentation state (camera/space/style), so restoring one is a
//! session apply and never touches this table.

use cad_domain::scene::{markers, Scene, SceneTable, SCENE_CAP};
use cad_domain::{CadError, CadResult, Revision, TransactionId};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// A reversible scene row.
#[derive(Debug, Clone, PartialEq)]
pub struct ScenePatch {
    /// The row name this patch is planned against (trimmed, exactly as
    /// stored). A rename patch keeps the old row name here while `before` and
    /// `after` carry the old and new rows, so `inverse` swaps the two rows and
    /// the history replay restores the rename exactly.
    pub name: String,
    /// Whether this patch renames the row in place instead of replacing it at
    /// the end of the table. Only `plan_rename_scene` sets this; a save that
    /// changes only the spelling case stays an ordinary save replacement.
    pub rename: bool,
    /// The row before the write; `None` for a create.
    pub before: Option<Scene>,
    /// The row after the write; `None` for a delete.
    pub after: Option<Scene>,
}

impl ScenePatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> ScenePatch {
        ScenePatch {
            name: self.name.clone(),
            rename: self.rename,
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

/// What one planned rename will change.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneRename {
    /// The stored name being replaced.
    pub from: String,
    /// The new stored name.
    pub to: String,
    /// The reversible patch list (one rename patch with both row sides).
    pub patches: Vec<ScenePatch>,
}

/// What one planned write will change.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneWrite {
    /// The reversible row.
    pub patch: ScenePatch,
    /// Whether an existing scene of the same name will be replaced.
    pub replaced: bool,
}

impl DrawingDatabase {
    /// The document's scenes (empty when it has none).
    pub fn scenes(&self) -> &SceneTable {
        &self.scenes
    }

    /// Validate a scene save and return the patch it would write.
    ///
    /// `None` means the table already holds exactly this row (no revision, no
    /// history step). An invalid row or a new name at [`SCENE_CAP`] is a named
    /// refusal and nothing changes.
    pub fn plan_save_scene(&self, mut scene: Scene) -> CadResult<Option<SceneWrite>> {
        let name = scene.view.name.trim().to_string();
        scene.view.name = name.clone();
        scene
            .validate()
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        let before = self.scenes.resolve(&name).cloned();
        if before.as_ref() == Some(&scene) {
            return Ok(None);
        }
        if before.is_none() && self.scenes.len() >= SCENE_CAP {
            return Err(CadError::InvalidInput(format!(
                "{}: `{name}` would be scene {}, but the table holds at most {SCENE_CAP} rows",
                markers::SCENE_CAP_EXCEEDED,
                self.scenes.len() + 1
            )));
        }
        Ok(Some(SceneWrite {
            patch: ScenePatch {
                name,
                rename: false,
                before: before.clone(),
                after: Some(scene),
            },
            replaced: before.is_some(),
        }))
    }

    /// Validate a scene delete and return the patch it would write.
    pub fn plan_delete_scene(&self, name: &str) -> CadResult<SceneWrite> {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{}: a scene needs a non-empty name",
                markers::SCENE_UNKNOWN
            )));
        }
        let before = self
            .scenes
            .resolve(&name)
            .cloned()
            .ok_or_else(|| unknown_scene(&name))?;
        let name = before.view.name.clone();
        Ok(SceneWrite {
            patch: ScenePatch {
                name,
                rename: false,
                before: Some(before),
                after: None,
            },
            replaced: false,
        })
    }

    /// Validate a scene rename and return the patch it would write.
    ///
    /// `from` resolves like `SCENE RESTORE` (exact first, then the unique
    /// case-insensitive row). `to` is trimmed; an exact repeat of the stored
    /// name is `None` (no revision, no history step), while a case-only change
    /// (`overview` to `Overview`) is a real rename. The new name must be a
    /// valid scene row name and must not collide (case-insensitively) with any
    /// **other** scene; the replaced row keeps its table position on apply.
    pub fn plan_rename_scene(&self, from: &str, to: &str) -> CadResult<Option<SceneRename>> {
        let from = from.trim();
        let to = to.trim();
        if from.is_empty() || to.is_empty() {
            return Err(scene_name_required());
        }
        let before = self
            .scenes
            .resolve(from)
            .cloned()
            .ok_or_else(|| unknown_scene(from))?;
        let from_name = before.view.name.clone();
        if from_name == to {
            return Ok(None);
        }
        let mut after = before.clone();
        after.view.name = to.to_string();
        after
            .validate()
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        if let Some(conflict) = self.scenes.resolve(to) {
            if !conflict.has_name(&from_name) {
                return Err(duplicate_scene(to));
            }
        }
        Ok(Some(SceneRename {
            from: from_name.clone(),
            to: to.to_string(),
            patches: vec![ScenePatch {
                name: from_name,
                rename: true,
                before: Some(before),
                after: Some(after),
            }],
        }))
    }

    /// Apply scene patches as **one** revision and one table dirty mark.
    ///
    /// Every patch is validated before anything mutates: a non-empty name, at
    /// least one side, a valid row, and no two patches naming the same scene.
    pub fn apply_scene_patches(
        &mut self,
        patches: &[ScenePatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if patches.is_empty() {
            return Err(CadError::InvalidInput(
                "a scene write needs at least one patch".into(),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for patch in patches {
            let name = patch.name.trim();
            if name.is_empty() {
                return Err(CadError::InvalidInput(format!(
                    "{}: a scene patch has an empty name",
                    markers::SCENE_UNKNOWN
                )));
            }
            if !seen.insert(name.to_ascii_lowercase()) {
                return Err(CadError::InvalidInput(format!(
                    "{}: `{name}` is patched more than once",
                    markers::SCENE_DUPLICATE_NAME
                )));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a scene patch needs a before or after row".into(),
                ));
            }
            for row in patch.before.iter().chain(patch.after.iter()) {
                row.validate()
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
            }
        }

        let mut next = self.scenes.clone();
        for patch in patches {
            let rename = match (&patch.before, &patch.after) {
                (Some(before), Some(after)) if patch.rename && before.name() != after.name() => {
                    Some((before.name().to_string(), after))
                }
                _ => None,
            };
            if let Some((before_name, after)) = rename {
                if let Some(conflict) = next.resolve(after.name()) {
                    if !conflict.has_name(&before_name) {
                        return Err(duplicate_scene(after.name()));
                    }
                }
                let mut rebuilt = SceneTable::new();
                let mut replaced = false;
                for row in next.scenes() {
                    if !replaced && row.has_name(&before_name) {
                        rebuilt
                            .save(after.clone())
                            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                        replaced = true;
                    } else {
                        rebuilt
                            .save(row.clone())
                            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                    }
                }
                if !replaced {
                    return Err(unknown_scene(&before_name));
                }
                next = rebuilt;
            } else if let Some(after) = &patch.after {
                next.save(after.clone())
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
            } else if let Some(before) = &patch.before {
                next.remove(before.name());
            }
        }
        if next == self.scenes {
            return Err(CadError::InvalidInput(
                "a scene patch would change nothing".into(),
            ));
        }

        let before = self.revision;
        self.scenes = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Scenes);
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }
}

fn unknown_scene(name: &str) -> CadError {
    CadError::InvalidInput(format!(
        "{}: there is no scene named `{name}` in this drawing",
        markers::SCENE_UNKNOWN
    ))
}

fn scene_name_required() -> CadError {
    CadError::InvalidInput("scene.name_required: a scene needs a non-empty name".into())
}

fn duplicate_scene(name: &str) -> CadError {
    CadError::InvalidInput(format!(
        "{}: a scene named `{name}` already exists in this drawing",
        markers::SCENE_DUPLICATE_NAME
    ))
}

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded scene table (a load path).
    pub fn set_scenes(&mut self, table: SceneTable) -> CadResult<()> {
        for scene in table.scenes() {
            scene
                .validate()
                .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        }
        self.database.scenes = table;
        Ok(())
    }
}
