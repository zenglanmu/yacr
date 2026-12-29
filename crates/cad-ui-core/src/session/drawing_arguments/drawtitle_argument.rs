#![allow(unused_imports, unused_macros)]
use super::*;
use crate::session::commands::split_quoted_tokens;

impl super::super::CadSession {
    pub(crate) fn drawtitle_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let trimmed = argument.trim_start();
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (field, value) = trimmed.split_at(end);
        if field.is_empty() {
            return self.refuse_argument(format!(
                "drawing.title_field: DRAWTITLE takes <title|sheet|scale> <text>; got {text}"
            ));
        }
        let value = value.trim();
        if value.len() > 256 {
            return self.refuse_argument(
                "drawing.title_too_long: title-block text is limited to 256 bytes".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "DRAWTITLE",
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(DrawingTitleInput {
                field: field.to_string(),
                value: value.to_string(),
            }),
        )
    }

    pub(crate) fn drawdim_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 4 {
            return self.refuse_argument(format!(
                "drawdim.invalid: DRAWDIM takes four paper coordinates <x1> <y1> <x2> <y2>; got {text}"
            ));
        }
        let mut values = [0.0f64; 4];
        for (index, part) in parts.iter().enumerate() {
            let Ok(value) = part.parse::<f64>() else {
                return self.refuse_argument(format!(
                    "drawdim.invalid: coordinate {:?} is not a number",
                    part
                ));
            };
            if !value.is_finite() {
                return self
                    .refuse_argument("drawdim.invalid: coordinates must be finite".to_string());
            }
            values[index] = value;
        }
        if values[0] == values[2] && values[1] == values[3] {
            return self
                .refuse_argument("drawdim.invalid: DRAWDIM needs two distinct points".to_string());
        }
        let points = vec![
            Point3 {
                x: values[0],
                y: values[1],
                z: 0.0,
            },
            Point3 {
                x: values[2],
                y: values[3],
                z: 0.0,
            },
        ];
        self.dispatch_typed_argument(
            "DRAWDIM",
            CommandId::DrawDim,
            CommandPayload::Points(points),
        )
    }
}
/// Parse the three `FEATUREEDIT` forms: the historical `<order> <distance>`
/// scalar, `<order> LOFT CLOSED|OPEN`, and `<order> SWEEP TWIST <deg> LAW
/// <0|1|2>`. Keywords are case-insensitive; the sweep twist obeys the shared
/// `SWEEP` range (`±SWEEP_TWIST_MAX_DEGREES`) and the law is the shared
/// `SWEEP` law number (`0` linear, `1` per segment, `2` eased).
fn parse_featureedit_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::FeatureEditInput, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() >= 2 && parts[1].eq_ignore_ascii_case("LOFT") {
        if parts.len() != 3 {
            return Err(format!(
                "feature.edit_invalid: FEATUREEDIT takes <order> LOFT CLOSED|OPEN; got {text}"
            ));
        }
        let order = parts[0].parse::<u32>().map_err(|_| {
            "feature.edit_invalid: the order must be an unsigned integer".to_string()
        })?;
        let closed = if parts[2].eq_ignore_ascii_case("CLOSED") {
            true
        } else if parts[2].eq_ignore_ascii_case("OPEN") {
            false
        } else {
            return Err(format!(
                "feature.edit_invalid: the loft mode must be CLOSED or OPEN; got {}",
                parts[2]
            ));
        };
        return Ok(cad_app::FeatureEditInput {
            order,
            value: 0.0,
            mode: Some(cad_app::FeatureEditMode::Loft { closed }),
        });
    }
    if parts.len() >= 2 && parts[1].eq_ignore_ascii_case("SWEEP") {
        if parts.len() != 6
            || !parts[2].eq_ignore_ascii_case("TWIST")
            || !parts[4].eq_ignore_ascii_case("LAW")
        {
            return Err(format!(
                "feature.edit_invalid: FEATUREEDIT takes <order> SWEEP TWIST <deg> LAW <0|1|2>; \
                 got {text}"
            ));
        }
        let order = parts[0].parse::<u32>().map_err(|_| {
            "feature.edit_invalid: the order must be an unsigned integer".to_string()
        })?;
        let twist = parts[3].parse::<f64>().map_err(|_| {
            format!(
                "feature.edit_invalid: the sweep twist must be a number; got {}",
                parts[3]
            )
        })?;
        if !twist.is_finite() || twist.abs() > cad_app::draw_tool::SWEEP_TWIST_MAX_DEGREES {
            return Err(format!(
                "feature.edit_invalid: the sweep twist must be finite and within ±{} degrees; \
                 got {}",
                cad_app::draw_tool::SWEEP_TWIST_MAX_DEGREES,
                parts[3]
            ));
        }
        let law = match parts[5].parse::<u8>() {
            Ok(law) if law <= 2 => law,
            _ => {
                return Err(format!(
                    "feature.edit_invalid: the sweep twist law must be 0 (linear), 1 (per \
                     segment) or 2 (eased); got {}",
                    parts[5]
                ))
            }
        };
        return Ok(cad_app::FeatureEditInput {
            order,
            value: 0.0,
            mode: Some(cad_app::FeatureEditMode::Sweep { twist, law }),
        });
    }
    if parts.len() != 2 {
        return Err(format!(
            "feature.edit_invalid: FEATUREEDIT takes <order> <distance>; got {text}"
        ));
    }
    let order = parts[0]
        .parse::<u32>()
        .map_err(|_| "feature.edit_invalid: the order must be an unsigned integer".to_string());
    let value = parts[1]
        .parse::<f64>()
        .map_err(|_| "feature.edit_invalid: the distance must be a number".to_string());
    let (Ok(order), Ok(value)) = (order, value) else {
        return Err(format!(
            "feature.edit_invalid: FEATUREEDIT takes <order> <distance>; got {text}"
        ));
    };
    if !(value.is_finite() && value != 0.0) {
        return Err("feature.edit_invalid: the distance must be finite and non-zero".to_string());
    }
    Ok(cad_app::FeatureEditInput {
        order,
        value,
        mode: None,
    })
}
impl super::super::CadSession {
    /// `FEATUREEDIT <order> <distance>` / `FEATUREEDIT <order> LOFT CLOSED|OPEN`
    /// / `FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>`: rebuild one
    /// applied chain row.
    pub(crate) fn featureedit_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_featureedit_argument(argument, text) {
            Ok(input) => self.dispatch_typed_argument(
                "FEATUREEDIT",
                cad_app::CommandId::FeatureEdit,
                cad_app::CommandPayload::FeatureEdit(input),
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
impl super::super::CadSession {
    /// `FEATURESUPPRESS <order>` / `FEATUREUNSUPPRESS <order>`.
    pub(crate) fn feature_suppress_argument(
        &self,
        argument: &str,
        text: &str,
        suppress: bool,
    ) -> Result<(), String> {
        let token = argument.trim();
        let Some(order) = token.parse::<u32>().ok() else {
            return self.refuse_argument(format!(
                "feature.suppress_invalid: FEATURESUPPRESS/FEATUREUNSUPPRESS take one unsigned \
                 order; got {text}"
            ));
        };
        self.dispatch_typed_argument(
            if suppress {
                "FEATURESUPPRESS"
            } else {
                "FEATUREUNSUPPRESS"
            },
            if suppress {
                cad_app::CommandId::FeatureSuppress
            } else {
                cad_app::CommandId::FeatureUnsuppress
            },
            cad_app::CommandPayload::FeatureToggle {
                order,
                suppressed: suppress,
            },
        )
    }
}
impl super::super::CadSession {
    /// `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD
    /// [SCALE <factor>] [ROTATE <deg>] [HIDDEN]`: one projected orthographic
    /// or axonometric view on the sheet. `SCALE` and `ROTATE` (case-insensitive,
    /// either order, each at most once) are optional; an omitted scale is
    /// `1.0`, the accepted scale range is `(0, 1000]`, and `ROTATE` takes any
    /// finite number of degrees. `HIDDEN` is a standalone case-insensitive
    /// token accepted at most once in any position; the host accepts it for
    /// `FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM` and `ISO`/`DIMETRIC`/`TRIMETRIC`
    /// (with optional `ROTATE`) and refuses `STANDARD + HIDDEN` by
    /// `drawing.view_hidden`. `STANDARD` with `ROTATE` is syntactically
    /// accepted here and refused by the host's `drawing.view_rotate` check.
    pub(crate) fn drawview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let direction = parts
            .first()
            .map(|word| word.to_ascii_uppercase())
            .unwrap_or_default();
        if !matches!(
            direction.as_str(),
            "FRONT"
                | "RIGHT"
                | "LEFT"
                | "BACK"
                | "BOTTOM"
                | "ISO"
                | "DIMETRIC"
                | "TRIMETRIC"
                | "STANDARD"
        ) {
            return self.refuse_argument(format!(
                "drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, \
                 ISO, DIMETRIC, TRIMETRIC and STANDARD; got {text}"
            ));
        }
        let mut scale = 1.0;
        let mut rotate: Option<f64> = None;
        let mut seen_scale = false;
        let mut hidden = false;
        let mut index = 1;
        while index < parts.len() {
            let keyword = parts[index];
            if keyword.eq_ignore_ascii_case("HIDDEN") {
                if hidden {
                    return self.refuse_argument(format!(
                        "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                         [ROTATE <deg>] [HIDDEN] at most once each; got {text}"
                    ));
                }
                hidden = true;
                index += 1;
                continue;
            }
            let Some(value) = parts.get(index + 1).copied() else {
                return self.refuse_argument(format!(
                    "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                     [ROTATE <deg>]; got {text}"
                ));
            };
            if keyword.eq_ignore_ascii_case("SCALE") {
                if seen_scale {
                    return self.refuse_argument(format!(
                        "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                         [ROTATE <deg>]; got {text}"
                    ));
                }
                seen_scale = true;
                let Ok(factor) = value.parse::<f64>() else {
                    return self.refuse_argument(format!(
                        "drawing.view_scale: the view scale must be a number; got {value:?}"
                    ));
                };
                if !(factor.is_finite() && factor > 0.0 && factor <= 1000.0) {
                    return self.refuse_argument(format!(
                        "drawing.view_scale: the view scale must be finite, greater than 0 and \
                         at most 1000; got {factor}"
                    ));
                }
                scale = factor;
            } else if keyword.eq_ignore_ascii_case("ROTATE") {
                if rotate.is_some() {
                    return self.refuse_argument(format!(
                        "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                         [ROTATE <deg>]; got {text}"
                    ));
                }
                let Ok(angle) = value.parse::<f64>() else {
                    return self.refuse_argument(format!(
                        "drawing.view_rotate: the view rotation must be a finite number of \
                         degrees; got {value:?}"
                    ));
                };
                if !angle.is_finite() {
                    return self.refuse_argument(format!(
                        "drawing.view_rotate: the view rotation must be a finite number of \
                         degrees; got {value:?}"
                    ));
                }
                rotate = Some(angle);
            } else {
                return self.refuse_argument(format!(
                    "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                     [ROTATE <deg>]; got {text}"
                ));
            }
            index += 2;
        }
        self.dispatch_typed_argument(
            "DRAWVIEW",
            cad_app::CommandId::DrawView,
            cad_app::CommandPayload::DrawingView(cad_app::DrawingViewInput {
                direction,
                scale,
                rotate,
                hidden,
            }),
        )
    }
}
/// Parse `BOMSET <item> <field> <value>`: the field is `QTY`, `PART` or a
/// document-defined extra column key (same shape `BomColumn::validate`
/// accepts: 1..=16 uppercase letters/digits/underscores). The field is
/// uppercased and the value trimmed; the remainder keeps interior spaces, so
/// an empty tail clears an extra-column override. A two-token
/// `BOMSET <item> <KEY>` is the same clear with the value omitted (the command
/// pipeline trims the trailing blank); `QTY` and `PART` still require a value.
/// Whether an extra column is defined (or derived) is the host's decision.
pub(crate) fn parse_bomset_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::BomSetInput, String> {
    let parts: Vec<&str> = argument.splitn(3, char::is_whitespace).collect();
    if parts.len() < 2 {
        return Err(format!(
            "drawing.bom_argument: BOMSET takes <item> QTY <n>, <item> PART <name> or \
             <item> <KEY> [<value>]; got {text}"
        ));
    }
    let item = parts[0].parse::<u32>().ok().filter(|item| *item > 0);
    let Some(item) = item else {
        return Err("drawing.bom_argument: the item must be a positive integer".to_string());
    };
    let field = parts[1].to_ascii_uppercase();
    let value = match parts.get(2) {
        Some(raw) => raw.trim().to_string(),
        // A two-token line is the extra-column clear form; QTY/PART still need
        // their operand and a blank field cannot be a column key.
        None if field == "QTY" || field == "PART" || field.is_empty() => {
            return Err(format!(
                "drawing.bom_argument: BOMSET takes <item> QTY <n>, <item> PART <name> or \
                 <item> <KEY> [<value>]; got {text}"
            ))
        }
        None => String::new(),
    };
    if field == "QTY" && value.parse::<u64>().is_err() {
        return Err("drawing.bom_quantity: QTY needs an unsigned integer".to_string());
    }
    let extra_key = !field.is_empty()
        && field.len() <= 16
        && field
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if field != "QTY" && field != "PART" && !extra_key {
        return Err(format!(
            "drawing.bom_field: expected QTY, PART or an extra column key, got {field}"
        ));
    }
    Ok(cad_app::BomSetInput { item, field, value })
}
impl super::super::CadSession {
    /// `BOMSET <item> QTY <n>` / `BOMSET <item> PART <name>` /
    /// `BOMSET <item> <KEY> [<value>]` for a document-defined extra column;
    /// omitting `<value>` (or an empty value) clears that column's override.
    pub(crate) fn bomset_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_bomset_argument(argument, text) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "BOMSET",
            cad_app::CommandId::BomSet,
            cad_app::CommandPayload::BomSet(input),
        )
    }

