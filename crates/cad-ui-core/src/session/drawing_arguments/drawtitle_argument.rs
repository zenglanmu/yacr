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
impl super::super::CadSession {
    /// `FEATUREEDIT <order> <distance>`: rebuild one applied EXTRUDE.
    pub(crate) fn featureedit_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 2 {
            return self.refuse_argument(format!(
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
            return self.refuse_argument(format!(
                "feature.edit_invalid: FEATUREEDIT takes <order> <distance>; got {text}"
            ));
        };
        if !(value.is_finite() && value != 0.0) {
            return self.refuse_argument(
                "feature.edit_invalid: the distance must be finite and non-zero".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "FEATUREEDIT",
            cad_app::CommandId::FeatureEdit,
            cad_app::CommandPayload::FeatureEdit(cad_app::FeatureEditInput { order, value }),
        )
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
    /// [SCALE <factor>] [ROTATE <deg>]`: one projected orthographic or
    /// axonometric view on the sheet. `SCALE` and `ROTATE` (case-insensitive,
    /// either order, each at most once) are optional; an omitted scale is
    /// `1.0`, the accepted scale range is `(0, 1000]`, and `ROTATE` takes any
    /// finite number of degrees. `STANDARD` with `ROTATE` is syntactically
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
        let mut index = 1;
        while index < parts.len() {
            let keyword = parts[index];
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
/// by `ANGLE <degrees>`, `SCALE <factor>` and/or `VIEWSCALE <factor>` in any
/// order, each keyword at most once (case-insensitive). The four coordinates
/// and the angle must be finite. Omitted angle = `None`, which the host renders
/// as the historical 45° hatch; any finite angle is accepted here and
/// normalized modulo 180 by the host. Omitted `SCALE` = `None` (1.0) and an
/// omitted `VIEWSCALE` = `None` (the automatic fit); each factor must be
/// finite, greater than 0 and at most `SECTION_HATCH_SCALE_MAX` (1000).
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
    })
}
impl super::super::CadSession {
    /// `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`:
    /// a straight model-space cut line with an optional hatch angle, hatch
    /// spacing scale factor and section view scale factor.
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
    /// `DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] [TEXT] <text>`:
    /// paper coordinates plus the free-text remainder, an optional rectangular
    /// border, an optional leader target, an optional text height and an
    /// optional text rotation in degrees, plus an optional literal `TEXT`
    /// marker. `HEIGHT` and `ANGLE` may appear in either order, each at most
    /// once.
    ///
    /// The grammar lives in [`parse_drawnote_argument`].
    pub(crate) fn drawnote_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_drawnote_argument(argument, text) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "DRAWNOTE",
            cad_app::CommandId::DrawNote,
            cad_app::CommandPayload::DrawNote(input),
        )
    }
}

