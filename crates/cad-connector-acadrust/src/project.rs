
fn project(file_name: &str, database: &SheetSetDatabase) -> SheetSetInspection {
    let mut warnings = Vec::new();
    let mut limits = Limits::default();
    let sheet_set = database.sheet_set();
    let file_revision = match database.root.prop("FileRevision") {
        Some(raw) => match raw.trim().parse::<i32>() {
            Ok(value) => Some(value),
            Err(_) => {
                warnings.push(format!(
                    "sheetset.file_revision_unparsed: the stored FileRevision `{}` is not an integer",
                    raw.chars().take(64).collect::<String>()
                ));
                None
            }
        },
        None => None,
    };
    let project = SheetSetProjectInspection {
        name: sheet_set.prop("ProjectName").map(str::to_string),
        number: sheet_set.prop("ProjectNumber").map(str::to_string),
        phase: sheet_set.prop("ProjectPhase").map(str::to_string),
        milestone: sheet_set.prop("ProjectMilestone").map(str::to_string),
    };
    let custom_properties = project_custom_properties(sheet_set, &mut limits, &mut warnings);
    let publish_options = project_publish_options(sheet_set, &mut limits, &mut warnings);
    let view_categories = project_view_categories(database, &mut limits, &mut warnings);
    let nodes = project_nodes(sheet_set, 0, &mut limits, &mut warnings);
    SheetSetInspection {
        file_name: file_name.to_string(),
        name: sheet_set.prop("Name").map(str::to_string),
        description: sheet_set.prop("Desc").map(str::to_string),
        file_revision,
        project,
        custom_properties,
        publish_options,
        view_categories,
        nodes,
        warnings,
    }
}
