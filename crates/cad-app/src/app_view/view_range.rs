//! `VIEWRANGE` — the active 2D viewport's plan range (top/cut/bottom/depth and
//! optional crop).
//!
//! This is **view state**: it never writes `cad-db`, the document revision,
//! `cad-history` or a `ChangeSet`. The scene builder reads it and clips the
//! display; the cut plane's intersection is drawn as the plan contour. A bare
//! `VIEWRANGE` reports the current range. The command is defined only in the 2D
//! plan observation; a 3D view refuses by name.
use super::*;

use cad_domain::{Unit, ViewRange};

impl Application {
    /// Apply one `VIEWRANGE` line to the active viewport.
    pub(crate) fn view_range(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let viewport = self
            .workspace
            .viewports
            .get(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        if viewport.view_mode.kind() != ProjectionKind::TwoD {
            return Err(CadError::Unsupported(
                "viewrange.requires_2d: the plan range is a 2D plan-view setting; switch to the \
                 plan view first"
                    .into(),
            ));
        }
        let current = viewport.view_range;
        let level = viewport.work_plane.origin.z;
        let command_range = match &command.payload {
            CommandPayload::ViewRange(edit) => *edit,
            // The bare selector reports the current range and changes nothing.
            CommandPayload::None => {
                return Ok(view_outcome(
                    "viewrange.report",
                    match current {
                        Some(range) => format!(
                            "VIEWRANGE: top {} cut {} bottom {} depth {}{}",
                            range.top,
                            range.cut,
                            range.bottom,
                            range.depth,
                            range
                                .crop
                                .map(|crop| format!(
                                    ", crop [{},{}]-[{},{}]",
                                    crop.min_x, crop.min_y, crop.max_x, crop.max_y
                                ))
                                .unwrap_or_default()
                        ),
                        None => "VIEWRANGE: no plan range is set".to_string(),
                    },
                ))
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "viewrange.payload: VIEWRANGE takes TOP/CUT/BOTTOM/DEPTH <height>, CROP \
                     <x1> <y1> <x2> <y2>|OFF, or OFF"
                        .into(),
                ))
            }
        };
        if matches!(command_range, ViewRangeCommand::Clear) {
            let viewport = self.viewport_mut(command)?;
            viewport.view_range = None;
            return Ok(view_outcome(
                "viewrange.set",
                "VIEWRANGE: the plan range was cleared".to_string(),
            ));
        }
        let mut range =
            current.unwrap_or_else(|| Self::default_view_range(self, command.document, level));
        let mut crop_changed = false;
        match command_range {
            ViewRangeCommand::Top(value) => range.top = checked_elevation(value, "top")?,
            ViewRangeCommand::Cut(value) => range.cut = checked_elevation(value, "cut")?,
            ViewRangeCommand::Bottom(value) => range.bottom = checked_elevation(value, "bottom")?,
            ViewRangeCommand::Depth(value) => range.depth = checked_elevation(value, "depth")?,
            ViewRangeCommand::Set {
                top,
                cut,
                bottom,
                depth,
            } => {
                range.top = checked_elevation(top, "top")?;
                range.cut = checked_elevation(cut, "cut")?;
                range.bottom = checked_elevation(bottom, "bottom")?;
                range.depth = checked_elevation(depth, "depth")?;
            }
            ViewRangeCommand::Crop(crop) => {
                if let Some(crop) = crop {
                    crop.validate()?;
                }
                range.crop = crop;
                crop_changed = true;
            }
            ViewRangeCommand::Clear => unreachable!("handled above"),
        }
        range.validate()?;
        let viewport = self.viewport_mut(command)?;
        viewport.view_range = Some(range);
        Ok(view_outcome(
            "viewrange.set",
            format!(
                "VIEWRANGE: top {} cut {} bottom {} depth {}{}",
                range.top,
                range.cut,
                range.bottom,
                range.depth,
                if crop_changed && range.crop.is_none() {
                    ", crop cleared"
                } else {
                    ""
                }
            ),
        ))
    }

    /// Install our declared default plan range when the viewport has none.
    ///
    /// Called when a command enters the 2D plan observation (the `PLAN` command,
    /// a `cad_set_view` plan preset, `VIEWSOURCE`, `SWITCH2D3D` back to 2D and
    /// `RESETVIEW`). An explicitly set or cleared range is never overwritten.
    pub(crate) fn ensure_plan_view_range(&mut self, command: &Command) {
        let Some(viewport) = self.workspace.viewports.get(&command.viewport) else {
            return;
        };
        if viewport.view_range.is_some() || viewport.view_mode.kind() != ProjectionKind::TwoD {
            return;
        }
        let level = viewport.work_plane.origin.z;
        let range = self.default_view_range(command.document, level);
        if let Some(viewport) = self.workspace.viewports.get_mut(&command.viewport) {
            viewport.view_range = Some(range);
        }
    }

    /// Our default plan range for one level: cut 1.2 m above the level, top
    /// 1.2 m above the cut, bottom at the level and view depth 1.2 m below.
    ///
    /// The offset is converted from metres into the document's own source unit;
    /// `DrawingUnits` (no declared metric) keeps `1.2` units. This is a declared
    /// default, not a claim about a Revit template.
    fn default_view_range(&self, document: DocumentId, level: f64) -> ViewRange {
        let metres_in_units = self
            .workspace
            .documents
            .get(&document)
            .map(|document| 1.2 / metres_in_unit(document.units.source.clone()))
            .unwrap_or(1.0);
        ViewRange::default_for_level(level, metres_in_units)
    }
}

fn checked_elevation(value: f64, field: &str) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > crate::render_scene::MAX_PLAN_CUT {
        return Err(CadError::InvalidInput(format!(
            "viewrange.{field}: the elevation must be finite and within ±{}",
            crate::render_scene::MAX_PLAN_CUT
        )));
    }
    Ok(value)
}

pub(crate) fn metres_in_unit(unit: Unit) -> f64 {
    match unit {
        Unit::Millimeter => 0.001,
        Unit::Centimeter => 0.01,
        Unit::Meter => 1.0,
        Unit::Inch => 0.0254,
        Unit::Foot => 0.3048,
        Unit::DrawingUnits => 1.0,
    }
}
