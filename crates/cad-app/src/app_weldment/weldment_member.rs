#![allow(unused_imports, unused_macros)]
use super::*;

/// One welded structural member: the created body and its source line.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldmentMember {
    pub entity: EntityId,
    pub line: EntityId,
    pub size: f64,
    /// The catalog profile this member was built from, when it used one.
    pub profile: Option<String>,
    /// The fixed-angle end trim applied to the member's far end, if any.
    pub end_trim: Option<f64>,
}
impl WeldmentMember {
    pub fn to_json(&self) -> serde_json::Value {
        let mut row = serde_json::json!({
            "entity": self.entity.0,
            "line": self.line.0,
            "size": self.size,
        });
        if let Some(profile) = &self.profile {
            row["profile"] = serde_json::Value::String(profile.clone());
        }
        if let Some(angle) = self.end_trim {
            row["end_trim"] = serde_json::json!(angle);
        }
        row
    }

    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "weldment.row: the row is not an object".to_string())?;
        let entity = object
            .get("entity")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no entity".to_string())?;
        let line = object
            .get("line")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no line".to_string())?;
        let size = object
            .get("size")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.row: the row has no size".to_string())?;
        if !(size.is_finite() && size > 0.0 && size <= 200.0) {
            return Err("weldment.size: the member size is out of range".into());
        }
        let profile = match object.get("profile") {
            None => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| "weldment.row: profile is not a string".to_string())?
                    .to_string(),
            ),
        };
        let end_trim = match object.get("end_trim") {
            None => None,
            Some(value) => Some(
                value
                    .as_f64()
                    .ok_or_else(|| "weldment.row: end_trim is not a number".to_string())?,
            ),
        };
        if let Some(angle) = end_trim {
            if !(angle.is_finite() && angle > 0.0 && angle <= 60.0) {
                return Err("weldment.trim_angle: the stored end trim is out of range".into());
            }
        }
        Ok(Self {
            entity: EntityId(entity as u128),
            line: EntityId(line as u128),
            size,
            profile,
            end_trim,
        })
    }
}
/// A document-level weldment profile: a solid rectangle or a square tube.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldProfile {
    pub name: String,
    pub width: f64,
    pub height: f64,
    /// `Some(wall)` is a square tube; `None` is a solid rectangle.
    pub wall: Option<f64>,
}
impl WeldProfile {
    pub fn rect(name: impl Into<String>, width: f64, height: f64) -> Self {
        Self {
            name: name.into(),
            width,
            height,
            wall: None,
        }
    }

    pub fn tube(name: impl Into<String>, size: f64, wall: f64) -> Self {
        Self {
            name: name.into(),
            width: size,
            height: size,
            wall: Some(wall),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty()
            || name.len() > 32
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err(format!(
                "weldment.profile_name: {name:?} must be 1..=32 letters/digits/_-. "
            ));
        }
        if !(self.width.is_finite() && (1.0..=500.0).contains(&self.width))
            || !(self.height.is_finite() && (1.0..=500.0).contains(&self.height))
        {
            return Err("weldment.profile_size: section sizes must be within 1..=500".into());
        }
        if let Some(wall) = self.wall {
            if !(wall.is_finite() && wall > 0.0 && wall * 2.0 < self.width.min(self.height)) {
                return Err(format!(
                    "weldment.profile_wall: wall {wall} must be positive and less than half the section"
                ));
            }
        }
        Ok(())
    }

    pub fn inner(&self) -> Option<(f64, f64)> {
        self.wall
            .map(|wall| (self.width - wall * 2.0, self.height - wall * 2.0))
    }

