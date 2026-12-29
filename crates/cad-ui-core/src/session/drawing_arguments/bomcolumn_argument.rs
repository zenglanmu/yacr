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