/// Parse the typed `DRAWNOTE` argument.
///
/// A leading `BORDER` token (any case) requests the rectangular border around
/// the annotation text; the remaining tokens are read exactly like the plain
/// form. A `BORDER` anywhere else stays part of the text.
///
/// The token `LEADER` (any case) after the two note coordinates starts the
/// leader form and must be followed by two finite paper target numbers. A note
/// whose text begins with that keyword therefore enters the leader form: with
/// two numbers it becomes a leader note, and without them the line is refused
/// rather than written as plain text.
///
/// After the coordinates and optional leader, `HEIGHT` and `ANGLE` (any case)
/// may appear in either order, each at most once; the first word that is
/// neither keyword starts the free text. A repeated keyword is refused with
/// `drawing.note_argument` (a missing or invalid value is reported first when
/// the keyword has not been seen yet). `HEIGHT` must be followed by one finite
/// paper height in millimetres, greater than 0 and at most 1000
/// (`drawing.note_height`); `ANGLE` must be followed by one finite number of
/// degrees, any finite value, where `0` matches the default
/// (`drawing.note_angle`). A note whose text begins with either keyword
/// therefore enters that keyword form and is refused unless the next token is
/// valid; a keyword anywhere else, including after the text has started, stays
/// part of the text.
///
/// After the keyword loop, a `TEXT` token (any case) is an optional literal
/// marker: it is consumed and every remaining token is the note text exactly as
/// written, so the text may safely start with `HEIGHT`, `ANGLE` or `TEXT`
/// (`TEXT TEXT foo` is the text `TEXT foo`). `TEXT` after the marker and
/// `HEIGHT`/`ANGLE` inside the text are not special. `TEXT` without any text
/// after it is refused with `drawing.note_empty`; without the marker the old
/// parsing, ambiguities and error strings are unchanged.
pub(crate) fn parse_drawnote_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::DrawNoteInput, String> {
    let mut words = argument.split_whitespace().peekable();
    let border = words
        .peek()
        .is_some_and(|word| word.eq_ignore_ascii_case("BORDER"));
    if border {
        words.next();
    }
    let (Some(x), Some(y)) = (words.next(), words.next()) else {
        return Err(format!(
            "drawing.note_argument: DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] \
             [HEIGHT <mm>] [ANGLE <deg>] <text>; got {text}"
        ));
    };
    let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) else {
        return Err("drawing.note_position: x and y must be finite paper coordinates".to_string());
    };
    if !(x.is_finite() && y.is_finite()) {
        return Err("drawing.note_position: x and y must be finite paper coordinates".to_string());
    }
    let rest = words.collect::<Vec<_>>();
    let mut leader = None;
    let tail = if rest
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("LEADER"))
    {
        let (Some(tx), Some(ty)) = (rest.get(1).copied(), rest.get(2).copied()) else {
            return Err(format!(
                "drawing.note_argument: DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] \
                 [HEIGHT <mm>] [ANGLE <deg>] <text>; got {text}"
            ));
        };
        let (Ok(tx), Ok(ty)) = (tx.parse::<f64>(), ty.parse::<f64>()) else {
            return Err(format!(
                "drawing.note_argument: DRAWNOTE LEADER takes finite <tx> <ty>; got {text}"
            ));
        };
        if !(tx.is_finite() && ty.is_finite()) {
            return Err(format!(
                "drawing.note_argument: DRAWNOTE LEADER takes finite <tx> <ty>; got {text}"
            ));
        }
        leader = Some([tx, ty]);
        &rest[3..]
    } else {
        &rest[..]
    };
    let mut height = None;
    let mut angle = None;
    let mut note_words = tail;
    while let Some(first) = note_words.first() {
        if first.eq_ignore_ascii_case("HEIGHT") {
            if height.is_some() {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE accepts HEIGHT and ANGLE at most once each; \
                     got {text}"
                ));
            }
            let height_error = || {
                format!(
                    "drawing.note_height: DRAWNOTE HEIGHT must be finite, greater than 0 and at \
                     most 1000; got {text}"
                )
            };
            let Some(value_word) = note_words.get(1).copied() else {
                return Err(height_error());
            };
            let Ok(value) = value_word.parse::<f64>() else {
                return Err(height_error());
            };
            if !(value.is_finite() && value > 0.0 && value <= 1000.0) {
                return Err(height_error());
            }
            height = Some(value);
            note_words = &note_words[2..];
            continue;
        }
        if first.eq_ignore_ascii_case("ANGLE") {
            if angle.is_some() {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE accepts HEIGHT and ANGLE at most once each; \
                     got {text}"
                ));
            }
            let angle_error = || {
                format!(
                    "drawing.note_angle: DRAWNOTE ANGLE must be a finite number of degrees; got \
                     {text}"
                )
            };
            let Some(value_word) = note_words.get(1).copied() else {
                return Err(angle_error());
            };
            let Ok(value) = value_word.parse::<f64>() else {
                return Err(angle_error());
            };
            if !value.is_finite() {
                return Err(angle_error());
            }
            angle = Some(value);
            note_words = &note_words[2..];
            continue;
        }
        break;
    }
    let note_words = if note_words
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("TEXT"))
    {
        &note_words[1..]
    } else {
        note_words
    };
    let note = note_words.join(" ");
    if note.trim().is_empty() {
        return Err("drawing.note_empty: DRAWNOTE needs annotation text".to_string());
    }
    Ok(cad_app::DrawNoteInput {
        x,
        y,
        leader,
        text: note,
        border,
        height,
        angle,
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
