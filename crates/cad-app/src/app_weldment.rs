//! Weldment structural members (`STRUCTURALMEMBER <size>`).
//!
//! The bounded weldment slice: each selected **vertical (Z-aligned)** model LINE
//! becomes a square-section solid member, extruded along the line with the
//! injected modeler. Members are new `Body3d` rows and are recorded as
//! `tables/weldment.json` rows (minor 44) for the FeatureManager tree. Gussets,
//! end caps, weld beads, profiles from a library, and horizontal/skewed members
//! are explicit boundaries.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{BrepCurve, EntityId, Point3, SemanticGeometry, TaskStamp};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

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

fn extrude_member(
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

fn subtract_member(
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

/// One end cap: the created plate, its structural member and the thickness.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldmentEndCap {
    pub entity: EntityId,
    pub member: EntityId,
    pub thickness: f64,
}

impl WeldmentEndCap {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "entity": self.entity.0,
            "member": self.member.0,
            "thickness": self.thickness,
        })
    }

    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "weldment.row: the row is not an object".to_string())?;
        let entity = object
            .get("entity")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no entity".to_string())?;
        let member = object
            .get("member")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no member".to_string())?;
        let thickness = object
            .get("thickness")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.row: the row has no thickness".to_string())?;
        if !(thickness.is_finite() && thickness > 0.0 && thickness <= 50.0) {
            return Err("weldment.thickness: the cap thickness is out of range".into());
        }
        Ok(Self {
            entity: EntityId(entity as u128),
            member: EntityId(member as u128),
            thickness,
        })
    }
}

/// One gusset plate between two structural members.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldmentGusset {
    pub entity: EntityId,
    pub member_a: EntityId,
    pub member_b: EntityId,
    pub height: f64,
    pub thickness: f64,
}

impl WeldmentGusset {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "entity": self.entity.0,
            "member_a": self.member_a.0,
            "member_b": self.member_b.0,
            "height": self.height,
            "thickness": self.thickness,
        })
    }

    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "weldment.row: the row is not an object".to_string())?;
        let entity = object
            .get("entity")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no entity".to_string())?;
        let member_a = object
            .get("member_a")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no member_a".to_string())?;
        let member_b = object
            .get("member_b")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no member_b".to_string())?;
        let height = object
            .get("height")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.row: the row has no height".to_string())?;
        let thickness = object
            .get("thickness")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.row: the row has no thickness".to_string())?;
        if !(height.is_finite() && height > 0.0 && height <= 500.0) {
            return Err("weldment.gusset_height: the gusset height is out of range".into());
        }
        if !(thickness.is_finite() && thickness > 0.0 && thickness <= 50.0) {
            return Err("weldment.thickness: the gusset thickness is out of range".into());
        }
        Ok(Self {
            entity: EntityId(entity as u128),
            member_a: EntityId(member_a as u128),
            member_b: EntityId(member_b as u128),
            height,
            thickness,
        })
    }
}

/// One fillet weld bead along the line between two structural members.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldmentWeld {
    pub entity: EntityId,
    pub member_a: EntityId,
    pub member_b: EntityId,
    pub leg: f64,
    pub length: f64,
}

