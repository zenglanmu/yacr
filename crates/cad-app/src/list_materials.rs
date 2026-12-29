impl Application {

    /// `MATERIALS`: the read-only material report.
    pub(crate) fn list_materials(&self, command: &Command) -> CadResult<CommandOutcome> {
        let rows = self
            .workspace
            .documents
            .get(&command.document)
            .map(|document| document.drawing.as_ref())
            .map(|drawing| {
                let materials = drawing.materials();
                let mut counts: std::collections::BTreeMap<u64, usize> =
                    std::collections::BTreeMap::new();
                for seq in materials.assignments().values() {
                    *counts.entry(seq.0).or_insert(0) += 1;
                }
                let mut face_counts: std::collections::BTreeMap<u64, usize> =
                    std::collections::BTreeMap::new();
                for seq in materials.face_assignments().values() {
                    *face_counts.entry(seq.0).or_insert(0) += 1;
                }
                materials
                    .materials()
                    .iter()
                    .take(20)
                    .map(|material| {
                        let texture = material
                            .texture
                            .as_deref()
                            .map(|key| format!(" texture:{key}"))
                            .unwrap_or_default();
                        format!(
                            "{} {}{} ({} painted, {} face(s))",
                            material.name,
                            color_hex(material.color),
                            texture,
                            counts.get(&material.seq.0).copied().unwrap_or(0),
                            face_counts.get(&material.seq.0).copied().unwrap_or(0)
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let document = if rows.is_empty() {
            "no material in this document".to_string()
        } else {
            format!("{} material(s): {}", rows.len(), rows.join(", "))
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "materials.listed".into(),
                message: format!(
                    "MATERIALS: {document}; built-in palette: {}",
                    builtin_names()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
