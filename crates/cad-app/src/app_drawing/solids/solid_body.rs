#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the committed [`Body3d`] from the modeler's exact B-rep.
///
/// The display cache is the shared tessellator's output; a body whose facets are
/// missing or empty is refused (`solid.tessellation_failed`) instead of being
/// committed as a `Solid` with an empty display — `cad-db` would accept that and
/// the representer would then draw nothing.
///
/// `tessellator` is the carrier's injected display mesher (P2.1c part 1), or
/// `None` for the neutral path. The seam is consulted **only** for a body with a
/// NURBS face (see `cad_kernel_adapter::tessellate_exchange_with`), so an
/// analytic-only body's facets are exactly what they were before. Cancellation is
/// checked by the callers before this bounded display step; the neutral path is
/// not mid-cancellable, so the seam is handed a `false` probe rather than a token
/// that could silently stop the fallback.
pub(crate) fn solid_body(
    brep: BrepData,
    tessellator: Option<&dyn cad_kernel_adapter::SolidTessellator>,
) -> CadResult<Body3d> {
    // The **shared** shape-relative rule (`1e-3 x bbox diagonal`): the same
    // policy the importer uses, so a created body's facet density does not
    // depend on the drawing unit, and a huge primitive asks for a chord budget
    // in proportion to its own size instead of an absolute 0.01 constant (which
    // used to turn a radius-500 sphere into a budget refusal and could make the
    // tessellator materialise a 100M-triangle mesh before it was rejected).
    let (tolerance, _diagonal) = cad_kernel_adapter::shape_relative_tolerance(&brep);
    let outcome = cad_kernel_adapter::tessellate_exchange_with(
        &SolidExchange::Brep(brep.clone()),
        tolerance,
        TessellationBudget::default(),
        tessellator,
        &|| false,
    );
    let usable = outcome.is_success() && outcome.mesh().is_some_and(|mesh| !mesh.is_empty());
    if !usable {
        return Err(CadError::Unsupported(format!(
            "solid.tessellation_failed: {}",
            tessellation_failure(&outcome)
        )));
    }
    let geometry = outcome.mesh().ok_or_else(|| {
        CadError::Unsupported("solid.tessellation_failed: no facet set".to_string())
    })?;
    // The completeness follows the achieved precision: a planar body is exact
    // (Analytic); a curved one is drawn as facets at the tolerance above and
    // says so, with the same sentence the import path uses.
    let completeness = match &geometry.precision {
        Precision::Analytic => Completeness::Complete,
        Precision::Approximate { .. } | Precision::Unknown => {
            Completeness::Partial(vec![cad_kernel_adapter::discrete_mesh_reason(
                tolerance.linear_deflection,
            )])
        }
    };
    Ok(Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(brep)),
        display: BodyDisplay {
            mesh: geometry.mesh.clone(),
            edges: geometry.edges.clone(),
            tolerance: Some(tolerance.linear_deflection),
            precision: geometry.precision.clone(),
            completeness,
        },
    })
}
/// Why a tessellation attempt produced no usable display mesh.
///
/// `TessellationOutcome::Unsupported` carries **no diagnostics** (it has a
/// structured `reason` instead), so reporting "kernel failed" for it would
/// lose the only actionable information; each arm reports what it actually has.
pub(crate) fn tessellation_failure(outcome: &TessellationOutcome) -> String {
    match outcome {
        TessellationOutcome::Unsupported { reason } => {
            format!("{}: {}", reason.code, reason.detail)
        }
        TessellationOutcome::Success { .. } | TessellationOutcome::Partial { .. } => outcome
            .diagnostics()
            .first()
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .unwrap_or_else(|| "no facet set".to_string()),
        TessellationOutcome::Failed { diagnostics } => diagnostics
            .first()
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .unwrap_or_else(|| "no diagnostic".to_string()),
    }
}
/// The kernel failure text: the diagnostic's **message alone**.
///
/// The outer `solid.kernel_failed:` prefix already names the situation, so
/// repeating a diagnostic whose own code is `solid.kernel_failed` would read
/// `solid.kernel_failed: solid.kernel_failed: …`.
pub(crate) fn kernel_failure_message(diagnostics: &[Diagnostic]) -> String {
    diagnostics
        .first()
        .map(|diagnostic| diagnostic.message.clone())
        .unwrap_or_else(|| "the kernel produced no body".to_string())
}
