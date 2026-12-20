//! HATCH boundary and fill conversion (ADR 0018 B).
//!
//! Submodule of [`crate::entity`].

use super::*;

impl<'a> ImporterBuilder<'a> {
    /// Convert a HATCH into a first-class [`SemanticGeometry::Hatch`] and record
    /// the pattern-row provenance diagnostic.
    ///
    /// A predefined (`76=1`) pattern whose file carries no definition rows is
    /// imported with the built-in transcribed table's rows (ADR U-1). Those rows
    /// are **ours, not vendor-verified**, so that substitution is reported as
    /// [`HATCH_PATTERN_TABLE_CODE`] — the drawing must not look like it was
    /// drawn from the file's own definition. The diagnostic is recorded once per
    /// import (same `reported_reasons` fold as the mesh reasons), and only when
    /// the rows were actually used: a solid or gradient fill draws no pattern
    /// rows, so it gets no provenance claim.
    pub(crate) fn hatch_semantics(&mut self, h: &Hatch) -> (SemanticGeometry, Completeness) {
        let (out_geometry, completeness, assoc_handles) = Self::hatch_geometry_with_assoc(h);
        if h.is_associative {
            if assoc_handles.is_empty() {
                if self
                    .reported_reasons
                    .insert("import.hatch_assoc_no_handles".to_string())
                {
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.hatch_assoc_no_handles".into(),
                        message: "one or more HATCH records set the associative flag (group 71) \
                                  but carry no boundary handles (group 97/330); those hatches \
                                  import as non-associative because no source entity can be bound"
                            .into(),
                    });
                }
            } else {
                self.hatch_assoc_pending
                    .push((h.common.handle.value(), assoc_handles));
            }
        }
        let out = (out_geometry, completeness);
        self.report_boundary_gap(&out);
        let (SemanticGeometry::Hatch(hatch), _) = &out else {
            return out;
        };
        if !matches!(hatch.fill(), HatchFill::Pattern(_)) {
            return out;
        }
        let PatternRowSource::Table(table) = pattern_row_source(h) else {
            return out;
        };
        if self
            .reported_reasons
            .insert(format!("{HATCH_PATTERN_TABLE_CODE}:{}", table.name))
        {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: HATCH_PATTERN_TABLE_CODE.into(),
                message: format!(
                    "HATCH pattern '{}' has no line definition rows in the file; the rows come \
                     from the built-in transcribed table for '{}' (our transcription, ADR U-1, \
                     not vendor-verified)",
                    h.pattern.name, table.name
                ),
            });
        }
        out
    }

    /// Record the drawing-level diagnostic for a HATCH boundary chain that does
    /// not join (ADR 0018 §B.7).
    ///
    /// Once per import, like the pattern-table provenance: a drawing whose
    /// boundary edges miss each other must not look like a file whose boundary
    /// was read consistently. The measured gap stays in that hatch's `Partial`
    /// reasons, where `scan` reports it.
    fn report_boundary_gap(&mut self, out: &(SemanticGeometry, Completeness)) {
        let Completeness::Partial(reasons) = &out.1 else {
            return;
        };
        if !reasons
            .iter()
            .any(|reason| reason.starts_with(ARC_READING_REASON))
        {
            return;
        }
        if self
            .reported_reasons
            .insert(HATCH_BOUNDARY_GAP_CODE.to_string())
        {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: HATCH_BOUNDARY_GAP_CODE.into(),
                message: "one or more HATCH boundary chains do not join end to end (a junction \
                          misses by more than a tenth of the path's own extent); the boundary is \
                          sampled exactly as its stored edges read and the fill may cover a \
                          different region than the authoring application's (ADR 0018 §B.7)"
                    .to_string(),
            });
        }
    }

    /// Convert a HATCH into a first-class [`SemanticGeometry::Hatch`].
    ///
    /// The display (boundary polylines plus the style-filtered fill, pattern or
    /// gradient) is derived by [`HatchGeometry::from_import`]; a fill that
    /// cannot be generated is reported as `Partial` with the boundaries still
    /// present, never faked and never rejected (ADR B6).
    #[cfg(test)]
    pub(crate) fn hatch_geometry(h: &Hatch) -> (SemanticGeometry, Completeness) {
        let (out, completeness, _) = Self::hatch_geometry_with_assoc(h);
        (out, completeness)
    }

    /// Convert a HATCH and return the per-loop source boundary handles the
    /// post-pass resolves after every entity has an imported id.
    ///
    /// Only a path that produced a stored loop is recorded, keyed by that
    /// loop's domain index; the raw source handles are preserved verbatim (a
    /// handle whose entity is never imported is reported by the post-pass, not
    /// guessed away).
    pub(crate) fn hatch_geometry_with_assoc(
        h: &Hatch,
    ) -> (SemanticGeometry, Completeness, Vec<(usize, Vec<u64>)>) {
        let plane = HatchPlane::new(p3(h.normal), h.elevation);
        let params = TessellationParams {
            tolerance: hatch_tolerance(h),
            ..TessellationParams::default()
        };
        let mut loops: Vec<HatchLoop> = Vec::new();
        let mut path_loops: Vec<Option<usize>> = Vec::with_capacity(h.paths.len());
        let mut join = BoundaryJoinReport::default();
        for path in &h.paths {
            let mut points: Vec<[f64; 2]> = Vec::new();
            let report = sample_boundary_path(&path.edges, &mut points, &params);
            if report.broken {
                join.broken = true;
            }
            join.max_gap = join.max_gap.max(report.max_gap);
            join.extent = join.extent.max(report.extent);
            dedup_loop(&mut points);
            if points.len() < 3 {
                path_loops.push(None);
                continue;
            }
            // The edges above are sampled into the loop, so the stored bulges are
            // zero; the analytic source edges are kept separately for export.
            let bulges = vec![0.0; points.len()];
            path_loops.push(Some(loops.len()));
            loops.push(HatchLoop {
                points,
                bulges,
                flags: HatchLoopFlags(path.flags.bits()),
                source_edges: import_source_edges(path),
            });
        }
        if loops.is_empty() {
            return (
                SemanticGeometry::Opaque {
                    type_key: "AcDbHatch".into(),
                    version: 1,
                    payload: Vec::new(),
                },
                Completeness::Partial(vec!["hatch has no usable boundary".into()]),
                Vec::new(),
            );
        }
        let assoc_handles: Vec<(usize, Vec<u64>)> = if h.is_associative {
            path_loops
                .iter()
                .enumerate()
                .filter_map(|(path_index, loop_index)| {
                    let loop_index = (*loop_index)?;
                    let handles = &h.paths[path_index].boundary_handles;
                    if handles.is_empty() {
                        return None;
                    }
                    Some((
                        loop_index,
                        handles
                            .iter()
                            .map(|handle| handle.value())
                            .collect::<Vec<_>>(),
                    ))
                })
                .collect()
        } else {
            Vec::new()
        };
        let solid = h.is_solid || h.pattern.name.eq_ignore_ascii_case("SOLID");
        // A gradient is checked before the solid flag: a gradient HATCH is
        // stored as a "solid" hatch with gradient metadata, so testing `solid`
        // first would silently draw it as a single flat colour.
        let fill = match import_gradient(h) {
            Some(gradient) => HatchFill::Gradient(gradient),
            None if solid => HatchFill::Solid,
            None => HatchFill::Pattern(import_pattern(h)),
        };
        let pattern_fill = matches!(fill, HatchFill::Pattern(_));
        let seeds: Vec<[f64; 2]> = h.seed_points.iter().map(|p| [p.x, p.y]).collect();
        // Group 47 is only written for a derived boundary (ADR B3/U-10). The
        // reader always yields an `f64`, so presence is inferred from a non-zero
        // finite value; 0 means "not present".
        let pixel_size = (h.pixel_size.is_finite() && h.pixel_size != 0.0).then_some(h.pixel_size);
        // The pattern origin is not a separate group in the file: the HATCH
        // record carries the phase in each definition row's base point (groups
        // 43/44), which `import_pattern` copies verbatim. So the imported hatch
        // starts at the zero displacement — `from_import`'s default — and the
        // domain's `pattern_origin` measures a later HATCHEDIT ORIGIN move.
        let (geometry, mut reasons) = HatchGeometry::from_import(
            loops,
            plane,
            hatch_style(h.style),
            fill,
            seeds,
            pixel_size,
            hatch_pattern_type(h.pattern_type),
        );
        // A predefined (`76=1`) name outside the implemented table keeps no rows
        // — nothing is fabricated — so the hatch stays `Partial`. The display's
        // generic reason is extended with the pattern name instead of inventing
        // a second vocabulary.
        if pattern_fill {
            if let PatternRowSource::Unresolved(name) = pattern_row_source(h) {
                reasons = name_unresolved_pattern(reasons, name);
            }
        }
        // A boundary chain that does not join end to end (ADR 0018 §B.7): the
        // stored parameters or the file's own vertices are inconsistent. The
        // sampled geometry is kept as read and the measured gap is reported, so a
        // wrong-looking fill is explained instead of silent.
        if join.broken {
            reasons.push(format!(
                "{ARC_READING_REASON}: a boundary junction misses by {:.3} plane units against a \
                 path extent of {:.3}; the sampled edges are kept as read",
                join.max_gap, join.extent
            ));
        }
        let completeness = if reasons.is_empty() {
            Completeness::Complete
        } else {
            Completeness::Partial(reasons)
        };
        (
            SemanticGeometry::Hatch(Box::new(geometry)),
            completeness,
            assoc_handles,
        )
    }
}

