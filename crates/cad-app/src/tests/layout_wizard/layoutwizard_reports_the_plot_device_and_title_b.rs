#![allow(unused_imports, unused_macros)]
use super::*;

/// Printers/plot devices and title blocks stay unavailable: the layout is still
/// created with its authored paper settings, and the step is refused by name.
#[test]
pub(crate) fn layoutwizard_reports_the_plot_device_and_title_block_steps_as_unavailable() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::LayoutWizard,
                layout_payload(LayoutPayload::Wizard {
                    name: "Sheet8".into(),
                    paper: Some(a4()),
                    arrangement: None,
                    unavailable: vec![
                        UnavailableWizardStep::PlotDevice("DWG To PDF.pc3".into()),
                        UnavailableWizardStep::TitleBlock("ISO_A3_TITLEBLOCK".into()),
                    ],
                }),
            ),
        )
        .expect("the layout is still created");
    assert_eq!(
        codes(&outcome),
        vec![
            "layout.created",
            "layoutwizard.paper_applied",
            "layoutwizard.plot_device_not_implemented",
            "layoutwizard.title_block_not_implemented",
        ]
    );
    assert!(
        outcome.diagnostics[2].message.contains("DWG To PDF.pc3")
            && outcome.diagnostics[2].message.contains("NOT applied"),
        "the plot-device refusal names the request and states it was not applied: {}",
        outcome.diagnostics[2].message
    );
    assert!(
        outcome.diagnostics[3].message.contains("ISO_A3_TITLEBLOCK"),
        "{}",
        outcome.diagnostics[3].message
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let layout = drawing(&app)
        .layout(LayoutId(3))
        .expect("the layout was created with its paper setup");
    assert!(
        layout.viewports.is_empty(),
        "no arrangement was requested, so no viewport is invented"
    );
    let stored = drawing(&app)
        .plot_settings(LayoutId(3))
        .expect("the authored paper setup is applied");
    assert_eq!(stored.paper_size_name, "A4");
    assert_eq!(stored.provenance, cad_db::PlotProvenance::Authored);
}
/// A plot-style-table request is reported with its own code as well.
#[test]
pub(crate) fn layoutwizard_reports_the_plot_style_step_as_unavailable() {
    let (mut app, mut session) = fixture();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::LayoutWizard,
                layout_payload(LayoutPayload::Wizard {
                    name: "Sheet9".into(),
                    paper: Some(a4()),
                    arrangement: Some("Single".into()),
                    unavailable: vec![UnavailableWizardStep::PlotStyle("monochrome.ctb".into())],
                }),
            ),
        )
        .expect("the layout and its arrangement are still created");
    assert_eq!(
        codes(&outcome),
        vec![
            "layout.created",
            "layoutwizard.paper_applied",
            "layoutwizard.arrangement_applied",
            "layoutwizard.plot_style_not_implemented",
        ]
    );
    let layout = drawing(&app)
        .layout(LayoutId(3))
        .expect("the layout was created");
    assert_eq!(
        layout.viewports.len(),
        1,
        "the arrangement is still applied"
    );
}
