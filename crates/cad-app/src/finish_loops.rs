
fn finish_loops(
    mut loops: Vec<(Vec<Point3>, bool)>,
    edges: &mut Vec<ProfileEdge>,
) -> CadResult<Vec<(Vec<Point3>, bool)>> {
    for component in edge_components(edges.as_slice()) {
        loops.push(ring_from_edges(&component)?);
    }
    if loops.len() < 2 {
        return Err(invalid(
            "loft.profile_count",
            format!(
                "LOFT needs at least two closed profiles, got {}",
                loops.len()
            ),
        ));
    }
    Ok(loops)
}

impl Application {
    /// `LOFT`: linear loft between the selected closed planar profiles.
    pub(crate) fn loft_selected_profiles(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        // `ProfileRefs` is the bare zero-point tool (open loft); `Loft(closed)`
        // is the typed line and reads the current selection from the session.
        let selected;
        let (refs, closed): (&[SelectionRef], bool) = match &command.payload {
            CommandPayload::ProfileRefs(refs) => (refs.as_slice(), false),
            CommandPayload::Loft(closed) => {
                selected = session.selection.refs().to_vec();
                (selected.as_slice(), *closed)
            }
            _ => {
                return Err(invalid(
                    "loft.requires_payload",
                    "LOFT takes the host-built ProfileRefs payload; it is started by its \
                     pre-selection tool",
                ))
            }
        };
        let drawing = self.drawing(command.document)?.clone();
        let loops = loops_from_refs(&drawing, command.document, refs)?;
        let crate::app_loft_geom::LoftGeometry {
            brep,
            mesh,
            split_sides,
            skewed,
            sampled,
            vertex_count,
            section_count,
        } = crate::app_loft_geom::loft_geometry(loops, closed)?;
        let body = Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        };
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            SOLID_TYPE_KEY,
            "loft profiles",
        )?;
        if let Some(object) = outcome.objects.first() {
            let inputs: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
            crate::feature_history::record_loft(
                &mut session.feature_history,
                cad_domain::EntityId(object.0),
                inputs,
                closed,
            );
        }
        if sampled {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "loft.approx_section".into(),
                message: "LOFT: a curved section was sampled into a polygonal ring; the result is \
                          a polygonal approximation of that section"
                    .into(),
            });
        }
        if skewed {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "loft.skewed_sections".into(),
                message: "LOFT: the profile planes are not parallel; the skewed side bands are \
                          joined between the sections and may be triangulated"
                    .into(),
            });
        }
        if split_sides {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "loft.approx_side".into(),
                message: "LOFT: a non-planar side quad was split into two planar triangles; the \
                          affected side band is a faceted approximation"
                    .into(),
            });
        }
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "loft.applied".into(),
            message: format!(
                "LOFT: joined {section_count} {plane} {vertex_count}-vertex profiles into a \
                 closed solid{}{closed_note}",
                match (sampled, split_sides, skewed) {
                    (true, true, _) => {
                        " (polygonal approximation; non-planar side quads split into triangles)"
                    }
                    (true, false, _) => " (polygonal approximation of the sampled section)",
                    (false, true, true) => {
                        " (skewed sections; non-planar side quads split into triangles)"
                    }
                    (false, true, false) => " (non-planar side quads split into triangles)",
                    (false, false, true) => " (skewed sections)",
                    (false, false, false) => "",
                },
                plane = if skewed { "skewed" } else { "parallel" },
                closed_note = if closed {
                    "; the last section is joined back to the first with no end caps"
                } else {
                    ""
                },
            ),
        });
        Ok(outcome)
    }
}
