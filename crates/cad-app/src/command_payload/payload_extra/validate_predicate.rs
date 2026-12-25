#![allow(unused_imports, unused_macros)]
use super::*;

pub fn validate_predicate(prefix: &str, predicate: &SelectionPredicate) -> CadResult<()> {
    if predicate.operator == SelectionOperator::SelectAll {
        return Ok(());
    }
    if predicate.value.trim().is_empty() {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.empty_value: the filter value must not be empty"
        )));
    }
    if matches!(
        predicate.operator,
        SelectionOperator::GreaterThan
            | SelectionOperator::LessThan
            | SelectionOperator::GreaterThanOrEqual
            | SelectionOperator::LessThanOrEqual
    ) {
        if predicate.property == SelectionProperty::Type {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.relative_non_numeric: the object-type property cannot be compared \
                 with a relative operator"
            )));
        }
        if !predicate.property.is_numeric() {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.relative_non_numeric: {:?} is not a numeric property",
                predicate.property
            )));
        }
        if predicate.value.trim().parse::<f64>().is_err() {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.relative_non_numeric: '{}' is not a number",
                predicate.value
            )));
        }
    }
    Ok(())
}
pub fn validate_expression(prefix: &str, expression: &FilterExpression) -> CadResult<()> {
    match expression {
        FilterExpression::Predicate(predicate) => validate_predicate(prefix, predicate),
        FilterExpression::Group { logic, members } => {
            match logic {
                FilterLogic::And | FilterLogic::Or => {
                    if members.is_empty() {
                        return Err(CadError::InvalidInput(format!(
                            "{prefix}.group_arity: AND/OR needs at least one member"
                        )));
                    }
                }
                FilterLogic::Xor => {
                    if members.len() != 2 {
                        return Err(CadError::InvalidInput(format!(
                            "{prefix}.xor_arity: XOR needs exactly two members, got {}",
                            members.len()
                        )));
                    }
                }
                FilterLogic::Not => {
                    if members.len() != 1 {
                        return Err(CadError::InvalidInput(format!(
                            "{prefix}.not_arity: NOT needs exactly one member, got {}",
                            members.len()
                        )));
                    }
                }
            }
            for member in members {
                validate_expression(prefix, member)?;
            }
            Ok(())
        }
    }
}
/// The input of a STRETCH inside a **crossing polygon** (or a crossing lasso).
///
/// `polygon_logical` is the free-form boundary in **canvas logical pixels**, the
/// same convention as `CommandPayload::Stretch`'s `rect_logical`; a lasso is the
/// same polygon (the capture records its free-form path as this vertex list), so
/// there is exactly one containment rule. The command maps every vertex through
/// the active viewport's orthographic plan view and tests containment with an
/// even-odd **point-in-polygon** predicate on the XY plane (winding-independent).
/// `base`/`delta` are world points; the effective translation is `delta − base`.
///
/// Capture wiring: the `draw_tool` STRETCH capture emits this payload in its polygon
/// (successive `CONFIRM`-closed clicks) and lasso (one freehand drag) modes.
#[derive(Debug, Clone, PartialEq)]
pub struct StretchPolygonCommand {
    pub polygon_logical: Vec<[f64; 2]>,
    pub base: Point3,
    pub delta: Point3,
}
/// `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`:
/// one assembly component insertion on the block-reference path.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyInsertComponent {
    /// Block name; `None` selects the first component block.
    pub name: Option<String>,
    pub insertion: Point3,
    /// In-plane rotation about world +Z, in degrees; finite, default `0`.
    pub rotation_deg: f64,
    /// Uniform scale about the insertion point; finite and positive, default `1`.
    pub scale: f64,
}
/// `REPLACECOMPONENT <name>`: retarget the selected components to one block.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceComponentInput {
    /// The block definition to switch every selected component onto.
    pub name: String,
}