impl WeldmentWeld {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "entity": self.entity.0,
            "member_a": self.member_a.0,
            "member_b": self.member_b.0,
            "leg": self.leg,
            "length": self.length,
        })
    }

    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "weldment.row: the row is not an object".to_string())?;
        let entity = object
            .get("entity")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no entity".to_string())?;
        let member_a = object
            .get("member_a")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no member_a".to_string())?;
        let member_b = object
            .get("member_b")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "weldment.row: the row has no member_b".to_string())?;
        let leg = object
            .get("leg")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.row: the row has no leg".to_string())?;
        let length = object
            .get("length")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "weldment.row: the row has no length".to_string())?;
        if !(leg.is_finite() && leg > 0.0 && leg <= 50.0) {
            return Err("weldment.weld_leg: the weld leg is out of range".into());
        }
        if !(length.is_finite() && length > 0.0) {
            return Err("weldment.weld_length: the weld length is out of range".into());
        }
        Ok(Self {
            entity: EntityId(entity as u128),
            member_a: EntityId(member_a as u128),
            member_b: EntityId(member_b as u128),
            leg,
            length,
        })
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// A square profile perpendicular to `direction`, centred at `start`.
fn section_profile(start: &Point3, direction: &Point3, width: f64, height: f64) -> Vec<BrepCurve> {
    let half_u = width * 0.5;
    let half_v = height * 0.5;
    let helper = if direction.z.abs() < 0.9 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    };
    let cross = |a: &Point3, b: &Point3| Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    };
    let normalize = |v: Point3| {
        let length = v.x.hypot(v.y).hypot(v.z);
        Point3 {
            x: v.x / length,
            y: v.y / length,
            z: v.z / length,
        }
    };
    let u = normalize(cross(direction, &helper));
    let v = normalize(cross(direction, &u));
    let corners = [
        (-half_u, -half_v),
        (half_u, -half_v),
        (half_u, half_v),
        (-half_u, half_v),
    ];
    let point = |cu: f64, cv: f64| Point3 {
        x: start.x + u.x * cu + v.x * cv,
        y: start.y + u.y * cu + v.y * cv,
        z: start.z + u.z * cu + v.z * cv,
    };
    let mut curves = Vec::with_capacity(4);
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) % 4];
        curves.push(BrepCurve::Line {
            start: point(a.0, a.1),
            end: point(b.0, b.1),
        });
    }
    curves
}

/// The square profile at the line's start, in the XY plane, extruded along Z.
fn square_profile(x: f64, y: f64, z: f64, size: f64) -> Vec<BrepCurve> {
    let half = size * 0.5;
    let corners = [
        (x - half, y - half),
        (x + half, y - half),
        (x + half, y + half),
        (x - half, y + half),
    ];
    let mut curves = Vec::with_capacity(4);
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) % 4];
        curves.push(BrepCurve::Line {
            start: Point3 { x: a.0, y: a.1, z },
            end: Point3 { x: b.0, y: b.1, z },
        });
    }
    curves
}

