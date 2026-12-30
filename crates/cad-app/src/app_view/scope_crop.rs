//! `SCOPECROP <name...>` — crop the active 2D plan viewport to a named scope
//! box's XY rectangle.
//!
//! The scope box is a `scope_box` BIM element whose `Identity Data.Name` equals
//! the requested name (the same identity `SCOPEBOX` writes). When several scope
//! boxes share the name the lowest entity id wins and the diagnostic says so.
//! Its plan bounds come from the `Dimensions` pset (`MinX`/`MaxX`/`MinY`/
//! `MaxY`, all `Real`); a missing/non-real/non-finite value or a non-positive
//! width/height refuses by name.
//!
//! This is **view state only**: it installs the box rectangle as the active
//! viewport's `ViewRange.crop`. It never writes `cad-db`, the document revision,
//! `cad-history` or a `ChangeSet`, and it is not linked to any other view (the
//! box itself stores no crop references; changing the box later does not move
//! the crop). A viewport without a plan range first receives the declared
//! default range via `ensure_plan_view_range`. The command is defined only in
//! the 2D plan observation; a 3D view refuses with `scopecrop.requires_2d`.
//!
//! # Honest limits
//!
//! * Only the active viewport is cropped; other viewports and named views keep
//!   their own ranges.
//! * The crop is a static snapshot of the box's XY bounds at the time of the
//!   command; the scope box is not linked to the view.

use super::*;

use cad_db::BimElement;
use cad_domain::ViewCrop;

/// Largest accepted scope-box name, in characters (same bound as `SCOPEBOX`).
const SCOPECROP_NAME_MAX_CHARS: usize = 64;

fn validate_scope_crop_name(raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > SCOPECROP_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            "scopecrop.name",
            format!(
                "a scope box name must be 1..={SCOPECROP_NAME_MAX_CHARS} characters without \
                 control characters, got {raw:?}"
            ),
        ));
    }
    Ok(name.to_string())
}

/// Read the four finite `Dimensions` plan bounds and require positive extents.
fn scope_box_crop(element: &BimElement, name: &str) -> CadResult<ViewCrop> {
    let read = |property: &str| -> CadResult<f64> {
        element
            .pset_real("Dimensions", property)
            .filter(|value| value.is_finite())
            .ok_or_else(|| {
                invalid(
                    "scopecrop.scope_bounds",
                    format!(
                        "scope box `{name}` has no finite Real `Dimensions.{property}` property"
                    ),
                )
            })
    };
    let min_x = read("MinX")?;
    let max_x = read("MaxX")?;
    let min_y = read("MinY")?;
    let max_y = read("MaxY")?;
    if max_x <= min_x || max_y <= min_y {
        return Err(invalid(
            "scopecrop.scope_bounds",
            format!(
                "scope box `{name}` must have max > min on both axes, got \
                 min=({min_x}, {min_y}) max=({max_x}, {max_y})"
            ),
        ));
    }
    let crop = ViewCrop {
        min_x,
        min_y,
        max_x,
        max_y,
    };
    crop.validate().map_err(|error| {
        invalid(
            "scopecrop.scope_bounds",
            format!("scope box `{name}` bounds are invalid: {error}"),
        )
    })?;
    Ok(crop)
}

impl Application {
    /// `SCOPECROP <name...>`: apply the named scope box's XY rectangle as the
    /// active 2D viewport's crop region.
    pub(crate) fn scope_crop(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        {
            let viewport = self
                .workspace
                .viewports
                .get(&command.viewport)
                .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
            if viewport.view_mode.kind() != ProjectionKind::TwoD {
                return Err(CadError::Unsupported(
                    "scopecrop.requires_2d: the scope-box crop is a 2D plan-view setting; switch \
                     to the plan view first"
                        .into(),
                ));
            }
        }
        let raw_name = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ScopeCrop(input)) => input.name.clone(),
            _ => return Err(invalid("scopecrop.payload", "SCOPECROP takes <name...>")),
        };
        let name = validate_scope_crop_name(&raw_name)?;
        // Everything up to `ensure_plan_view_range` is read-only, so every
        // refusal leaves the viewport, document, revision and undo untouched.
        let (scope_box_id, crop, same_name_count) = {
            let drawing = self.drawing(command.document)?;
            let mut matches = drawing.bim_elements().iter().filter(|(_, element)| {
                element.category.as_deref() == Some("scope_box")
                    && element.pset_text("Identity Data", "Name") == Some(name.as_str())
            });
            let Some((&id, element)) = matches.next() else {
                return Err(invalid(
                    "scopecrop.not_found",
                    format!("no scope box named `{name}` in this document"),
                ));
            };
            // `bim_elements()` is a `BTreeMap`, so the first match is the
            // lowest entity id; keep counting to report same-name ambiguity.
            let count = 1 + matches.count();
            (id, scope_box_crop(element, &name)?, count)
        };
        self.ensure_plan_view_range(command);
        let Some(viewport) = self.workspace.viewports.get(&command.viewport) else {
            return Err(CadError::InvalidInput("unknown viewport".into()));
        };
        let Some(mut range) = viewport.view_range else {
            return Err(invalid(
                "scopecrop.view_range",
                "the active 2D viewport has no plan range to crop; set a view range first",
            ));
        };
        range.crop = Some(crop);
        range.validate()?;
        let viewport = self.viewport_mut(command)?;
        viewport.view_range = Some(range);
        let duplicate_note = if same_name_count > 1 {
            format!(
                "; {same_name_count} scope boxes share this name, the lowest entity id \
                 ({}) was used",
                scope_box_id.0
            )
        } else {
            String::new()
        };
        Ok(view_outcome(
            "scopecrop.applied",
            format!(
                "SCOPECROP: cropped viewport {} to scope box `{name}` (entity {}): \
                 min=({}, {}) max=({}, {}); crop applied to this active 2D viewport only \
                 (the scope box is not linked to other views){}",
                command.viewport.0,
                scope_box_id.0,
                crop.min_x,
                crop.min_y,
                crop.max_x,
                crop.max_y,
                duplicate_note
            ),
        ))
    }
}
