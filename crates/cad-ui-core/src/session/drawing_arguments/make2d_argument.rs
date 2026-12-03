//! `MAKE2D [direction] [CUT <coordinate>] [VISIBLE|HIDDEN|BOTH]`.
//!
//! The grammar is deliberately small and order-insensitive: one direction token,
//! one optional cut coordinate and one visibility token. A bare `MAKE2D` is the
//! default plan view with visible lines only; it takes the ordinary payload-free
//! command path and never reaches this parser.

#![allow(unused_imports, unused_macros)]
use super::*;

impl super::super::CadSession {
    pub(crate) fn make2d_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let mut direction = "TOP".to_string();
        let mut cut: Option<f64> = None;
        let mut hidden = false;
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let mut index = 0;
        while index < parts.len() {
            let token = parts[index].to_ascii_uppercase();
            match token.as_str() {
                "TOP" | "BOTTOM" | "FRONT" | "BACK" | "RIGHT" | "LEFT" => {
                    direction = token;
                    index += 1;
                }
                "CUT" => {
                    let Some(value) = parts.get(index + 1) else {
                        return self.refuse_argument(format!(
                            "make2d.cut: CUT needs one finite coordinate; got {text}"
                        ));
                    };
                    let Ok(value) = value.parse::<f64>() else {
                        return self.refuse_argument(format!(
                            "make2d.cut: CUT needs one finite coordinate; got {text}"
                        ));
                    };
                    if !value.is_finite() {
                        return self.refuse_argument(
                            "make2d.cut: the cut coordinate must be finite".to_string(),
                        );
                    }
                    cut = Some(value);
                    index += 2;
                }
                "VISIBLE" => {
                    hidden = false;
                    index += 1;
                }
                "HIDDEN" | "BOTH" => {
                    hidden = true;
                    index += 1;
                }
                _ => {
                    return self.refuse_argument(format!(
                        "make2d.argument: expected a direction, CUT <coordinate> or \
                         VISIBLE/HIDDEN/BOTH; got {text}"
                    ))
                }
            }
        }
        self.dispatch_typed_argument(
            "MAKE2D",
            cad_app::CommandId::Make2D,
            cad_app::CommandPayload::Make2D(cad_app::Make2DInput {
                direction,
                cut,
                hidden,
            }),
        )
    }
}
