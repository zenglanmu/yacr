impl Application {

    /// `GRID <x1> <y1> <x2> <y2> [name]`: one named grid line with a bubble.
    pub(crate) fn build_grid(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Grid(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "grid.payload",
                    "GRID takes <x1> <y1> <x2> <y2> [name]",
                ))
            }
        };
        for (label, point) in [("start", input.start), ("end", input.end)] {
            if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
                return Err(invalid(
                    "grid.point",
                    format!("the {label} point is not finite"),
                ));
            }
        }
        let length = ((input.end.x - input.start.x).powi(2)
            + (input.end.y - input.start.y).powi(2)
            + (input.end.z - input.start.z).powi(2))
        .sqrt();
        validate_length("grid.length", "the grid line length", length)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("grid.name", name)?,
            None => auto_name(drawing, "grid", "Grid"),
        };
        let element = native_element(
            "grid",
            &name,
            vec![pset(
                "Grid Data",
                vec![
                    text_property("Name", &name),
                    text_property("Category", "grid"),
                    real_property("Length", length),
                ],
            )],
        );
        let mid = Point3 {
            x: (input.start.x + input.end.x) * 0.5 + 2.0,
            y: (input.start.y + input.end.y) * 0.5 + 2.0,
            z: (input.start.z + input.end.z) * 0.5,
        };
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![
                ArchitectureEntry::new(SemanticGeometry::Line {
                    start: input.start,
                    end: input.end,
                })
                .with_element(element),
                text_entry(mid, name.clone(), 3.0),
            ],
            "grid",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "grid.created".into(),
            message: format!("GRID: created `{name}` ({length} long)"),
        }];
        Ok(outcome)
    }
}