impl Application {
    /// `STRUCTURALMEMBER <size>` / `STRUCTURALMEMBER PROFILE <name>`.
    pub(crate) fn structural_member(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (size, profile) = match &command.payload {
            CommandPayload::StructuralMember(size) => {
                if !(size.is_finite() && (1.0..=200.0).contains(size)) {
                    return Err(invalid(
                        "weldment.size",
                        "the member size must be within 1..=200 model units",
                    ));
                }
                (Some(*size), None)
            }
            CommandPayload::StructuralMemberProfile(name) => {
                let profile = session
                    .weld_profiles
                    .iter()
                    .find(|profile| profile.name == *name)
                    .cloned()
                    .ok_or_else(|| {
                        invalid(
                            "weldment.profile_missing",
                            format!("profile {name:?} is not in the document catalog"),
                        )
                    })?;
                (None, Some(profile))
            }
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "STRUCTURALMEMBER takes a size or a PROFILE <name> payload",
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "weldment.selection",
                "STRUCTURALMEMBER needs one or more selected straight lines",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut lines: Vec<(EntityId, Point3, Point3)> = Vec::with_capacity(refs.len());
        for reference in &refs {
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "weldment.line",
                    format!("selected entity {} does not exist", reference.entity.0),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                return Err(invalid(
                    "weldment.line",
                    format!("entity {} is not a LINE", reference.entity.0),
                ));
            };
            let length = (end.x - start.x)
                .hypot(end.y - start.y)
                .hypot(end.z - start.z);
            if !(length.is_finite() && length > 1e-6) {
                return Err(invalid(
                    "weldment.axis",
                    format!("selected line {} is degenerate", reference.entity.0),
                ));
            }
            lines.push((reference.entity, *start, *end));
        }
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let (width, height, inner) = match &profile {
            Some(profile) => (profile.width, profile.height, profile.inner()),
            None => {
                let size = size.unwrap_or(1.0);
                (size, size, None)
            }
        };
        let stamp = TaskStamp::new(document_id, session.generation);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut created: Vec<WeldmentMember> = Vec::new();
        for (line, start, end) in lines {
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let dz = end.z - start.z;
            let distance = dx.hypot(dy).hypot(dz);
            let direction = Point3 {
                x: dx / distance,
                y: dy / distance,
                z: dz / distance,
            };
            let profile_curves = section_profile(&start, &direction, width, height);
            let mut brep = extrude_member(
                modeler.as_ref(),
                &stamp,
                &profile_curves,
                direction,
                distance,
            )?;
            if let Some((inner_w, inner_h)) = inner {
                let inner_start = Point3 {
                    x: start.x - direction.x,
                    y: start.y - direction.y,
                    z: start.z - direction.z,
                };
                let inner_curves = section_profile(&inner_start, &direction, inner_w, inner_h);
                let inner_brep = extrude_member(
                    modeler.as_ref(),
                    &stamp,
                    &inner_curves,
                    direction,
                    distance + 2.0,
                )?;
                brep = subtract_member(modeler.as_ref(), &stamp, &brep, &inner_brep)?;
            }
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            let id = candidate.allocate_entity_id();
            let layer = candidate
                .entity(line)
                .map(|entity| entity.layer)
                .unwrap_or(LayerId(0));
            let entity = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDb3dSolid".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer,
                space: SpaceId::Model,
                geometry: SemanticGeometry::Body3d(Box::new(body)),
                draw_order: 0,
            };
            changes.push((id, Some(entity.clone())));
            patches.push(drawing_patch(id, None, Some(entity)));
            created.push(WeldmentMember {
                entity: id,
                line,
                size: width.max(height),
                profile: profile.as_ref().map(|profile| profile.name.clone()),
                end_trim: None,
            });
        }
        let member_profile = profile.as_ref().map(|profile| profile.name.clone());
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "structuralmember",
            transaction,
            &[],
            changes,
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "structuralmember", patches),
        )?;
        session.weldment_members.extend(created.iter().cloned());
        Ok(CommandOutcome {
            objects: created
                .iter()
                .map(|member| ObjectId(member.entity.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "weldment.member_created".into(),
                message: format!(
                    "STRUCTURALMEMBER: created {} member(s) from {}; gussets, end caps, weld                      beads and end trims are separate commands",
                    created.len(),
                    member_profile.unwrap_or_else(|| format!("a {width}x{height} section"))
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `ENDCAP <thickness>`: close the top of selected welded members with plates.
    pub(crate) fn end_cap(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let thickness = match &command.payload {
            CommandPayload::EndCap(thickness) => *thickness,
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "ENDCAP takes a thickness in model units",
                ))
            }
        };
        if !(thickness.is_finite() && (0.5..=50.0).contains(&thickness)) {
            return Err(invalid(
                "weldment.thickness",
                "the end-cap thickness must be within 0.5..=50 model units",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "weldment.selection",
                "ENDCAP needs one or more selected structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        // Resolve each selected body to its member row and source line first.
        let mut targets: Vec<(EntityId, f64, f64, f64, f64)> = Vec::with_capacity(refs.len());
        for reference in &refs {
            let member = session
                .weldment_members
                .iter()
                .find(|member| member.entity == reference.entity)
                .ok_or_else(|| {
                    invalid(
                        "weldment.member",
                        format!("entity {} is not a structural member", reference.entity.0),
                    )
                })?
                .clone();
            let line = drawing.entity(member.line).ok_or_else(|| {
                invalid(
                    "weldment.line_missing",
                    format!(
                        "member {} source line {} is gone",
                        member.entity.0, member.line.0
                    ),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &line.geometry else {
                return Err(invalid(
                    "weldment.line_missing",
                    format!("member {} source line is not a LINE", member.entity.0),
                ));
            };
            let top = start.z.max(end.z);
            targets.push((member.entity, start.x, start.y, top, member.size));
        }
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document_id, session.generation);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut created: Vec<WeldmentEndCap> = Vec::new();
        for (member, x, y, top, size) in targets {
            let profile = square_profile(x, y, top, size);
            let result = execute_solid(
                modeler.as_ref(),
                &SolidRequest {
                    stamp: stamp.clone(),
                    operation: SolidOperation::ExtrudeProfile {
                        profile: &profile,
                        direction: Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                        distance: thickness,
                    },
                },
                &|| false,
            )?;
            let brep = match result.outcome {
                SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
                SolidOutcome::Unsupported { reason } => {
                    return Err(CadError::Unsupported(format!(
                        "{}: {}",
                        reason.code, reason.detail
                    )))
                }
                SolidOutcome::Failed { diagnostics } => {
                    return Err(CadError::Unsupported(format!(
                        "solid.kernel_failed: {}",
                        crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                    )))
                }
                SolidOutcome::Success(SolidProduct::Mass(_)) => {
                    return Err(CadError::Invariant(
                        "weldment.mass: the modeler answered an end cap with mass properties"
                            .into(),
                    ))
                }
            };
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            let id = candidate.allocate_entity_id();
            let entity = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDb3dSolid".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Body3d(Box::new(body)),
                draw_order: 0,
            };
            changes.push((id, Some(entity.clone())));
            patches.push(drawing_patch(id, None, Some(entity)));
            created.push(WeldmentEndCap {
                entity: id,
                member,
                thickness,
            });
        }
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "endcap",
            transaction,
            &[],
            changes,
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "endcap", patches),
        )?;
        session.weldment_caps.extend(created.iter().cloned());
        Ok(CommandOutcome {
            objects: created
                .iter()
                .map(|cap| ObjectId(cap.entity.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "weldment.cap_created".into(),
                message: format!(
                    "ENDCAP: closed {} member top(s) with {thickness}-unit plates; gussets, weld                      beads, profile libraries and cap trimming are NOT IMPLEMENTED",
                    created.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `GUSSET <height> <thickness>`: a triangular plate between two members.
    pub(crate) fn gusset(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (height, thickness) = match &command.payload {
            CommandPayload::Gusset { height, thickness } => (*height, *thickness),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "GUSSET takes a Gusset { height, thickness } payload",
                ))
            }
        };
        if !(height.is_finite() && (1.0..=500.0).contains(&height)) {
            return Err(invalid(
                "weldment.gusset_height",
                "the gusset height must be within 1..=500 model units",
            ));
        }
        if !(thickness.is_finite() && (0.5..=50.0).contains(&thickness)) {
            return Err(invalid(
                "weldment.thickness",
                "the gusset thickness must be within 0.5..=50 model units",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.len() != 2 {
            return Err(invalid(
                "weldment.gusset_selection",
                "GUSSET needs exactly two selected structural members",
            ));
        }
        if refs[0].entity == refs[1].entity {
            return Err(invalid(
                "weldment.gusset_selection",
                "GUSSET needs two different structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut members = Vec::with_capacity(2);
        for reference in &refs {
            let member = session
                .weldment_members
                .iter()
                .find(|member| member.entity == reference.entity)
                .ok_or_else(|| {
                    invalid(
                        "weldment.member",
                        format!("entity {} is not a structural member", reference.entity.0),
                    )
                })?
                .clone();
            let line = drawing.entity(member.line).ok_or_else(|| {
                invalid(
                    "weldment.line_missing",
                    format!("member {} source line is gone", member.entity.0),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &line.geometry else {
                return Err(invalid(
                    "weldment.line_missing",
                    format!("member {} source line is not a LINE", member.entity.0),
                ));
            };
            members.push((member, *start, *end));
        }
        let (a, b) = (&members[0], &members[1]);
        let base_a = a.1.z.min(a.2.z);
        let base_b = b.1.z.min(b.2.z);
        if (base_a - base_b).abs() > 1e-6 {
            return Err(invalid(
                "weldment.gusset_base",
                "both members must start at the same Z for a gusset",
            ));
        }
        let length_a = (a.1.z - a.2.z).abs();
        let length_b = (b.1.z - b.2.z).abs();
        if height > length_a.min(length_b) + 1e-9 {
            return Err(invalid(
                "weldment.gusset_height",
                format!(
                    "the gusset height {height} exceeds the shorter member ({:.3})",
                    length_a.min(length_b)
                ),
            ));
        }
        let dx = b.1.x - a.1.x;
        let dy = b.1.y - a.1.y;
        let span = dx.hypot(dy);
        if span <= 1e-6 {
            return Err(invalid(
                "weldment.gusset_span",
                "the two members share the same XY position",
            ));
        }
        let normal = Point3 {
            x: -dy / span,
            y: dx / span,
            z: 0.0,
        };
        let offset = -thickness * 0.5;
        let z = base_a;
        let profile = vec![
            BrepCurve::Line {
                start: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z,
                },
                end: Point3 {
                    x: b.1.x + normal.x * offset,
                    y: b.1.y + normal.y * offset,
                    z,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: b.1.x + normal.x * offset,
                    y: b.1.y + normal.y * offset,
                    z,
                },
                end: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z: z + height,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z: z + height,
                },
                end: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z,
                },
            },
        ];
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document_id, session.generation);
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: stamp.clone(),
                operation: SolidOperation::ExtrudeProfile {
                    profile: &profile,
                    direction: normal,
                    distance: thickness,
                },
            },
            &|| false,
        )?;
        let brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "weldment.mass: the modeler answered a gusset with mass properties".into(),
                ))
            }
        };
        let body = crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let id = candidate.allocate_entity_id();
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id.0),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(body)),
            draw_order: 0,
        };
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "gusset",
            transaction,
            &[],
            vec![(id, Some(entity.clone()))],
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "gusset",
                vec![drawing_patch(id, None, Some(entity))],
            ),
        )?;
        let gusset = WeldmentGusset {
            entity: id,
            member_a: a.0.entity,
            member_b: b.0.entity,
            height,
            thickness,
        };
        session.weldment_gussets.push(gusset.clone());
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.gusset_created".into(),
                message: format!(
                    "GUSSET: created a {height} x {thickness} triangular plate between members {}                      and {}; end trimming, weld beads, profile libraries and skewed members are                      NOT IMPLEMENTED",
                    a.0.entity.0, b.0.entity.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `WELDBEAD <leg> <length>`: a fillet bead along the base between members.
    pub(crate) fn weld_bead(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (leg, length) = match &command.payload {
            CommandPayload::WeldBead { leg, length } => (*leg, *length),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "WELDBEAD takes a WeldBead { leg, length } payload",
                ))
            }
        };
        if !(leg.is_finite() && (1.0..=50.0).contains(&leg)) {
            return Err(invalid(
                "weldment.weld_leg",
                "the weld leg must be within 1..=50 model units",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.len() != 2 || refs[0].entity == refs[1].entity {
            return Err(invalid(
                "weldment.weld_selection",
                "WELDBEAD needs exactly two different selected structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut members = Vec::with_capacity(2);
        for reference in &refs {
            let member = session
                .weldment_members
                .iter()
                .find(|member| member.entity == reference.entity)
                .ok_or_else(|| {
                    invalid(
                        "weldment.member",
                        format!("entity {} is not a structural member", reference.entity.0),
                    )
                })?
                .clone();
            let line = drawing.entity(member.line).ok_or_else(|| {
                invalid(
                    "weldment.line_missing",
                    format!("member {} source line is gone", member.entity.0),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &line.geometry else {
                return Err(invalid(
                    "weldment.line_missing",
                    format!("member {} source line is not a LINE", member.entity.0),
                ));
            };
            members.push((member, *start, *end));
        }
        let (a, b) = (&members[0], &members[1]);
        let base_a = a.1.z.min(a.2.z);
        let base_b = b.1.z.min(b.2.z);
        if (base_a - base_b).abs() > 1e-6 {
            return Err(invalid(
                "weldment.weld_base",
                "both members must start at the same Z for a base weld",
            ));
        }
        let dx = b.1.x - a.1.x;
        let dy = b.1.y - a.1.y;
        let span = dx.hypot(dy);
        if span <= 1e-6 {
            return Err(invalid(
                "weldment.weld_span",
                "the two members share the same XY position",
            ));
        }
        if !(length.is_finite() && length > 0.0 && length <= span + 1e-9) {
            return Err(invalid(
                "weldment.weld_length",
                format!("the weld length must be within 0..={span:.3}"),
            ));
        }
        let direction = Point3 {
            x: dx / span,
            y: dy / span,
            z: 0.0,
        };
        let normal = Point3 {
            x: -direction.y,
            y: direction.x,
            z: 0.0,
        };
        let z = base_a;
        let start = Point3 {
            x: a.1.x,
            y: a.1.y,
            z,
        };
        let profile = vec![
            BrepCurve::Line {
                start,
                end: Point3 {
                    x: start.x + normal.x * leg,
                    y: start.y + normal.y * leg,
                    z,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: start.x + normal.x * leg,
                    y: start.y + normal.y * leg,
                    z,
                },
                end: Point3 {
                    x: start.x,
                    y: start.y,
                    z: z + leg,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: start.x,
                    y: start.y,
                    z: z + leg,
                },
                end: start,
            },
        ];
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document_id, session.generation);
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: stamp.clone(),
                operation: SolidOperation::ExtrudeProfile {
                    profile: &profile,
                    direction,
                    distance: length,
                },
            },
            &|| false,
        )?;
        let brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "weldment.mass: the modeler answered a weld bead with mass properties".into(),
                ))
            }
        };
        let body = crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let id = candidate.allocate_entity_id();
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id.0),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(body)),
            draw_order: 0,
        };
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "weldbead",
            transaction,
            &[],
            vec![(id, Some(entity.clone()))],
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "weldbead",
                vec![drawing_patch(id, None, Some(entity))],
            ),
        )?;
        session.weldment_welds.push(WeldmentWeld {
            entity: id,
            member_a: a.0.entity,
            member_b: b.0.entity,
            leg,
            length,
        });
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.weld_created".into(),
                message: format!(
                    "WELDBEAD: created a {leg} leg x {length} long fillet bead between members {}                      and {}; multi-pass beads, weld symbols, trimming and profile libraries are                      NOT IMPLEMENTED",
                    a.0.entity.0, b.0.entity.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `WELDPROFILE ADD|RENAME|DELETE`: the document's section catalog.
    pub(crate) fn weld_profile(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::WeldProfile(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "WELDPROFILE takes a catalog edit payload",
                ))
            }
        };
        let action = input.action.to_ascii_uppercase();
        let name = input.name.trim().to_string();
        match action.as_str() {
            "ADD" => {
                let kind = input.kind.to_ascii_uppercase();
                let profile = match kind.as_str() {
                    "RECT" => WeldProfile::rect(name.clone(), input.width, input.height),
                    "TUBE" => WeldProfile::tube(name.clone(), input.width, input.wall),
                    other => {
                        return Err(invalid(
                            "weldment.profile_kind",
                            format!("unknown section {other:?} (expected RECT or TUBE)"),
                        ))
                    }
                };
                profile.validate().map_err(CadError::Unsupported)?;
                if session.weld_profiles.iter().any(|entry| entry.name == name) {
                    return Err(invalid(
                        "weldment.profile_exists",
                        format!("profile {name:?} already exists"),
                    ));
                }
                if session.weld_profiles.len() >= 32 {
                    return Err(invalid(
                        "weldment.profile_cap",
                        "the catalog is limited to 32 profiles",
                    ));
                }
                session.weld_profiles.push(profile);
            }
            "RENAME" => {
                let new_name = input.rename_to.trim().to_string();
                let index = session
                    .weld_profiles
                    .iter()
                    .position(|entry| entry.name == name)
                    .ok_or_else(|| {
                        invalid(
                            "weldment.profile_missing",
                            format!("profile {name:?} is not in the catalog"),
                        )
                    })?;
                WeldProfile::rect(new_name.clone(), 10.0, 10.0)
                    .validate()
                    .map_err(CadError::Unsupported)?;
                if session
                    .weld_profiles
                    .iter()
                    .enumerate()
                    .any(|(other, entry)| other != index && entry.name == new_name)
                {
                    return Err(invalid(
                        "weldment.profile_exists",
                        format!("profile {new_name:?} already exists"),
                    ));
                }
                let old = session.weld_profiles[index].name.clone();
                session.weld_profiles[index].name = new_name.clone();
                for member in &mut session.weldment_members {
                    if member.profile.as_deref() == Some(old.as_str()) {
                        member.profile = Some(new_name.clone());
                    }
                }
            }
            "DELETE" => {
                if session
                    .weldment_members
                    .iter()
                    .any(|member| member.profile.as_deref() == Some(name.as_str()))
                {
                    return Err(invalid(
                        "weldment.profile_in_use",
                        format!("profile {name:?} is used by a structural member"),
                    ));
                }
                let before = session.weld_profiles.len();
                session.weld_profiles.retain(|profile| profile.name != name);
                if session.weld_profiles.len() == before {
                    return Err(invalid(
                        "weldment.profile_missing",
                        format!("profile {name:?} is not in the catalog"),
                    ));
                }
            }
            other => {
                return Err(invalid(
                    "weldment.profile_action",
                    format!("unknown WELDPROFILE action {other:?} (ADD, RENAME or DELETE)"),
                ))
            }
        }
        Ok(CommandOutcome::none())
    }
}

