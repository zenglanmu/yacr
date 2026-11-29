#![allow(unused_imports, unused_macros)]
use super::*;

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
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// A square profile perpendicular to `direction`, centred at `start`.
pub(crate) fn section_profile(
    start: &Point3,
    direction: &Point3,
    width: f64,
    height: f64,
) -> Vec<BrepCurve> {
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
pub(crate) fn square_profile(x: f64, y: f64, z: f64, size: f64) -> Vec<BrepCurve> {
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
