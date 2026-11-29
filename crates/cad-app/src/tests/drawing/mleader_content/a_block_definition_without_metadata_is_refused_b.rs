#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_block_definition_without_metadata_is_refused_by_name() {
    // `cad-db` resolves a block *name* through its name/base-point metadata, so a
    // definition with no metadata is not addressable: the content creation refuses
    // by name and writes nothing (the domain's `mleader.block_metadata_missing`
    // covers a caller that resolves the id another way; see
    // `cad-domain/tests/multileader_content.rs`).
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(9),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Door".into())), ""),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.block_missing")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(
        !app.workspace.documents[&DocumentId(1)]
            .drawing
            .model_space()
            .iter()
            .any(|entity| matches!(entity.geometry, SemanticGeometry::MultiLeader(_))),
        "no leader was inserted"
    );
}
#[test]
pub(crate) fn content_block_refusals_write_nothing() {
    // An unknown block name.
    let (mut app, mut session) = block_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Missing".into())), ""),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.block_missing")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));

    // A block content with annotation text is contradictory.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Door".into())), "Note"),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.block_text_unexpected")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(
        !app.workspace.documents[&DocumentId(1)]
            .drawing
            .model_space()
            .iter()
            .any(|entity| matches!(entity.geometry, SemanticGeometry::MultiLeader(_))),
        "nothing was inserted"
    );
}
#[test]
pub(crate) fn content_tolerance_creates_stores_and_draws_the_frame() {
    let (mut app, mut session) = block_app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Tolerance), "|0.05|A|B"),
    )
    .expect("tolerance content is creatable");
    assert!(
        outcome.diagnostics.iter().any(|row| {
            row.code == "mleader.content_tolerance" && row.message.contains("entity 172 = 3")
        }),
        "{:?}",
        outcome.diagnostics
    );

    let leader = the_leader(&app);
    assert_eq!(leader.content().kind(), MLeaderContentKind::Tolerance);
    let tolerance = leader.tolerance_content().expect("the frame payload");
    assert_eq!(
        tolerance,
        &MLeaderToleranceContent {
            text: "|0.05|A|B".into(),
            height: 0.18,
        }
    );
    assert_eq!(leader.text().string, "");
    assert_ne!(leader.override_mask() & MASK_CONTENT_TYPE, 0);

    // Border polyline + dividers + one TEXT per compartment.
    let closed = leader
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Polyline { closed: true, .. }))
        .count();
    let cell_texts: Vec<String> = leader
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(closed, 1, "the frame border");
    assert_eq!(cell_texts, vec!["0.05", "A", "B"]);
}
#[test]
pub(crate) fn content_tolerance_round_trips_and_refuses_an_empty_frame() {
    let (mut app, mut session) = block_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Tolerance), "|0.05|A|B"),
    )
    .expect("tolerance content is creatable");

    let reimported = round_trip(&app);
    assert_eq!(
        reimported.content().kind(),
        MLeaderContentKind::Tolerance,
        "the tolerance kind reaches entity 172 = 3 and reloads from the style 170 record"
    );
    let tolerance = reimported.tolerance_content().expect("the frame payload");
    assert_eq!(tolerance.text, "|0.05|A|B");
    assert!(approx(tolerance.height, 0.18), "{}", tolerance.height);

    // A missing frame text is a named refusal that writes nothing.
    let (mut app, mut session) = block_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Tolerance), "   "),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.tolerance_text_required")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn a_non_finite_style_height_cannot_reach_the_frame() {
    // The style table normalises a non-finite size to the pinned constant
    // (`MLeaderStyle::resolved`), so the command never sees a NaN height: the
    // frame is sized from the resolved value. The named `mleader.tolerance_height`
    // refusal guards the constructor's own input and is pinned in
    // `cad-domain/tests/multileader_content.rs`.
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.text_height = f64::NAN;
    let (mut app, mut session) = block_app_with_style(standard);
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Tolerance), "|0.05"),
    )
    .expect("the resolved style height is normalised, so the frame is sized");
    let leader = the_leader(&app);
    let tolerance = leader.tolerance_content().expect("the frame payload");
    assert!(
        tolerance.height.is_finite() && tolerance.height > 0.0,
        "{tolerance:?}"
    );
}
#[test]
pub(crate) fn mtext_and_content_less_creation_are_unchanged() {
    // The default (no CONTENT option) is the pre-existing MText rule.
    let (mut app, mut session) = block_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(None, "Note"),
    )
    .expect("the default content");
    let leader = the_leader(&app);
    assert_eq!(leader.content().kind(), MLeaderContentKind::Text);
    assert_eq!(leader.text().string, "Note");
    assert_eq!(leader.override_mask(), 0, "no option, no override bit");

    // An explicit `CONTENT MTEXT` is the same thing.
    let (mut app, mut session) = block_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::MText), "Note"),
    )
    .expect("explicit MTEXT");
    let explicit = the_leader(&app);
    assert_eq!(explicit.content().kind(), MLeaderContentKind::Text);
    assert_eq!(explicit.override_mask(), 0);

    // An empty text still creates a content-less leader.
    let (mut app, mut session) = block_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(None, "   "),
    )
    .expect("content-less creation");
    let content_less = the_leader(&app);
    assert_eq!(content_less.content().kind(), MLeaderContentKind::None);
    assert!(content_less.text().string.is_empty());
}
/// The `(group code, value)` pairs of a DXF text file, in order (DXF is strictly
/// code/value pairs, so a blind pairing is exact).
pub(crate) fn dxf_pairs(text: &str) -> Vec<(i16, String)> {
    let mut lines = text.lines().map(str::trim);
    let mut pairs = Vec::new();
    while let (Some(code), Some(value)) = (lines.next(), lines.next()) {
        if let Ok(code) = code.parse::<i16>() {
            pairs.push((code, value.to_string()));
        }
    }
    pairs
}
/// The groups of the record that starts with `(0, kind)` and matches `keep`.
pub(crate) fn record<'a>(
    pairs: &'a [(i16, String)],
    kind: &str,
    keep: impl Fn(&[(i16, String)]) -> bool,
) -> &'a [(i16, String)] {
    let mut start = 0;
    while start < pairs.len() {
        if pairs[start].0 == 0 && pairs[start].1 == kind {
            let end = pairs[start + 1..]
                .iter()
                .position(|(code, _)| *code == 0)
                .map(|offset| start + 1 + offset)
                .unwrap_or(pairs.len());
            let candidate = &pairs[start..end];
            if keep(candidate) {
                return candidate;
            }
            start = end;
        } else {
            start += 1;
        }
    }
    panic!("no {kind} record matches");
}
pub(crate) fn first_value(record: &[(i16, String)], code: i16) -> Option<f64> {
    record
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .and_then(|(_, value)| value.parse::<f64>().ok())
}
pub(crate) fn triple(record: &[(i16, String)], x: i16, y: i16, z: i16) -> Point3 {
    Point3 {
        x: first_value(record, x).unwrap_or(f64::NAN),
        y: first_value(record, y).unwrap_or(f64::NAN),
        z: first_value(record, z).unwrap_or(f64::NAN),
    }
}
/// The written placement of the leader's block content: the `BLOCK` record's
/// base point (`10/20/30`) and the `MULTILEADER`'s `CONTEXT_DATA` insertion point
/// (`15/25/35`), which is the group pair a reader subtracts the base from.
pub(crate) fn written_block_placement(bytes: &[u8], block_name: &str) -> (Point3, Point3) {
    let text = std::str::from_utf8(bytes).expect("ASCII DXF");
    let pairs = dxf_pairs(text);
    let block = record(&pairs, "BLOCK", |candidate| {
        candidate
            .iter()
            .any(|(code, value)| *code == 2 && value == block_name)
    });
    let base = triple(block, 10, 20, 30);
    let leader = record(&pairs, "MULTILEADER", |_| true);
    let context_start = leader
        .iter()
        .position(|(code, value)| *code == 300 && value.starts_with("CONTEXT_DATA"))
        .expect("the CONTEXT_DATA block");
    let context = &leader[context_start..];
    let insertion = triple(context, 15, 25, 35);
    (base, insertion)
}
