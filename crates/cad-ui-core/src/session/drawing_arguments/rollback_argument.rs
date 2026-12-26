#![allow(unused_imports, unused_macros)]
use super::*;

impl super::super::CadSession {
    /// `ROLLBACK <order>` / `ROLLFORWARD`.
    pub(crate) fn rollback_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
    pub(crate) fn rollforward_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `STRUCTURALMEMBER <size>`: one weldment member size for the selection.
    pub(crate) fn structuralmember_argument(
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
impl super::super::CadSession {
    /// `ENDCAP <thickness>`: close the selected welded members.
    pub(crate) fn endcap_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `GUSSET <height> <thickness>`: a plate between two selected members.
    pub(crate) fn gusset_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `WELDBEAD <leg> <length>`: a fillet bead between two selected members.
    pub(crate) fn weldbead_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `WELDPROFILE ADD <name> RECT <w> <h> | TUBE <size> <wall>` /
    /// `WELDPROFILE RENAME <old> <new>` / `WELDPROFILE DELETE <name>`.
    pub(crate) fn weldprofile_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `ENDTRIM <angle>`: fixed-angle end cut on the selected square members.
    pub(crate) fn endtrim_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` / `BOMDERIVED DELETE <KEY>`.
    pub(crate) fn bomderived_argument(&self, argument: &str, text: &str) -> Result<(), String> {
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
impl super::super::CadSession {
    /// `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`.
    pub(crate) fn weldsymbol_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 3 && parts.len() != 6 {
            return self.refuse_argument(format!(
                "weldment.payload: WELDSYMBOL takes <kind> <length> <angle> [LEADER <x> <y>]; got {text}"
            ));
        }
        let kind = parts[0].to_ascii_uppercase();
        let length = parts[1]
            .parse::<f64>()
            .map_err(|_| format!("weldment.symbol_length: not a number: {}", parts[1]))?;
        let angle = parts[2]
            .parse::<f64>()
            .map_err(|_| format!("weldment.symbol_angle: not a number: {}", parts[2]))?;
        let leader = if parts.len() == 6 {
            if !parts[3].eq_ignore_ascii_case("LEADER") {
                return self.refuse_argument(format!(
                    "weldment.payload: WELDSYMBOL takes <kind> <length> <angle> [LEADER <x> <y>]; got {text}"
                ));
            }
            let x = parts[4].parse::<f64>().map_err(|_| {
                format!(
                    "weldment.payload: WELDSYMBOL leader <x> must be a finite number: {}",
                    parts[4]
                )
            })?;
            let y = parts[5].parse::<f64>().map_err(|_| {
                format!(
                    "weldment.payload: WELDSYMBOL leader <y> must be a finite number: {}",
                    parts[5]
                )
            })?;
            if !(x.is_finite() && y.is_finite()) {
                return self.refuse_argument(format!(
                    "weldment.payload: WELDSYMBOL leader <x> <y> must be finite; got {text}"
                ));
            }
            Some([x, y])
        } else {
            None
        };
        self.dispatch_typed_argument(
            "WELDSYMBOL",
            cad_app::CommandId::WeldSymbol,
            cad_app::CommandPayload::WeldSymbol(cad_app::WeldSymbolInput {
                kind,
                length,
                angle,
                leader,
            }),
        )
    }
}
impl super::super::CadSession {
    /// `BOMTEMPLATESAVE|APPLY|DELETE <name>`.
    pub(crate) fn bomtemplatepreset_argument(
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
