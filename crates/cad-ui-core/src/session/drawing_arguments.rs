//! Typed `DRAWTITLE` and `DRAWDIM` command lines.
//!
//! `DRAWTITLE <FIELD> <text>` rewrites one title-block field (`title`, `sheet`,
//! `scale`). The text is the whole remainder (spaces preserved), limited to the
//! same 256 bytes the host accepts.
//!
//! `DRAWDIM <x1> <y1> <x2> <y2>` places one linear dimension annotation between
//! two **paper** points on the active projected view; `cad-app` maps them back
//! through the viewport and measures the model distance.

use cad_app::{CommandId, CommandPayload, DrawingTitleInput};
use cad_domain::Point3;

impl super::CadSession {
    pub(super) fn drawtitle_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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

    pub(super) fn drawdim_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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

impl super::CadSession {
    /// `FEATUREEDIT <order> <distance>`: rebuild one applied EXTRUDE.
    pub(super) fn featureedit_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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

impl super::CadSession {
    /// `FEATURESUPPRESS <order>` / `FEATUREUNSUPPRESS <order>`.
    pub(super) fn feature_suppress_argument(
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

impl super::CadSession {
    /// `DRAWVIEW FRONT|RIGHT`: one projected orthographic view on the sheet.
    pub(super) fn drawview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let direction = argument.trim().to_ascii_uppercase();
        if !matches!(direction.as_str(), "FRONT" | "RIGHT") {
            return self.refuse_argument(format!(
                "drawing.view_unsupported: DRAWVIEW supports FRONT and RIGHT; got {text}"
            ));
        }
        self.dispatch_typed_argument(
            "DRAWVIEW",
            cad_app::CommandId::DrawView,
            cad_app::CommandPayload::DrawingView(direction),
        )
    }
}

impl super::CadSession {
    /// `BOMSET <item> QTY <n>` / `BOMSET <item> PART <name>`.
    pub(super) fn bomset_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.splitn(3, char::is_whitespace).collect();
        if parts.len() < 3 {
            return self.refuse_argument(format!(
                "drawing.bom_argument: BOMSET takes <item> QTY <n> or <item> PART <name>; got {text}"
            ));
        }
        let item = parts[0].parse::<u32>().ok().filter(|item| *item > 0);
        let Some(item) = item else {
            return self.refuse_argument(
                "drawing.bom_argument: the item must be a positive integer".to_string(),
            );
        };
        let field = parts[1].to_ascii_uppercase();
        let value = parts[2].trim().to_string();
        if field == "QTY" && value.parse::<u64>().is_err() {
            return self.refuse_argument(
                "drawing.bom_quantity: QTY needs an unsigned integer".to_string(),
            );
        }
        if field != "QTY" && field != "PART" {
            return self.refuse_argument(format!(
                "drawing.bom_field: expected QTY or PART, got {field}"
            ));
        }
        self.dispatch_typed_argument(
            "BOMSET",
            cad_app::CommandId::BomSet,
            cad_app::CommandPayload::BomSet(cad_app::BomSetInput { item, field, value }),
        )
    }