    /// `BOMDELETE <item>`.
    pub(crate) fn bomdelete_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let item = argument.trim().parse::<u32>().ok().filter(|item| *item > 0);
        let Some(item) = item else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMDELETE takes one positive item; got {text}"
            ));
        };
        self.dispatch_typed_argument(
            "BOMDELETE",
            cad_app::CommandId::BomDelete,
            cad_app::CommandPayload::BomDelete(item),
        )
    }

    /// `BOMINSERT <part> [<qty>]`: one quoted or bare part token plus an
    /// optional unsigned quantity (default 1).
    pub(crate) fn bominsert_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(tokens) = split_quoted_tokens(argument.trim()) else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMINSERT takes a quoted <part> and an optional <qty>; got {text}"
            ));
        };
        if tokens.is_empty() || tokens.len() > 2 {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMINSERT takes <part> [<qty>]; got {text}"
            ));
        }
        let part = tokens[0].clone();
        if part.trim().is_empty() || part.len() > 128 || part.chars().any(char::is_control) {
            return self.refuse_argument(
                "drawing.bom_part: the part name must be non-empty, at most 128 bytes and printable"
                    .to_string(),
            );
        }
        let quantity = match tokens.get(1) {
            Some(token) => match token.parse::<u64>() {
                Ok(quantity) => quantity,
                Err(_) => {
                    return self.refuse_argument(
                        "drawing.bom_quantity: QTY needs an unsigned integer".to_string(),
                    )
                }
            },
            None => 1,
        };
        self.dispatch_typed_argument(
            "BOMINSERT",
            cad_app::CommandId::BomInsert,
            cad_app::CommandPayload::BomInsert(cad_app::BomInsertInput { part, quantity }),
        )
    }

    /// `BOMCOPY <item> [<qty>]`: one positive item and an optional quantity
    /// override.
    pub(crate) fn bomcopy_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(tokens) = split_quoted_tokens(argument.trim()) else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMCOPY takes <item> [<qty>]; got {text}"
            ));
        };
        if tokens.is_empty() || tokens.len() > 2 {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMCOPY takes <item> [<qty>]; got {text}"
            ));
        }
        let Some(item) = tokens[0].parse::<u32>().ok().filter(|item| *item > 0) else {
            return self.refuse_argument(
                "drawing.bom_argument: the item must be a positive integer".to_string(),
            );
        };
        let quantity = match tokens.get(1) {
            Some(token) => match token.parse::<u64>() {
                Ok(quantity) => Some(quantity),
                Err(_) => {
                    return self.refuse_argument(
                        "drawing.bom_quantity: QTY needs an unsigned integer".to_string(),
                    )
                }
            },
            None => None,
        };
        self.dispatch_typed_argument(
            "BOMCOPY",
            cad_app::CommandId::BomCopy,
            cad_app::CommandPayload::BomCopy(cad_app::BomCopyInput { item, quantity }),
        )
    }

    /// `BOMMOVEUP <item>` / `BOMMOVEDOWN <item>`: one positive item.
    pub(crate) fn bommove_argument(
        &self,
        argument: &str,
        text: &str,
        up: bool,
    ) -> Result<(), String> {
        let selector = if up { "BOMMOVEUP" } else { "BOMMOVEDOWN" };
        let Some(tokens) = split_quoted_tokens(argument.trim()) else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: {selector} takes one positive item; got {text}"
            ));
        };
        if tokens.len() != 1 {
            return self.refuse_argument(format!(
                "drawing.bom_argument: {selector} takes one positive item; got {text}"
            ));
        }
        let Some(item) = tokens[0].parse::<u32>().ok().filter(|item| *item > 0) else {
            return self.refuse_argument(
                "drawing.bom_argument: the item must be a positive integer".to_string(),
            );
        };
        self.dispatch_typed_argument(
            selector,
            if up {
                cad_app::CommandId::BomMoveUp
            } else {
                cad_app::CommandId::BomMoveDown
            },
            cad_app::CommandPayload::BomMove(cad_app::BomMoveInput { item }),
        )
    }

    /// `BOMSORT PART|QTY`: the two order keys, parsed case-insensitively.
    pub(crate) fn bomsort_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(tokens) = split_quoted_tokens(argument.trim()) else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMSORT takes PART or QTY; got {text}"
            ));
        };
        if tokens.len() != 1 {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMSORT takes PART or QTY; got {text}"
            ));
        }
        let field = match tokens[0].to_ascii_uppercase().as_str() {
            "PART" => cad_app::BomSortField::Part,
            "QTY" => cad_app::BomSortField::Quantity,
            other => {
                return self.refuse_argument(format!(
                    "drawing.bom_sort: expected PART or QTY; got {other}"
                ))
            }
        };
        self.dispatch_typed_argument(
            "BOMSORT",
            cad_app::CommandId::BomSort,
            cad_app::CommandPayload::BomSort(cad_app::BomSortInput { field }),
        )
    }
}
impl super::super::CadSession {
    /// `BOMTEMPLATE HEADER <slot> <text>` / `WIDTH <slot> <mm>` / `HEIGHT <mm>` /
    /// `RESET`.
    pub(crate) fn bomtemplate_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let Some(field) = parts.first() else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMTEMPLATE takes HEADER/WIDTH/HEIGHT/RESET; got {text}"
            ));
        };
        let field = field.to_ascii_uppercase();
        let (slot, value) = match field.as_str() {
            "RESET" => {
                if parts.len() != 1 {
                    return self.refuse_argument(
                        "drawing.bom_argument: RESET takes no further words".to_string(),
                    );
                }
                (None, String::new())
            }
            "HEADER" | "WIDTH" => {
                if parts.len() < 3 {
                    return self.refuse_argument(format!(
                        "drawing.bom_argument: {field} takes <ITEM|PART|QTY> <value>; got {text}"
                    ));
                }
                let slot = parts[1].to_ascii_uppercase();
                if !matches!(slot.as_str(), "ITEM" | "PART" | "QTY") {
                    return self.refuse_argument(format!(
                        "drawing.bom_slot: expected ITEM, PART or QTY; got {slot}"
                    ));
                }
                let value = parts[2..].join(" ");
                (Some(slot), value)
            }
            "HEIGHT" => {
                if parts.len() < 2 {
                    return self
                        .refuse_argument("drawing.bom_argument: HEIGHT takes <mm>".to_string());
                }
                (None, parts[1].to_string())
            }
            other => {
                return self.refuse_argument(format!(
                "drawing.bom_template_field: expected HEADER, WIDTH, HEIGHT or RESET; got {other}"
            ))
            }
        };
        self.dispatch_typed_argument(
            "BOMTEMPLATE",
            cad_app::CommandId::BomTemplate,
            cad_app::CommandPayload::BomTemplate(cad_app::BomTemplateInput { field, slot, value }),
        )
    }
}
/// Parse the typed `SECTIONVIEW` argument: `x1 y1 x2 y2`, optionally followed
/// by `ANGLE <degrees>`, `SCALE <factor>`, `VIEWSCALE <factor>` and/or
/// `PATTERN ANSI31|ANSI32|ANSI37` in any order, each keyword at most once
/// (case-insensitive). The four coordinates and the angle must be finite.
/// Omitted angle = `None`, which the host renders as the historical 45° hatch;
/// any finite angle is accepted here and normalized modulo 180 by the host.
/// Omitted `SCALE` = `None` (1.0) and an omitted `VIEWSCALE` = `None` (the
/// automatic fit); each factor must be finite, greater than 0 and at most
/// `SECTION_HATCH_SCALE_MAX` (1000). The pattern keyword/value is
/// case-insensitive; omitted = `None` (the historical ANSI31 single family),
/// an unknown pattern value is refused with `drawing.section_pattern`, while
/// a missing or repeated PATTERN reuses the `drawing.section_argument`
/// refusal.
pub(crate) fn parse_sectionview_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::SectionViewInput, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let refused = || {
        format!(
            "drawing.section_argument: SECTIONVIEW takes four finite model coordinates \
             (x1 y1 x2 y2), optionally followed by ANGLE <degrees>, SCALE <factor> \
             and/or VIEWSCALE <factor>; got {text}"
        )
    };
    let coordinates = |words: &[&str]| -> Option<[f64; 4]> {
        if words.len() != 4 {
            return None;
        }
        let mut values = [0.0; 4];
        for (slot, word) in values.iter_mut().zip(words) {
            let value = word.parse::<f64>().ok()?;
            if !value.is_finite() {
                return None;
            }
            *slot = value;
        }
        Some(values)
    };
    if tokens.len() < 4 || !tokens.len().is_multiple_of(2) {
        return Err(refused());
    }
    let Some(values) = coordinates(&tokens[..4]) else {
        return Err(refused());
    };
    let mut hatch_angle_deg = None;
    let mut hatch_scale = None;
    let mut view_scale = None;
    let mut pattern = None;
    let mut index = 4;
    while index < tokens.len() {
        let keyword = tokens[index];
        let word = tokens[index + 1];
        if keyword.eq_ignore_ascii_case("ANGLE") {
            if hatch_angle_deg.is_some() {
                return Err(refused());
            }
            let Ok(angle) = word.parse::<f64>() else {
                return Err(refused());
            };
            if !angle.is_finite() {
                return Err(refused());
            }
            hatch_angle_deg = Some(angle);
        } else if keyword.eq_ignore_ascii_case("SCALE") {
            if hatch_scale.is_some() {
                return Err(refused());
            }
            let Ok(scale) = word.parse::<f64>() else {
                return Err(refused());
            };
            if !(scale.is_finite() && scale > 0.0 && scale <= cad_app::SECTION_HATCH_SCALE_MAX) {
                return Err(refused());
            }
            hatch_scale = Some(scale);
        } else if keyword.eq_ignore_ascii_case("VIEWSCALE") {
            if view_scale.is_some() {
                return Err(refused());
            }
            let Ok(scale) = word.parse::<f64>() else {
                return Err(refused());
            };
            if !(scale.is_finite() && scale > 0.0 && scale <= cad_app::SECTION_HATCH_SCALE_MAX) {
                return Err(refused());
            }
            view_scale = Some(scale);
        } else if keyword.eq_ignore_ascii_case("PATTERN") {
            if pattern.is_some() {
                return Err(refused());
            }
            pattern = Some(match word.to_ascii_uppercase().as_str() {
                "ANSI31" => cad_app::SectionPattern::Ansi31,
                "ANSI32" => cad_app::SectionPattern::Ansi32,
                "ANSI37" => cad_app::SectionPattern::Ansi37,
                _ => {
                    return Err(format!(
                        "drawing.section_pattern: SECTIONVIEW PATTERN must be ANSI31, ANSI32 \
                         or ANSI37; got {word}"
                    ))
                }
            });
        } else {
            return Err(refused());
        }
        index += 2;
    }
    Ok(cad_app::SectionViewInput {
        start: [values[0], values[1]],
        end: [values[2], values[3]],
        hatch_angle_deg,
        hatch_scale,
        view_scale,
        pattern,
    })
}
impl super::super::CadSession {
    /// `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`
    /// `[PATTERN ANSI31|ANSI32|ANSI37]`: a straight model-space cut line with
    /// an optional hatch angle, hatch spacing scale factor, section view scale
    /// factor and hatch pattern.
    pub(crate) fn sectionview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_sectionview_argument(argument, text) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "SECTIONVIEW",
            cad_app::CommandId::SectionView,
            cad_app::CommandPayload::SectionView(input),
        )
    }
}
impl super::super::CadSession {
    /// `DETAILVIEW cx cy r`: a circular detail boundary in model coordinates.
    /// `DETAILVIEW RECT x1 y1 x2 y2`: an axis-aligned rectangular boundary
    /// (the `RECT` keyword is case-insensitive).
    pub(crate) fn detailview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_detailview_argument(argument, text) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "DETAILVIEW",
            cad_app::CommandId::DetailView,
            cad_app::CommandPayload::DetailView(input),
        )
    }
}