/// Stable diagnostic code: a HATCH boundary chain does not join end to end.
///
/// The sampled geometry is kept (ADR B6 — import never rejects a hatch); the
/// measured gap says the file's boundary parameters or vertices disagree, which
/// is what makes a fill look wrong without being silently "corrected".
pub(crate) const HATCH_BOUNDARY_GAP_CODE: &str = "import.hatch_boundary_gap";

/// The per-hatch `Partial` reason for a boundary chain that does not close.
pub(crate) const ARC_READING_REASON: &str = "hatch boundary edges do not join";

/// Stable diagnostic code: the HATCH pattern rows were taken from the built-in
/// transcribed predefined table because the file carried none.
///
/// The rows are our hand transcription (ADR U-1), not vendor-verified, which is
/// why the substitution is reported instead of staying silent.
pub(crate) const HATCH_PATTERN_TABLE_CODE: &str = "import.hatch_pattern_table";

/// The display's reason for a pattern with no line families.
///
/// `cad-domain` owns the wording (`HatchGeometry::build_display`); it is repeated
/// here only so the importer can extend it with the unresolved name instead of
/// adding a second, competing phrase.
const NO_LINE_FAMILIES: &str = "hatch pattern has no line families";

/// Extend [`NO_LINE_FAMILIES`] with the predefined name this build does not
/// implement.
///
/// The hatch still shows its boundaries and no pattern rows are invented; the
/// reason now says *which* name is unimplemented, which the generic phrase did
/// not.
fn name_unresolved_pattern(mut reasons: Vec<String>, name: &str) -> Vec<String> {
    let extended = format!(
        "{NO_LINE_FAMILIES}: predefined pattern '{name}' is not in the implemented pattern table"
    );
    match reasons
        .iter_mut()
        .find(|reason| reason.as_str() == NO_LINE_FAMILIES)
    {
        Some(slot) => *slot = extended,
        None => reasons.push(extended),
    }
    reasons
}