    /// `BOMDELETE <item>`.
    pub(super) fn bomdelete_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
}

impl super::CadSession {
    /// `BOMTEMPLATE HEADER <slot> <text>` / `WIDTH <slot> <mm>` / `HEIGHT <mm>` /
    /// `RESET`.
    pub(super) fn bomtemplate_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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

impl super::CadSession {
    /// `SECTIONVIEW x1 y1 x2 y2`: a straight model-space cut line.
    pub(super) fn sectionview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let numbers: Vec<f64> = argument
            .split_whitespace()
            .filter_map(|word| word.parse::<f64>().ok())
            .collect();
        if numbers.len() != 4 || !numbers.iter().all(|value| value.is_finite()) {
            return self.refuse_argument(format!(
                "drawing.section_argument: SECTIONVIEW takes four finite model coordinates \
                 (x1 y1 x2 y2); got {text}"
            ));
        }
        self.dispatch_typed_argument(
            "SECTIONVIEW",
            cad_app::CommandId::SectionView,
            cad_app::CommandPayload::SectionView(cad_app::SectionViewInput {
                start: [numbers[0], numbers[1]],
                end: [numbers[2], numbers[3]],
            }),
        )
    }
}

impl super::CadSession {
    /// `DETAILVIEW cx cy r`: a circular detail boundary in model coordinates.
    pub(super) fn detailview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let numbers: Vec<f64> = argument
            .split_whitespace()
            .filter_map(|word| word.parse::<f64>().ok())
            .collect();
        if numbers.len() != 3 || !numbers.iter().all(|value| value.is_finite()) {
            return self.refuse_argument(format!(
                "drawing.detail_argument: DETAILVIEW takes three finite model values \
                 (cx cy r); got {text}"
            ));
        }
        self.dispatch_typed_argument(
            "DETAILVIEW",
            cad_app::CommandId::DetailView,
            cad_app::CommandPayload::DetailView(cad_app::DetailViewInput {
                center: [numbers[0], numbers[1]],
                radius: numbers[2],
            }),
        )
    }
}

impl super::CadSession {
    /// `DRAWNOTE x y <text>`: paper coordinates plus the free-text remainder.
    pub(super) fn drawnote_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let mut words = argument.split_whitespace();
        let (Some(x), Some(y)) = (words.next(), words.next()) else {
            return self.refuse_argument(format!(
                "drawing.note_argument: DRAWNOTE takes <x> <y> <text>; got {text}"
            ));
        };
        let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) else {
            return self.refuse_argument(
                "drawing.note_position: x and y must be finite paper coordinates".to_string(),
            );
        };
        if !(x.is_finite() && y.is_finite()) {
            return self.refuse_argument(
                "drawing.note_position: x and y must be finite paper coordinates".to_string(),
            );
        }
        let note = words.collect::<Vec<_>>().join(" ");
        if note.trim().is_empty() {
            return self
                .refuse_argument("drawing.note_empty: DRAWNOTE needs annotation text".to_string());
        }
        self.dispatch_typed_argument(
            "DRAWNOTE",
            cad_app::CommandId::DrawNote,
            cad_app::CommandPayload::DrawNote(cad_app::DrawNoteInput { x, y, text: note }),
        )
    }
}

impl super::CadSession {
    /// `BOMCOLUMN ADD <KEY> [HEADER]` / `BOMCOLUMN DELETE <KEY>`.
    pub(super) fn bomcolumn_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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

impl super::CadSession {
    /// `ROLLBACK <order>` / `ROLLFORWARD`.
    pub(super) fn rollback_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        if argument.trim().is_empty() {
            return self.refuse_argument(format!(
                "feature.rollback_argument: ROLLBACK needs an applied feature order; got {text}"
            ));
        }
        let order = argument.trim().parse::<u32>().map_err(|_| {
            format!("feature.rollback_argument: the order must be a u32; got {text}")
        })?;
        self.dispatch_typed_argument(
            "ROLLBACK",
            cad_app::CommandId::Rollback,
            cad_app::CommandPayload::Rollback(order),
        )
    }

    /// `ROLLFORWARD`, no argument.
    pub(super) fn rollforward_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        if !argument.trim().is_empty() {
            return self.refuse_argument(format!(
                "feature.rollforward_argument: ROLLFORWARD takes no argument; got {text}"
            ));
        }
        self.dispatch_typed_argument(
            "ROLLFORWARD",
            cad_app::CommandId::RollForward,
            cad_app::CommandPayload::None,
        )
    }
}

impl super::CadSession {
    /// `STRUCTURALMEMBER <size>`: one weldment member size for the selection.
    pub(super) fn structuralmember_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let size = argument
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("weldment.size: the member size must be a number; got {text}"))?;
        if !(size.is_finite() && size > 0.0) {
            return self.refuse_argument(
                "weldment.size: the member size must be positive and finite".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "STRUCTURALMEMBER",
            cad_app::CommandId::StructuralMember,
            cad_app::CommandPayload::StructuralMember(size),
        )
    }
}

impl super::CadSession {
    /// `ENDCAP <thickness>`: close the selected welded members.
    pub(super) fn endcap_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let thickness = argument
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("weldment.thickness: ENDCAP needs a number; got {text}"))?;
        if !(thickness.is_finite() && thickness > 0.0) {
            return self.refuse_argument(
                "weldment.thickness: the end-cap thickness must be positive and finite".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "ENDCAP",
            cad_app::CommandId::EndCap,
            cad_app::CommandPayload::EndCap(thickness),
        )
    }
}

