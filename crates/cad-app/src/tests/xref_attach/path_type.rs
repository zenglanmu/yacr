//! Path type (`Full`/`Relative`/`None`) and source-unit conversion contracts
//! for `-XREF ATTACH` / `-XREF RELOAD` / `-XREF PATH`.

use super::*;

/// Minimal AC1015 referenced drawing with `$INSUNITS = insunits`.
fn referenced_line_dxf_with_units(length: &str, insunits: i16) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n{insunits}\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n{length}\n21\n0.0\n31\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    )
}

fn set_host_units(app: &mut Application, source: cad_domain::Unit) {
    let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
    document.units = cad_domain::UnitContext {
        source: source.clone(),
        display: source,
        display_per_source: Some(1.0),
        decimal_places: 3,
    };
}

fn change_path_typed(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    new_path: &str,
    path_type: Option<XrefPathType>,
    files: &[(&str, String)],
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Path {
                    name: name.to_string(),
                    new_path: new_path.to_string(),
                    path_type,
                },
                options: options(files),
                host_path: host_path.map(PathBuf::from),
                default_path_type: XrefPathType::Relative,
            }),
        ),
    )
}

#[test]
fn attach_relative_path_type_resolves_against_the_host_directory() {
    let (mut app, mut session) = empty_host();
    let mut request = spec("SITE", "refs/site.dxf");
    request.path_type = Some(XrefPathType::Relative);
    let outcome = attach(
        &mut app,
        &mut session,
        &request,
        &[("refs/site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("relative attach succeeds");
    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("new xref row");
    assert_eq!(
        row.raw_path, "refs/site.dxf",
        "the relative spelling is stored"
    );
    assert_eq!(
        row.resolved_path.as_deref(),
        Some("/drawings/refs/site.dxf"),
        "the path resolves against the host drawing's directory"
    );
    assert_eq!(row.path_type, Some(XrefPathType::Relative));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert!(outcome.changes.is_some());
}

#[test]
fn attach_relative_path_type_without_a_host_directory_refuses_with_zero_writes() {
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    let mut request = spec("SITE", "refs/site.dxf");
    request.path_type = Some(XrefPathType::Relative);
    let error = attach(
        &mut app,
        &mut session,
        &request,
        &[("refs/site.dxf", referenced_line_dxf("5.0"))],
        None,
    )
    .expect_err("relative attach without a host directory refuses");
    let text = format!("{error:?}");
    assert!(text.contains("xref.attach_relative_no_host"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).external_reference("SITE").is_none());
    assert!(db_of(&app).block_by_name("SITE").is_none());
}

#[test]
fn attach_none_path_type_stores_without_loading_and_reload_refuses() {
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    let mut request = spec("SITE", "refs/ghost.dxf");
    request.path_type = Some(XrefPathType::None);
    let outcome = attach_with_options(&mut app, &mut session, &request, None, None)
        .expect("No path attaches without a file source");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(diagnostic(&outcome, "xref.attached")
        .message
        .contains("path type No path"));
    assert!(diagnostic(&outcome, "xref.attach_unit_unknown")
        .message
        .contains("unit factor 1"));
    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("row stored");
    assert_eq!(row.raw_path, "refs/ghost.dxf");
    assert_eq!(row.resolved_path, None, "No path does not resolve the path");
    assert_eq!(row.block, None, "No path loads no content");
    assert_eq!(row.status, ExternalReferenceStatus::Unloaded);
    assert_eq!(row.reason.as_deref(), Some("xref.path_type_none"));
    assert_eq!(row.path_type, Some(XrefPathType::None));
    assert!(drawing.block_by_name("SITE").is_none());
    assert!(
        drawing.entities().next().is_none(),
        "no member or placement rows"
    );

    // One-step undo removes the No path row; redo restores it verbatim.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo No path attach");
    assert!(db_of(&app).external_reference("SITE").is_none());
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo No path attach");
    assert_eq!(
        db_of(&app)
            .external_reference("SITE")
            .expect("row restored")
            .path_type,
        Some(XrefPathType::None)
    );

    // Reload and change path refuse the No path row with stable reasons and
    // zero writes; detach still removes the row.
    let before_refusal = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        "SITE",
        &[("refs/ghost.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("reload refuses a No path row");
    let text = format!("{error:?}");
    assert!(text.contains("xref.reload_no_path"), "{text}");
    assert_eq!(revision(&app), before_refusal);
    let error = change_path(
        &mut app,
        &mut session,
        "SITE",
        "refs/ghost.dxf",
        &[("refs/ghost.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("change path refuses a No path row");
    let text = format!("{error:?}");
    assert!(text.contains("xref.path_no_path"), "{text}");
    assert_eq!(revision(&app), before_refusal);

    detach(&mut app, &mut session, "SITE").expect("detach removes the No path row");
    assert!(db_of(&app).external_reference("SITE").is_none());
}

#[test]
fn attach_applies_the_source_unit_factor_and_reports_it() {
    let (mut app, mut session) = empty_host();
    set_host_units(&mut app, cad_domain::Unit::Millimeter);
    let mut request = spec("SITE", "site.dxf");
    request.path_type = Some(XrefPathType::Full);
    let outcome = attach(
        &mut app,
        &mut session,
        &request,
        &[("site.dxf", referenced_line_dxf_with_units("1.0", 1))],
        Some("/drawings/host.dxf"),
    )
    .expect("inch source into millimetre host attaches");
    let factor_diagnostic = diagnostic(&outcome, "xref.attach_unit_factor");
    assert!(
        factor_diagnostic.message.contains("source unit in"),
        "{}",
        factor_diagnostic.message
    );
    assert!(
        factor_diagnostic.message.contains("host unit mm"),
        "{}",
        factor_diagnostic.message
    );
    assert!(
        factor_diagnostic.message.contains("unit factor 25.4"),
        "{}",
        factor_diagnostic.message
    );
    let drawing = db_of(&app);
    let block_id = drawing
        .external_reference("SITE")
        .expect("row")
        .block
        .expect("block");
    let transform = insert_transform(drawing, block_id);
    let origin = transform.apply_point(xy(0.0, 0.0));
    let unit = transform.apply_point(xy(1.0, 0.0));
    assert!((origin.x).abs() < 1e-9 && (origin.y).abs() < 1e-9);
    assert!(
        (unit.x - 25.4).abs() < 1e-9,
        "one source inch becomes 25.4 host millimetres, got {}",
        unit.x
    );
    assert!((unit.y).abs() < 1e-9);
}

#[test]
fn attach_without_source_units_reports_unknown_and_keeps_the_scale() {
    let (mut app, mut session) = empty_host();
    let mut request = spec("SITE", "site.dxf");
    request.path_type = Some(XrefPathType::Full);
    request.scale = [2.0, 2.0, 2.0];
    let outcome = attach(
        &mut app,
        &mut session,
        &request,
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("unitless source attaches");
    let unknown = diagnostic(&outcome, "xref.attach_unit_unknown");
    assert!(
        unknown.message.contains("unit factor 1"),
        "{}",
        unknown.message
    );
    let drawing = db_of(&app);
    let block_id = drawing
        .external_reference("SITE")
        .expect("row")
        .block
        .expect("block");
    let transform = insert_transform(drawing, block_id);
    let unit = transform.apply_point(xy(1.0, 0.0));
    assert!(
        (unit.x - 2.0).abs() < 1e-9,
        "the typed scale is kept, got {}",
        unit.x
    );
    assert_eq!(
        drawing.external_reference("SITE").expect("row").path_type,
        None,
        "an explicit Full path keeps the legacy omitted-key shape"
    );
}

#[test]
fn reload_and_path_preserve_or_change_the_path_type() {
    let (mut app, mut session) = empty_host();
    let mut request = spec("SITE", "refs/site.dxf");
    request.path_type = Some(XrefPathType::Relative);
    attach(
        &mut app,
        &mut session,
        &request,
        &[("refs/site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("relative attach");
    assert_eq!(
        db_of(&app).external_reference("SITE").unwrap().path_type,
        Some(XrefPathType::Relative)
    );

    // RELOAD keeps the stored path type and the relative spelling.
    reload(
        &mut app,
        &mut session,
        "SITE",
        &[("refs/site.dxf", referenced_line_dxf("9.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("relative reload");
    let row = db_of(&app).external_reference("SITE").unwrap().clone();
    assert_eq!(row.path_type, Some(XrefPathType::Relative));
    assert_eq!(row.raw_path, "refs/site.dxf");
    assert_eq!(
        row.resolved_path.as_deref(),
        Some("/drawings/refs/site.dxf")
    );

    // PATH with an explicit PATHTYPE FULL changes the path type and stores the
    // absolute spelling (Full uses the legacy omitted-key shape).
    change_path_typed(
        &mut app,
        &mut session,
        "SITE",
        "/drawings/abs.dxf",
        Some(XrefPathType::Full),
        &[("abs.dxf", referenced_line_dxf("11.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("path full");
    let row = db_of(&app).external_reference("SITE").unwrap().clone();
    assert_eq!(row.path_type, None, "Full is the legacy omitted-key shape");
    assert_eq!(row.raw_path, "/drawings/abs.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/abs.dxf"));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);

    // PATH back to RELATIVE stores the relative spelling and the explicit type.
    change_path_typed(
        &mut app,
        &mut session,
        "SITE",
        "rel.dxf",
        Some(XrefPathType::Relative),
        &[("rel.dxf", referenced_line_dxf("13.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("path relative");
    let row = db_of(&app).external_reference("SITE").unwrap().clone();
    assert_eq!(row.path_type, Some(XrefPathType::Relative));
    assert_eq!(row.raw_path, "rel.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/rel.dxf"));

    // PATH with PATHTYPE NONE refuses with a stable reason and zero writes.
    let before = revision(&app);
    let error = change_path_typed(
        &mut app,
        &mut session,
        "SITE",
        "rel.dxf",
        Some(XrefPathType::None),
        &[("rel.dxf", referenced_line_dxf("13.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("PATH PATHTYPE NONE refuses");
    let text = format!("{error:?}");
    assert!(text.contains("xref.path_no_path"), "{text}");
    assert_eq!(revision(&app), before);
}