/// The largest accepted `DETAILVIEW ... SCALE <factor>`.
const DETAIL_SCALE_MAX: f64 = cad_app::DetailViewInput::SCALE_MAX;

/// Split the optional trailing `SCALE <factor>` from the detail boundary words.
/// The keyword is case-insensitive and may appear only once, followed by one
/// finite factor in `(0, DETAIL_SCALE_MAX]`. An unknown trailing keyword is
/// left in the boundary words for the boundary parser to refuse.
fn split_detail_scale<'a>(
    words: &'a [&'a str],
    text: &str,
) -> Result<(&'a [&'a str], Option<f64>), String> {
    let Some(position) = words
        .iter()
        .position(|word| word.eq_ignore_ascii_case("SCALE"))
    else {
        return Ok((words, None));
    };
    let refused = || {
        format!(
            "drawing.detail_argument: DETAILVIEW takes an optional SCALE <factor> with one \
             finite factor greater than 0 and at most {DETAIL_SCALE_MAX}; got {text}"
        )
    };
    let tail = &words[position + 1..];
    if tail.len() != 1 {
        return Err(refused());
    }
    let Ok(scale) = tail[0].parse::<f64>() else {
        return Err(refused());
    };
    if !(scale.is_finite() && scale > 0.0 && scale <= DETAIL_SCALE_MAX) {
        return Err(refused());
    }
    Ok((&words[..position], Some(scale)))
}

