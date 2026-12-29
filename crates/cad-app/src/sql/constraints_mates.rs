
fn constraints(session: &SessionState) -> Vec<Row> {
    session
        .constraint_relations
        .iter()
        .enumerate()
        .map(|(index, constraint)| {
            row(vec![
                ("index", int(index as i64)),
                ("kind", text(constraint.kind.token())),
                ("entities", text(ids_json(&constraint.entities))),
                ("value", opt_real(constraint.value)),
            ])
        })
        .collect()
}

fn mates(session: &SessionState) -> Vec<Row> {
    session
        .assembly_mates
        .iter()
        .enumerate()
        .map(|(index, mate)| {
            row(vec![
                ("index", int(index as i64)),
                ("kind", text(mate.kind.token())),
                ("components", text(ids_json(&mate.components))),
                ("value", opt_real(mate.value)),
                ("sub_elements", text(json!(mate.sub_elements).to_string())),
            ])
        })
        .collect()
}

fn features(session: &SessionState) -> Vec<Row> {
    session
        .feature_history
        .iter()
        .map(|feature| {
            row(vec![
                ("order", int(feature.order as i64)),
                ("operation", text(feature.operation.as_token())),
                ("target", int(feature.target.0 as i64)),
                ("inputs", text(ids_json(&feature.inputs))),
                ("value", opt_real(feature.value)),
                ("suppressed", boolean(feature.suppressed)),
            ])
        })
        .collect()
}

fn drawing_bom(session: &SessionState) -> Vec<Row> {
    let mut rows = Vec::new();
    for table in &session.drawing_bom {
        for bom in &table.rows {
            rows.push(row(vec![
                ("sheet", int(table.sheet.0 as i64)),
                ("rollup", boolean(table.rollup)),
                ("item", int(bom.item as i64)),
                ("part", text(bom.part.clone())),
                ("quantity", int(bom.quantity as i64)),
                ("values", text(json!(bom.values).to_string())),
            ]));
        }
    }
    rows
}

fn weldment_members(session: &SessionState) -> Vec<Row> {
    session
        .weldment_members
        .iter()
        .map(|member| {
            row(vec![
                ("entity", int(member.entity.0 as i64)),
                ("line", int(member.line.0 as i64)),
                ("size", real(member.size)),
                ("profile", opt_text(member.profile.clone())),
                ("end_trim", opt_real(member.end_trim)),
            ])
        })
        .collect()
}

fn weldment_caps(session: &SessionState) -> Vec<Row> {
    session
        .weldment_caps
        .iter()
        .map(|cap| {
            row(vec![
                ("entity", int(cap.entity.0 as i64)),
                ("member", int(cap.member.0 as i64)),
                ("thickness", real(cap.thickness)),
            ])
        })
        .collect()
}

fn weldment_gussets(session: &SessionState) -> Vec<Row> {
    session
        .weldment_gussets
        .iter()
        .map(|gusset| {
            row(vec![
                ("entity", int(gusset.entity.0 as i64)),
                ("member_a", int(gusset.member_a.0 as i64)),
                ("member_b", int(gusset.member_b.0 as i64)),
                ("height", real(gusset.height)),
                ("thickness", real(gusset.thickness)),
            ])
        })
        .collect()
}

fn weldment_welds(session: &SessionState) -> Vec<Row> {
    session
        .weldment_welds
        .iter()
        .map(|weld| {
            row(vec![
                ("entity", int(weld.entity.0 as i64)),
                ("member_a", int(weld.member_a.0 as i64)),
                ("member_b", int(weld.member_b.0 as i64)),
                ("leg", real(weld.leg)),
                ("length", real(weld.length)),
            ])
        })
        .collect()
}

fn weld_profiles(session: &SessionState) -> Vec<Row> {
    session
        .weld_profiles
        .iter()
        .map(|profile| {
            row(vec![
                ("name", text(profile.name.clone())),
                ("width", real(profile.width)),
                ("height", real(profile.height)),
                ("wall", opt_real(profile.wall)),
            ])
        })
        .collect()
}

fn weld_symbols(session: &SessionState) -> Vec<Row> {
    session
        .weld_symbols
        .iter()
        .map(|symbol| {
            row(vec![
                ("member", int(symbol.member.0 as i64)),
                ("kind", text(symbol.kind.clone())),
                ("length", real(symbol.length)),
                ("angle", real(symbol.angle)),
            ])
        })
        .collect()
}

fn entity_bounds(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .entities()
        .map(|entity| {
            let mut accumulator = BoundsAccumulator::new();
            accumulator.add_geometry(&entity.geometry);
            let bounds = accumulator.finish();
            let (bounded, min, max) = match bounds {
                Some((min, max)) => (true, Some(min), Some(max)),
                None => (false, None, None),
            };
            row(vec![
                ("entity", int(entity.id.0 as i64)),
                ("space", text(space_name(drawing, &entity.space))),
                ("bounded", boolean(bounded)),
                ("min_x", opt_real(min.map(|point| point.x))),
                ("min_y", opt_real(min.map(|point| point.y))),
                ("min_z", opt_real(min.map(|point| point.z))),
                ("max_x", opt_real(max.map(|point| point.x))),
                ("max_y", opt_real(max.map(|point| point.y))),
                ("max_z", opt_real(max.map(|point| point.z))),
            ])
        })
        .collect()
}

fn drawing_bounds(drawing: &DrawingDatabase) -> Vec<Row> {
    let (bounds, source) = drawing.bounds_with_source();
    let (bounded, min, max) = match bounds {
        Some((min, max)) => (true, Some(min), Some(max)),
        None => (false, None, None),
    };
    vec![row(vec![
        ("bounded", boolean(bounded)),
        ("cached", boolean(source == BoundsSource::Cached)),
        ("revision", int(drawing.revision().0 as i64)),
        ("min_x", opt_real(min.map(|point| point.x))),
        ("min_y", opt_real(min.map(|point| point.y))),
        ("min_z", opt_real(min.map(|point| point.z))),
        ("max_x", opt_real(max.map(|point| point.x))),
        ("max_y", opt_real(max.map(|point| point.y))),
        ("max_z", opt_real(max.map(|point| point.z))),
    ])]
}

fn sql_tables() -> Vec<Row> {
    catalog::TABLES
        .iter()
        .map(|table| {
            row(vec![
                ("name", text(table.name)),
                ("domain", text(table.domain)),
                (
                    "writable",
                    boolean(table.writability == catalog::Writability::InsertUpdateDelete),
                ),
                ("columns", int(table.columns.len() as i64)),
            ])
        })
        .collect()
}

fn sql_columns() -> Vec<Row> {
    let mut rows = Vec::new();
    for table in catalog::TABLES {
        for (index, column) in table.columns.iter().enumerate() {
            rows.push(row(vec![
                ("table_name", text(table.name)),
                ("column", text(column.name)),
                ("type", text(column.ty.wire())),
                ("nullable", boolean(column.nullable)),
                ("update", boolean(column.update)),
                ("insert", boolean(column.insert)),
                ("generated", boolean(column.generated)),
                ("primary_key", boolean(index == table.primary_key)),
            ]));
        }
    }
    rows
}
