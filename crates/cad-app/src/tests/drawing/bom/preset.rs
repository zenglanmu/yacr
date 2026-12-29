pub(crate) fn preset(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::BomTemplateSave,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::BomTemplatePreset(crate::BomTemplatePresetInput {
                action: action.into(),
                name: name.into(),
            }),
        },
    )
}