/// Parse the typed `DETAILVIEW` argument: `cx cy r` for a circle,
/// `RECT x1 y1 x2 y2` for an axis-aligned rectangle, `POLY x1 y1 x2 y2 ...`
/// for a simple polygon (an even list of at least six finite values), or
/// `ELLIPSE cx cy rx ry [angle-deg]` for an ellipse (four finite values with
/// positive semi-axes and an optional finite rotation angle in degrees;
/// omitted = 0, axis-aligned). Any boundary form may be followed by
/// `SCALE <factor>` (case-insensitive keyword, one finite factor in
/// `(0, 1000]`; omitted = `None`, the automatic fit). Keywords are
/// case-insensitive; the rectangle form takes exactly four finite numbers, the
/// ellipse form four or five, and the circle form keeps its historical
/// three-number grammar.
pub(crate) fn parse_detailview_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::DetailViewInput, String> {
    let words: Vec<&str> = argument.split_whitespace().collect();
    if words
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("POLY"))
    {
        let (boundary, scale) = split_detail_scale(&words, text)?;
        return super::detail_poly_argument::parse_detail_poly_argument(boundary, text, scale);
    }
    if words
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("ELLIPSE"))
    {
        let (boundary, scale) = split_detail_scale(&words, text)?;
        return super::detail_ellipse_argument::parse_detail_ellipse_argument(
            boundary, text, scale,
        );
    }
    if words
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("RECT"))
    {
        let (boundary, scale) = split_detail_scale(&words, text)?;
        let numbers: Vec<f64> = boundary[1..]
            .iter()
            .filter_map(|word| word.parse::<f64>().ok())
            .collect();
        if boundary.len() != 5
            || numbers.len() != 4
            || !numbers.iter().all(|value| value.is_finite())
        {
            return Err(format!(
                "drawing.detail_argument: DETAILVIEW RECT takes four finite model values \
                 (x1 y1 x2 y2), optionally followed by SCALE <factor>; got {text}"
            ));
        }
        return Ok(cad_app::DetailViewInput::Rect {
            min: [numbers[0], numbers[1]],
            max: [numbers[2], numbers[3]],
            scale,
        });
    }
    let (boundary, scale) = split_detail_scale(&words, text)?;
    let numbers: Vec<f64> = boundary
        .iter()
        .filter_map(|word| word.parse::<f64>().ok())
        .collect();
    if boundary.len() != 3 || numbers.len() != 3 || !numbers.iter().all(|value| value.is_finite()) {
        return Err(format!(
            "drawing.detail_argument: DETAILVIEW takes three finite model values \
             (cx cy r), optionally followed by SCALE <factor>; got {text}"
        ));
    }
    Ok(cad_app::DetailViewInput::Circle {
        center: [numbers[0], numbers[1]],
        radius: numbers[2],
        scale,
    })
}
impl super::super::CadSession {
    /// `BOMCOLUMN ADD <KEY> [HEADER]` / `BOMCOLUMN DELETE <KEY>`.
    pub(crate) fn bomcolumn_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let Some(action) = parts.first() else {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMCOLUMN takes ADD/DELETE; got {text}"
            ));
        };
        let action = action.to_ascii_uppercase();
        match action.as_str() {
            "ADD" => {
                if parts.len() < 2 {
                    return self.refuse_argument(format!(
                        "drawing.bom_argument: BOMCOLUMN ADD needs <KEY> [HEADER]; got {text}"
                    ));
                }
                let key = parts[1].to_ascii_uppercase();
                let header = parts[2..].join(" ");
                self.dispatch_typed_argument(
                    "BOMCOLUMN",
                    cad_app::CommandId::BomColumn,
                    cad_app::CommandPayload::BomColumn(cad_app::BomColumnInput {
                        action,
                        key,
                        header,
                    }),
                )
            }
            "DELETE" => {
                if parts.len() != 2 {
                    return self.refuse_argument(format!(
                        "drawing.bom_argument: BOMCOLUMN DELETE needs exactly <KEY>; got {text}"
                    ));
                }
                self.dispatch_typed_argument(
                    "BOMCOLUMN",
                    cad_app::CommandId::BomColumn,
                    cad_app::CommandPayload::BomColumn(cad_app::BomColumnInput {
                        action,
                        key: parts[1].to_ascii_uppercase(),
                        header: String::new(),
                    }),
                )
            }
            other => self.refuse_argument(format!(
                "drawing.bom_column_action: expected ADD or DELETE; got {other}"
            )),
        }
    }
}