impl super::CadSession {
    /// `GUSSET <height> <thickness>`: a plate between two selected members.
    pub(super) fn gusset_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let (Some(height), Some(thickness)) = (parts.first(), parts.get(1)) else {
            return self.refuse_argument(format!(
                "weldment.payload: GUSSET takes <height> <thickness>; got {text}"
            ));
        };
        let height = height
            .parse::<f64>()
            .map_err(|_| format!("weldment.gusset_height: not a number: {height}"))?;
        let thickness = thickness
            .parse::<f64>()
            .map_err(|_| format!("weldment.thickness: not a number: {thickness}"))?;
        if !(height.is_finite() && height > 0.0) {
            return self.refuse_argument(
                "weldment.gusset_height: the height must be positive and finite".to_string(),
            );
        }
        if !(thickness.is_finite() && thickness > 0.0) {
            return self.refuse_argument(
                "weldment.thickness: the thickness must be positive and finite".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "GUSSET",
            cad_app::CommandId::Gusset,
            cad_app::CommandPayload::Gusset { height, thickness },
        )
    }
}

impl super::CadSession {
    /// `WELDBEAD <leg> <length>`: a fillet bead between two selected members.
    pub(super) fn weldbead_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let (Some(leg), Some(length)) = (parts.first(), parts.get(1)) else {
            return self.refuse_argument(format!(
                "weldment.payload: WELDBEAD takes <leg> <length>; got {text}"
            ));
        };
        let leg = leg
            .parse::<f64>()
            .map_err(|_| format!("weldment.weld_leg: not a number: {leg}"))?;
        let length = length
            .parse::<f64>()
            .map_err(|_| format!("weldment.weld_length: not a number: {length}"))?;
        if !(leg.is_finite() && leg > 0.0) {
            return self.refuse_argument(
                "weldment.weld_leg: the leg must be positive and finite".to_string(),
            );
        }
        if !(length.is_finite() && length > 0.0) {
            return self.refuse_argument(
                "weldment.weld_length: the length must be positive and finite".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "WELDBEAD",
            cad_app::CommandId::WeldBead,
            cad_app::CommandPayload::WeldBead { leg, length },
        )
    }
}

impl super::CadSession {
    /// `WELDPROFILE ADD <name> RECT <w> <h> | TUBE <size> <wall>` /
    /// `WELDPROFILE RENAME <old> <new>` / `WELDPROFILE DELETE <name>`.
    pub(super) fn weldprofile_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let Some(action) = parts.first() else {
            return self.refuse_argument(format!(
                "weldment.payload: WELDPROFILE takes ADD/RENAME/DELETE; got {text}"
            ));
        };
        let action = action.to_ascii_uppercase();
        let mut input = cad_app::WeldProfileInput {
            action: action.clone(),
            name: String::new(),
            kind: String::new(),
            width: 0.0,
            height: 0.0,
            wall: 0.0,
            rename_to: String::new(),
        };
        match action.as_str() {
            "ADD" => {
                if parts.len() < 5 {
                    return self.refuse_argument(format!(
                        "weldment.payload: WELDPROFILE ADD takes <name> RECT <w> <h> or <name> TUBE <size> <wall>; got {text}"
                    ));
                }
                input.name = parts[1].to_string();
                input.kind = parts[2].to_ascii_uppercase();
                input.width = parts[3]
                    .parse::<f64>()
                    .map_err(|_| format!("weldment.profile_size: not a number: {}", parts[3]))?;
                let second = parts[4]
                    .parse::<f64>()
                    .map_err(|_| format!("weldment.profile_size: not a number: {}", parts[4]))?;
                match input.kind.as_str() {
                    "RECT" => input.height = second,
                    "TUBE" => input.wall = second,
                    _ => {
                        return self.refuse_argument(format!(
                            "weldment.profile_kind: expected RECT or TUBE; got {}",
                            input.kind
                        ))
                    }
                }
            }
            "RENAME" => {
                if parts.len() != 3 {
                    return self.refuse_argument(
                        "weldment.payload: WELDPROFILE RENAME takes <old> <new>".to_string(),
                    );
                }
                input.name = parts[1].to_string();
                input.rename_to = parts[2].to_string();
            }
            "DELETE" => {
                if parts.len() != 2 {
                    return self.refuse_argument(
                        "weldment.payload: WELDPROFILE DELETE takes one name".to_string(),
                    );
                }
                input.name = parts[1].to_string();
            }
            other => {
                return self.refuse_argument(format!(
                    "weldment.profile_action: expected ADD, RENAME or DELETE; got {other}"
                ))
            }
        }
        self.dispatch_typed_argument(
            "WELDPROFILE",
            cad_app::CommandId::WeldProfile,
            cad_app::CommandPayload::WeldProfile(input),
        )
    }
}