impl Application {
    /// `ENDTRIM <angle>`: cut the far end of selected square members at an angle.
    pub(crate) fn end_trim(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let angle = match &command.payload {
            CommandPayload::EndTrim(angle) => *angle,
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "ENDTRIM takes an angle in degrees",
                ))
            }
        };
        if !(angle.is_finite() && (1.0..=60.0).contains(&angle)) {
            return Err(invalid(
                "weldment.trim_angle",
                "the end-trim angle must be within 1..=60 degrees",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "weldment.selection",
                "ENDTRIM needs one or more selected structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut targets = Vec::with_capacity(refs.len());
        for reference in &refs {
            let member = session
                .weldment_members
                .iter()
                .find(|member| member.entity == reference.entity)
                .ok_or_else(|| {
                    invalid(
                        "weldment.member",
                        format!("entity {} is not a structural member", reference.entity.0),
                    )
                })?
                .clone();
            if member.profile.is_some() {
                return Err(CadError::Unsupported(
                    "weldment.trim_profile: profile (tube/rectangle) member end trimming is not modelled"
                        .into(),
                ));
            }
            if let Some(existing) = member.end_trim {
                return Err(invalid(
                    "weldment.trim_exists",
                    format!(
                        "member {} is already trimmed at {existing} degrees",
                        member.entity.0
                    ),
                ));
            }
            let line = drawing.entity(member.line).ok_or_else(|| {
                invalid(
                    "weldment.line_missing",
                    format!("member {} source line is gone", member.entity.0),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &line.geometry else {
                return Err(invalid(
                    "weldment.line_missing",
                    format!("member {} source line is not a LINE", member.entity.0),
                ));
            };
            targets.push((member, *start, *end));
        }
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document_id, session.generation);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut trimmed: Vec<(EntityId, f64)> = Vec::new();
        for (member, start, end) in targets {
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let dz = end.z - start.z;
            let distance = dx.hypot(dy).hypot(dz);
            if !(distance.is_finite() && distance > 1e-6) {
                return Err(invalid(
                    "weldment.axis",
                    format!("member {} source line is degenerate", member.entity.0),
                ));
            }
            let direction = Point3 {
                x: dx / distance,
                y: dy / distance,
                z: dz / distance,
            };
            let helper = if direction.z.abs() < 0.9 {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                }
            } else {
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                }
            };
            let cross = |a: &Point3, b: &Point3| Point3 {
                x: a.y * b.z - a.z * b.y,
                y: a.z * b.x - a.x * b.z,
                z: a.x * b.y - a.y * b.x,
            };
            let normalize = |v: Point3| {
                let length = v.x.hypot(v.y).hypot(v.z);
                Point3 {
                    x: v.x / length,
                    y: v.y / length,
                    z: v.z / length,
                }
            };
            let u = normalize(cross(&direction, &helper));
            let radians = angle.to_radians();
            let normal = normalize(Point3 {
                x: direction.x * radians.cos() - u.x * radians.sin(),
                y: direction.y * radians.cos() - u.y * radians.sin(),
                z: direction.z * radians.cos() - u.z * radians.sin(),
            });
            let e1 = normalize(cross(&normal, &u));
            let e2 = normalize(cross(&normal, &e1));
            let reach = (distance + member.size * 4.0 + 10.0) * 2.0;
            let center = Point3 {
                x: end.x,
                y: end.y,
                z: end.z,
            };
            let corners = [
                Point3 {
                    x: center.x + e1.x * reach + e2.x * reach,
                    y: center.y + e1.y * reach + e2.y * reach,
                    z: center.z + e1.z * reach + e2.z * reach,
                },
                Point3 {
                    x: center.x - e1.x * reach + e2.x * reach,
                    y: center.y - e1.y * reach + e2.y * reach,
                    z: center.z - e1.z * reach + e2.z * reach,
                },
                Point3 {
                    x: center.x - e1.x * reach - e2.x * reach,
                    y: center.y - e1.y * reach - e2.y * reach,
                    z: center.z - e1.z * reach - e2.z * reach,
                },
                Point3 {
                    x: center.x + e1.x * reach - e2.x * reach,
                    y: center.y + e1.y * reach - e2.y * reach,
                    z: center.z + e1.z * reach - e2.z * reach,
                },
            ];
            let mut curves = Vec::with_capacity(4);
            for index in 0..4 {
                curves.push(BrepCurve::Line {
                    start: corners[index],
                    end: corners[(index + 1) % 4],
                });
            }
            let cutter = extrude_member(modeler.as_ref(), &stamp, &curves, normal, reach)?;
            let existing = candidate.entity(member.entity).cloned().ok_or_else(|| {
                invalid(
                    "weldment.member",
                    format!("member body {} is gone", member.entity.0),
                )
            })?;
            let SemanticGeometry::Body3d(body) = &existing.geometry else {
                return Err(invalid(
                    "weldment.member",
                    format!("entity {} is not a body", member.entity.0),
                ));
            };
            let brep = subtract_member(
                modeler.as_ref(),
                &stamp,
                body.exact_brep().ok_or_else(|| {
                    invalid(
                        "weldment.trim_exact",
                        "the member has no exact B-rep to trim",
                    )
                })?,
                &cutter,
            )?;
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            let mut after = existing.clone();
            after.geometry = SemanticGeometry::Body3d(Box::new(body));
            patches.push(drawing_patch(
                member.entity,
                Some(existing),
                Some(after.clone()),
            ));
            let mut staged = candidate.begin_drawing_transaction("endtrim", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?;
            trimmed.push((member.entity, angle));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "endtrim", patches),
        )?;
        for (entity, angle) in &trimmed {
            if let Some(member) = session
                .weldment_members
                .iter_mut()
                .find(|member| member.entity == *entity)
            {
                member.end_trim = Some(*angle);
            }
        }
        Ok(CommandOutcome {
            objects: trimmed.iter().map(|(entity, _)| ObjectId(entity.0)).collect(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "weldment.trim_created".into(),
                message: format!(
                    "ENDTRIM: cut {} member end(s) at {angle} degrees; profile members, near ends,                      multiple trims and weld symbols are NOT IMPLEMENTED",
                    trimmed.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `WELDSYMBOL <kind> <length> <angle>`: typed symbol + paper annotation.
    pub(crate) fn weld_symbol(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (kind, length, angle) = match &command.payload {
            CommandPayload::WeldSymbol {
                kind,
                length,
                angle,
            } => (kind.to_ascii_uppercase(), *length, *angle),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "WELDSYMBOL takes a kind, length and angle payload",
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.len() != 1 {
            return Err(invalid(
                "weldment.symbol_selection",
                "WELDSYMBOL needs exactly one selected weld bead",
            ));
        }
        let member = refs[0].entity;
        if !session
            .weldment_welds
            .iter()
            .any(|weld| weld.entity == member)
        {
            return Err(invalid(
                "weldment.weld_member",
                format!("entity {} is not a weld bead", member.0),
            ));
        }
        let symbol = WeldSymbol {
            member,
            kind,
            length,
            angle,
        };
        symbol.validate().map_err(CadError::Unsupported)?;
        if session
            .weld_symbols
            .iter()
            .any(|symbol| symbol.member == member)
        {
            return Err(invalid(
                "weldment.symbol_exists",
                format!("weld {} already carries a symbol", member.0),
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout = drawing
            .layouts()
            .next()
            .ok_or_else(|| {
                invalid(
                    "drawing.sheet_missing",
                    "WELDSYMBOL needs at least one drawing sheet for its annotation",
                )
            })?
            .id;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let id = candidate.allocate_entity_id();
        let anchor = 170.0 - 8.0 * (session.weld_symbols.len().min(10) as f64);
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(layout),
            geometry: SemanticGeometry::Text {
                text: symbol.text(),
                position: Point3 {
                    x: 35.0,
                    y: anchor,
                    z: 0.0,
                },
                style: StyleId(0),
                height: 4.0,
                rotation: 0.0,
                font: None,
                h_align: cad_domain::TextAlignH::Left,
                v_align: cad_domain::TextAlignV::Bottom,
                wrap_width: None,
                width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
                line_spacing: cad_domain::TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: 900,
        };
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "weldsymbol",
            transaction,
            &[],
            vec![(id, Some(entity.clone()))],
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "weldsymbol",
                vec![drawing_patch(id, None, Some(entity))],
            ),
        )?;
        session.weld_symbols.push(symbol.clone());
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.symbol_created".into(),
                message: format!(
                    "WELDSYMBOL: attached a {} symbol to weld {} and printed \"{}\" on the sheet;                      leaders, arrow placement and symbol libraries are NOT IMPLEMENTED",
                    symbol.kind,
                    member.0,
                    symbol.text()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
