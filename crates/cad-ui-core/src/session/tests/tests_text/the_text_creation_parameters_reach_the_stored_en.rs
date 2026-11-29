#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_text_creation_parameters_reach_the_stored_entities_through_the_ui_session() {
    use cad_domain::{TextAlignH, TextAlignV};

    // TEXT: 30° on the channel becomes π/6 radians in the entity.
    let session = fresh_session();
    session
        .set_tool_parameter(ToolParameter::TextRotation, ToolValue::Number(30.0))
        .expect("a finite rotation is accepted");
    session.command("TEXT").expect("TEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    session.set_tool_text("ROT").expect("the text");
    let (rotation, h_align, v_align) = text_layout(&session, "AcDbText");
    assert_eq!(
        rotation,
        30.0_f64.to_radians(),
        "TEXT stores the radians of the channel's degrees"
    );
    assert_eq!(
        (h_align, v_align),
        (TextAlignH::Left, TextAlignV::Baseline),
        "TEXT keeps the style-default alignment"
    );

    // MTEXT: the same rotation plus attachment code 9 (bottom-right).
    let session = fresh_session();
    session
        .set_tool_parameter(ToolParameter::TextRotation, ToolValue::Number(-30.0))
        .expect("a finite rotation is accepted");
    session
        .set_tool_parameter(ToolParameter::MTextAttachment, ToolValue::Number(9.0))
        .expect("a code in the closed set is accepted");
    session.command("MTEXT").expect("MTEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    click(&session, [520.0, 360.0], 3);
    session.set_tool_text("NEG").expect("the text");
    let (rotation, h_align, v_align) = text_layout(&session, "AcDbMText");
    assert_eq!(
        rotation,
        -30.0_f64.to_radians(),
        "MTEXT stores the negative radians verbatim"
    );
    assert_eq!(
        (h_align, v_align),
        (TextAlignH::Right, TextAlignV::Bottom),
        "attachment code 9 is the bottom-right cell"
    );
}
