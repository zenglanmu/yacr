#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn bomtemplate_presets_save_apply_and_delete_a_column_format() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    for (field, slot, value) in [
        ("HEADER", Some("PART"), "PART NAME"),
        ("WIDTH", Some("ITEM"), "24"),
        ("HEIGHT", None, "4"),
    ] {
        edit(
            &mut app,
            &mut session,
            CommandId::BomTemplate,
            CommandPayload::BomTemplate(crate::BomTemplateInput {
                field: field.into(),
                slot: slot.map(str::to_string),
                value: value.into(),
            }),
        );
    }
    preset(&mut app, &mut session, "SAVE", "WELD-STD").expect("save");
    assert_eq!(session.bom_templates.len(), 1);
    assert_eq!(session.bom_templates[0].template.headers[1], "PART NAME");
    // Reset to the default, then apply the preset back.
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "RESET".into(),
            slot: None,
            value: String::new(),
        }),
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "PART NAME"));
    preset(&mut app, &mut session, "APPLY", "WELD-STD").expect("apply");
    let table = session
        .drawing_bom
        .iter()
        .find(|table| !table.rollup)
        .expect("table");
    assert_eq!(table.template.headers[1], "PART NAME");
    assert_eq!(table.template.widths[0], 24.0);
    assert!((table.template.text_height - 4.0).abs() < 1e-9);
    assert!(paper_texts(&app).iter().any(|text| text == "PART NAME"));
    // Missing presets and invalid names are refused.
    let error = preset(&mut app, &mut session, "APPLY", "MISSING").expect_err("missing");
    assert!(
        format!("{error}").contains("drawing.bom_template_missing"),
        "{error}"
    );
    let error = preset(&mut app, &mut session, "SAVE", "bad name").expect_err("name");
    assert!(
        format!("{error}").contains("drawing.bom_template_name"),
        "{error}"
    );
    preset(&mut app, &mut session, "DELETE", "WELD-STD").expect("delete");
    assert!(session.bom_templates.is_empty());
    let error = preset(&mut app, &mut session, "DELETE", "WELD-STD").expect_err("missing");
    assert!(
        format!("{error}").contains("drawing.bom_template_missing"),
        "{error}"
    );
}
