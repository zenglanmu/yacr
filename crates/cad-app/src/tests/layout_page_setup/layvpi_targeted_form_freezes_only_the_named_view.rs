#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn layvpi_targeted_form_freezes_only_the_named_viewport() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    switch_to_sheet(&mut app, &mut session);
    app.execute(
        &mut session,
        mview(vec![point(0.0, 0.0), point(50.0, 50.0)]),
    )
    .expect("first viewport");
    app.execute(
        &mut session,
        mview(vec![point(60.0, 0.0), point(100.0, 50.0)]),
    )
    .expect("second viewport");
    let start = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::LayVpi,
                layout_payload(LayoutPayload::FreezeViewportLayersIn {
                    layers: vec!["0".into()],
                    viewport: 1,
                }),
            ),
        )
        .expect("the targeted LAYVPI form freezes one viewport");
    assert_eq!(codes(&outcome), vec!["layvpi.frozen"]);
    assert!(outcome.diagnostics[0].message.contains("viewport 1"));
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    let frozen = viewports(&app);
    assert_eq!(frozen[0].layer_overrides.get(&LayerId(0)), None);
    assert_eq!(frozen[1].layer_overrides.get(&LayerId(0)), Some(&true));
    assert!(
        drawing(&app).layer(LayerId(0)).unwrap().visible,
        "the global layer table is untouched"
    );

    // The targeted form is how a caller expresses "all except the current one":
    // freezing the other viewport leaves the first one alone.
    app.execute(
        &mut session,
        command(
            CommandId::LayVpi,
            layout_payload(LayoutPayload::FreezeViewportLayersIn {
                layers: vec!["0".into()],
                viewport: 0,
            }),
        ),
    )
    .expect("the other viewport");
    assert_eq!(
        viewports(&app)[0].layer_overrides.get(&LayerId(0)),
        Some(&true)
    );

    let before = revision(&app);
    let unknown = refusal(app.execute(
        &mut session,
        command(
            CommandId::LayVpi,
            layout_payload(LayoutPayload::FreezeViewportLayersIn {
                layers: vec!["0".into()],
                viewport: 9,
            }),
        ),
    ));
    assert!(unknown.contains("layvpi.unknown_viewport"), "{unknown}");
    assert_eq!(revision(&app), before);
}