    pub fn to_json(&self) -> serde_json::Value {
        let mut row = serde_json::json!({
            "name": self.name,
            "kind": if self.wall.is_some() { "tube" } else { "rect" },
            "width": self.width,
            "height": self.height,
        });
        if let Some(wall) = self.wall {
            row["wall"] = serde_json::json!(wall);
        }
        row
    }

    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "weldment.profile_row: the row is not an object".to_string())?;
        let name = object
            .get("name")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "weldment.profile_row: the row has no name".to_string())?
            .to_string();
        let width = object
            .get("width")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.profile_row: the row has no width".to_string())?;
        let height = object
            .get("height")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.profile_row: the row has no height".to_string())?;
        let kind = object
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("rect");
        let profile = match kind {
            "rect" => Self::rect(name, width, height),
            "tube" => {
                let wall = object
                    .get("wall")
                    .and_then(serde_json::Value::as_f64)
                    .ok_or_else(|| "weldment.profile_row: a tube needs a wall".to_string())?;
                if (width - height).abs() > 1e-9 {
                    return Err("weldment.profile_row: tubes must be square".into());
                }
                Self::tube(name, width, wall)
            }
            other => return Err(format!("weldment.profile_row: unknown kind {other:?}")),
        };
        profile.validate()?;
        Ok(profile)
    }
}
/// One derived cut-list row: a section and the members that use it.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldmentCutRow {
    pub section: String,
    /// `"profile"` when a catalog profile names the section, `"square"` for
    /// `STRUCTURALMEMBER <size>` members.
    pub kind: &'static str,
    pub size: f64,
    pub length: f64,
    pub quantity: u32,
}
impl WeldmentCutRow {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "section": self.section,
            "kind": self.kind,
            "size": self.size,
            "length": self.length,
            "quantity": self.quantity,
        })
    }
}
/// Derive the weldment cut list from the persisted member rows.
///
/// Members are grouped by their catalog profile name (or by `SQUARE <size>` for
/// size-based members); lengths come from the source LINE, quantity is the member
/// count. Members whose source line is gone are skipped, never guessed.
pub fn weldment_cut_rows(
    members: &[WeldmentMember],
    drawing: &cad_db::DrawingDatabase,
) -> Vec<WeldmentCutRow> {
    let mut rows: std::collections::BTreeMap<String, WeldmentCutRow> = Default::default();
    for member in members {
        let Some(entity) = drawing.entity(member.line) else {
            continue;
        };
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            continue;
        };
        let length = (end.x - start.x)
            .hypot(end.y - start.y)
            .hypot(end.z - start.z);
        if !(length.is_finite() && length > 0.0) {
            continue;
        }
        let (section, kind) = match &member.profile {
            Some(profile) => (profile.clone(), "profile"),
            None => (format!("SQUARE {}", member.size), "square"),
        };
        let row = rows.entry(section.clone()).or_insert(WeldmentCutRow {
            section,
            kind,
            size: member.size,
            length: 0.0,
            quantity: 0,
        });
        row.length += length;
        row.quantity += 1;
    }
    rows.into_values().collect()
}
/// One typed weld symbol attached to a weld bead and printed on the drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldSymbol {
    pub member: EntityId,
    pub kind: String,
    pub length: f64,
    pub angle: f64,
}
impl WeldSymbol {
    pub const KINDS: [&'static str; 6] = ["FILLET", "SQUARE", "V", "BEVEL", "U", "J"];

    pub fn validate(&self) -> Result<(), String> {
        if !Self::KINDS.contains(&self.kind.as_str()) {
            return Err(format!(
                "weldment.symbol_kind: expected one of {:?}, got {:?}",
                Self::KINDS,
                self.kind
            ));
        }
        if !(self.length.is_finite() && self.length > 0.0 && self.length <= 1_000.0) {
            return Err("weldment.symbol_length: the length must be within 0..=1000".into());
        }
        if !(self.angle.is_finite() && (0.0..=90.0).contains(&self.angle)) {
            return Err("weldment.symbol_angle: the angle must be within 0..=90".into());
        }
        Ok(())
    }

    pub fn text(&self) -> String {
        format!("{} L{:.2} A{:.0}", self.kind, self.length, self.angle)
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "member": self.member.0,
            "kind": self.kind,
            "length": self.length,
            "angle": self.angle,
        })
    }

    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "weldment.symbol_row: the row is not an object".to_string())?;
        let symbol = Self {
            member: EntityId(
                object
                    .get("member")
                    .and_then(serde_json::Value::as_u64)
                    .ok_or_else(|| "weldment.symbol_row: the row has no member".to_string())?
                    as u128,
            ),
            kind: object
                .get("kind")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| "weldment.symbol_row: the row has no kind".to_string())?
                .to_string(),
            length: object
                .get("length")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| "weldment.symbol_row: the row has no length".to_string())?,
            angle: object
                .get("angle")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| "weldment.symbol_row: the row has no angle".to_string())?,
        };
        symbol.validate()?;
        Ok(symbol)
    }
}
pub(crate) fn extrude_member(
    modeler: &dyn cad_kernel_adapter::SolidModeler,
    stamp: &TaskStamp,
    profile: &[BrepCurve],
    direction: Point3,
    distance: f64,
) -> CadResult<cad_domain::BrepData> {
    let result = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            },
        },
        &|| false,
    )?;
    match result.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => Ok(brep),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "solid.kernel_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "weldment.mass: the modeler answered a member with mass properties".into(),
        )),
    }
}
pub(crate) fn subtract_member(
    modeler: &dyn cad_kernel_adapter::SolidModeler,
    stamp: &TaskStamp,
    outer: &cad_domain::BrepData,
    inner: &cad_domain::BrepData,
) -> CadResult<cad_domain::BrepData> {
    let result = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Boolean {
                op: BooleanOp::Subtract,
                left: outer,
                right: inner,
            },
        },
        &|| false,
    )?;
    match result.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => Ok(brep),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "solid.kernel_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "weldment.mass: the modeler answered a boolean with mass properties".into(),
        )),
    }
}
/// One `WELDPROFILE` catalog edit.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldProfileInput {
    pub action: String,
    pub name: String,
    /// `RECT`, `TUBE` (empty for rename/delete).
    pub kind: String,
    pub width: f64,
    pub height: f64,
    pub wall: f64,
    pub rename_to: String,
}