impl super::CadSession {
    /// `ENDTRIM <angle>`: fixed-angle end cut on the selected square members.
    pub(super) fn endtrim_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let angle = argument
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("weldment.trim_angle: not a number: {text}"))?;
        if !(angle.is_finite() && angle > 0.0) {
            return self.refuse_argument(
                "weldment.trim_angle: the angle must be positive and finite".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "ENDTRIM",
            cad_app::CommandId::EndTrim,
            cad_app::CommandPayload::EndTrim(angle),
        )
    }
}

impl super::CadSession {
    /// `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` / `BOMDERIVED DELETE <KEY>`.
    pub(super) fn bomderived_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let Some(action) = parts.first() else {
            return self.refuse_argument(format!(
                "drawing.bom_payload: BOMDERIVED takes ADD/DELETE; got {text}"
            ));
        };
        let action = action.to_ascii_uppercase();
        let mut input = cad_app::BomDerivedInput {
            action: action.clone(),
            key: String::new(),
            header: String::new(),
            source: String::new(),
        };
        match action.as_str() {
            "ADD" => {
                if parts.len() < 4 {
                    return self.refuse_argument(format!(
                        "drawing.bom_payload: BOMDERIVED ADD takes <KEY> <HEADER> <SOURCE>; got {text}"
                    ));
                }
                input.key = parts[1].to_ascii_uppercase();
                input.source = parts[parts.len() - 1].to_ascii_uppercase();
                input.header = parts[2..parts.len() - 1].join(" ");
            }
            "DELETE" => {
                if parts.len() != 2 {
                    return self.refuse_argument(
                        "drawing.bom_payload: BOMDERIVED DELETE takes one key".to_string(),
                    );
                }
                input.key = parts[1].to_ascii_uppercase();
            }
            other => {
                return self.refuse_argument(format!(
                    "drawing.bom_derived_action: expected ADD or DELETE; got {other}"
                ))
            }
        }
        self.dispatch_typed_argument(
            "BOMDERIVED",
            cad_app::CommandId::BomDerived,
            cad_app::CommandPayload::BomDerived(input),
        )
    }
}

impl super::CadSession {
    /// `WELDSYMBOL <kind> <length> <angle>`.
    pub(super) fn weldsymbol_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 3 {
            return self.refuse_argument(format!(
                "weldment.payload: WELDSYMBOL takes <kind> <length> <angle>; got {text}"
            ));
        }
        let kind = parts[0].to_ascii_uppercase();
        let length = parts[1]
            .parse::<f64>()
            .map_err(|_| format!("weldment.symbol_length: not a number: {}", parts[1]))?;
        let angle = parts[2]
            .parse::<f64>()
            .map_err(|_| format!("weldment.symbol_angle: not a number: {}", parts[2]))?;
        self.dispatch_typed_argument(
            "WELDSYMBOL",
            cad_app::CommandId::WeldSymbol,
            cad_app::CommandPayload::WeldSymbol {
                kind,
                length,
                angle,
            },
        )
    }
}

impl super::CadSession {
    /// `BOMTEMPLATESAVE|APPLY|DELETE <name>`.
    pub(super) fn bomtemplatepreset_argument(
        &self,
        action: &str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let name = argument.trim();
        if name.is_empty() || name.split_whitespace().count() != 1 {
            return self.refuse_argument(format!(
                "drawing.bom_template_name: BOMTEMPLATE{action} takes one name; got {text}"
            ));
        }
        self.dispatch_typed_argument(
            "BOMTEMPLATE",
            match action {
                "SAVE" => cad_app::CommandId::BomTemplateSave,
                "APPLY" => cad_app::CommandId::BomTemplateApply,
                _ => cad_app::CommandId::BomTemplateDelete,
            },
            cad_app::CommandPayload::BomTemplatePreset(cad_app::BomTemplatePresetInput {
                action: action.to_string(),
                name: name.to_string(),
            }),
        )
    }
}
