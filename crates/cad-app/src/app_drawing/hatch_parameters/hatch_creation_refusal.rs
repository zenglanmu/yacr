#![allow(unused_imports, unused_macros)]
use super::*;

/// Relabel a creation-path rejection with the command context (the reason itself
/// is the domain's, e.g. "self-intersecting").
pub(crate) fn hatch_creation_refusal(error: CadError) -> CadError {
    match error {
        CadError::InvalidInput(reason) => {
            CadError::InvalidInput(format!("HATCH boundary rejected: {reason}"))
        }
        other => other,
    }
}

/// The `HPGAPTOL` success diagnostic: how many open endpoint gaps were bridged
/// and the tolerance that did it.
///
/// Emitted only when at least one gap was bridged; `HPGAPTOL 0` (or a chain
/// that already closed) keeps the exact pre-gap diagnostic set.
pub(crate) fn gap_bridged_diagnostic(
    command: &str,
    object: ObjectId,
    gaps: usize,
    tolerance: f64,
) -> Diagnostic {
    Diagnostic {
        object: Some(object),
        code: "hatch.gap_bridged".into(),
        message: format!(
            "{command} gap tolerance: {gaps} open endpoint gap(s) were bridged by straight \
             segments between the free endpoints (nearest-gap greedy matching, each endpoint \
             used once) under HPGAPTOL {} world units; the source entities are unchanged and a \
             bridge segment is not an association source",
            SessionState::format_hpgap_tol(tolerance)
        ),
    }
}
/// Re-label a **shared pattern-resolution** refusal for the HATCH command.
///
/// `HATCH PATTERN`/`HATCH PATTERNFILE` and `HATCHEDIT` resolve through the same
/// functions, so the codes they build are written for the edit command
/// (`hatchedit.unknown_pattern`, `hatchedit.pattern_file_*`). The typed line
/// belongs to HATCH, so the prefix and the command name are rewritten — the
/// message keeps the searched sources and the parser's own detail verbatim.
pub(crate) fn hatch_pattern_refusal(error: CadError) -> CadError {
    let relabel = |message: String| {
        message
            .replace("HATCHEDIT", "HATCH")
            .replace("hatchedit.", "hatch.")
    };
    match error {
        CadError::InvalidInput(message) => CadError::InvalidInput(relabel(message)),
        CadError::Unsupported(message) => CadError::Unsupported(relabel(message)),
        other => other,
    }
}
/// The explicit summary diagnostic (locale-neutral, like the ARRAY commands).
///
/// `typed_pattern` is the command-line selection: `Some(choice)` echoes the
/// library name and the recorded DXF pattern type instead of naming the session
/// fill (which did not decide this creation).
pub(crate) fn hatch_diagnostic(
    object: ObjectId,
    loop_count: usize,
    stitched_edges: usize,
    style: HatchStyle,
    parameters: &HatchParameters,
    typed_pattern: Option<&PatternChoice>,
    assoc_recorded: bool,
) -> Diagnostic {
    let fill = if let Some(choice) = typed_pattern {
        let source = if choice.pattern_type() == HatchPatternType::Custom {
            "custom"
        } else {
            "predefined"
        };
        format!(
            "{source} pattern {} (scale {}, angle {} deg, double {})",
            choice.definition().name(),
            parameters.spacing,
            parameters.angle_degrees,
            parameters.double
        )
    } else if parameters.is_gradient() {
        // The command already validated the gradient in `fill()`; the name and
        // colours are echoed so the summary says which ramp was written instead
        // of naming a pattern that does not exist.
        format!(
            "gradient {} (angle {} deg, ACI {} -> {}, stops 0/1)",
            parameters.gradient_name().unwrap_or("<unresolved>"),
            parameters.gradient_angle_degrees,
            parameters.gradient_color_a,
            parameters.gradient_color_b
        )
    } else if parameters.pattern_type == HATCH_PATTERN_TYPE_SOLID {
        "solid".to_string()
    } else if parameters.pattern_type == HATCH_PATTERN_TYPE_PREDEFINED {
        // The command already resolved the index successfully in `fill()`; the
        // name is repeated here so the echo names the pattern instead of
        // claiming a user-defined one.
        let name = parameters
            .predefined()
            .map(|definition| definition.name())
            .unwrap_or("<unresolved>");
        format!(
            "predefined pattern {name} (scale {}, angle {} deg, double {})",
            parameters.spacing, parameters.angle_degrees, parameters.double
        )
    } else {
        format!(
            "user-defined pattern (spacing {}, angle {} deg, double {})",
            parameters.spacing, parameters.angle_degrees, parameters.double
        )
    };
    let assoc_note = if assoc_recorded {
        "boundary association recorded as a record only, boundary edits do not update the hatch \
         automatically"
    } else {
        "HPASSOC is 0: no boundary association was recorded (the source entities are retained), \
         boundary edits do not update the hatch automatically"
    };
    Diagnostic {
        object: Some(object),
        code: "drawing.hatch".into(),
        message: format!(
            "{}: one entity with {loop_count} boundary loop(s) inserted (style {style:?}, \
             {fill}; {}{assoc_note})",
            if parameters.force_gradient {
                "GRADIENT"
            } else {
                "HATCH"
            },
            stitching_summary(stitched_edges)
        ),
    }
}
/// The stitching half of the summary: which edges were chained, that arcs stay
/// exact bulges and the tolerance that closed the chain.
pub(crate) fn stitching_summary(edges: usize) -> String {
    if edges == 0 {
        return String::new();
    }
    format!(
        "{edges} LINE/ARC edge(s) stitched into loops at the absolute tolerance \
         {STITCH_TOLERANCE:e} world units, arcs kept as exact bulge segments (never sampled); "
    )
}
