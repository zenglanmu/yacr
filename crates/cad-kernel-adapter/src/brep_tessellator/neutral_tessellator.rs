#![allow(unused_imports, unused_macros)]
use super::*;

/// The real, acadrust-free tessellator for a neutral [`BrepData`] payload.
///
/// It evaluates the documented subset (planar faces with holes, full spheres,
/// full tori and full cylindrical strips) and reports everything else as a
/// missing face. It deliberately does **not** parse SAT/SAB bytes: only the
/// importer may do that. A raw `Sat`/`Sab` payload therefore stays
/// `Unsupported(kernel.no_acis_kernel)` even here.
#[derive(Debug, Default, Clone, Copy)]
pub struct BrepTessellator;
impl BrepTessellator {
    pub(crate) fn failed(code: &str, message: String) -> TessellationOutcome {
        TessellationOutcome::Failed {
            diagnostics: vec![Diagnostic {
                code: code.to_string(),
                object: None,
                message,
            }],
        }
    }

    pub(crate) fn unsupported(
        exchange: ExchangeKind,
        code: &str,
        detail: String,
    ) -> TessellationOutcome {
        TessellationOutcome::Unsupported {
            reason: UnsupportedReason {
                code: code.to_string(),
                exchange,
                detail,
            },
        }
    }
}
/// Tessellate a raw exchange payload outside the database object lifecycle.
///
/// Import-time callers have no [`ObjectId`] or task stamp yet: the importer
/// lifts SAT/SAB into a neutral [`BrepData`] and needs the facet set before it
/// inserts the entity. This is the same evaluation path as
/// [`BrepTessellator::tessellate`] (tolerance/budget validation, empty-payload
/// refusal, budget enforcement), without inventing a handle or a stamp.
pub fn tessellate_exchange(
    exchange: &SolidExchange,
    tolerance: TessellationTolerance,
    budget: TessellationBudget,
) -> TessellationOutcome {
    tessellate_exchange_with(exchange, tolerance, budget, None, &|| false)
}
/// The neutral evaluation path of [`tessellate_exchange`], unchanged: what the
/// seam falls back to when it does not delegate.
pub(crate) fn tessellate_exchange_neutral(
    exchange: &SolidExchange,
    tolerance: TessellationTolerance,
    budget: TessellationBudget,
) -> TessellationOutcome {
    if let Err(error) = tolerance.validate().and_then(|_| budget.validate()) {
        return BrepTessellator::failed(error.code, error.message);
    }
    if exchange.is_empty() {
        return BrepTessellator::failed(
            codes::KERNEL_EMPTY_GEOMETRY,
            format!("{} payload carried no geometry", exchange.type_key()),
        );
    }
    match exchange {
        SolidExchange::Brep(brep) => tessellate_brep(tolerance, budget, brep),
        SolidExchange::Sat(_) | SolidExchange::Sab(_) => BrepTessellator::unsupported(
            exchange.kind(),
            codes::KERNEL_NO_ACIS_KERNEL,
            "raw SAT/SAB bytes are lifted by the importer, not by this tessellator".into(),
        ),
        SolidExchange::Unsupported { .. } => BrepTessellator::unsupported(
            ExchangeKind::Unsupported,
            codes::KERNEL_UNSUPPORTED_EXCHANGE,
            format!(
                "no decoder registered for exchange type '{}'",
                exchange.type_key()
            ),
        ),
    }
}
/// Tessellate an exchange payload through an **optional** kernel tessellator,
/// falling back to the neutral B-rep mesher.
///
/// The seam is only consulted for a payload the neutral mesher provably cannot
/// draw completely: a `SolidExchange::Brep` with **at least one**
/// [`BrepSurface::Nurbs`] face. Every other body keeps exactly the neutral path
/// (and its `Analytic` precision) **when that path succeeds**, so analytic-only
/// display does not churn when a carrier injects a mesher. The one exception is a
/// neutral **failure** (a trimmed cylinder band such as a fillet's round face,
/// which the neutral mesher cannot draw): it delegates to the seam, which can
/// plan the same analytic face from its exact `(u, v)` form.
///
/// The request handed to the seam carries a deliberately synthetic identity —
/// [`GeometryHandle::Resolved`]`(ObjectId(0))` and
/// `TaskStamp::new(DocumentId(0), 0)`. This entry point is used outside the
/// database object lifecycle (import-time and command-time callers that have no
/// object id yet), and the stamp is only the seam's **result tag**: the caller of
/// this function discards it. Nothing may treat it as an object's identity.
///
/// When the seam returns usable facets (`Success` or `Partial`, non-empty) its
/// outcome is returned. When it cannot produce any (`Unsupported`, `Failed`,
/// empty, or an `Err`), the neutral outcome is returned and **the seam's refusal
/// stays visible**: its diagnostics are prepended to it, or its detail is folded
/// into the neutral `Unsupported` reason. A neutral `Partial` stays `Partial`.
pub fn tessellate_exchange_with(
    exchange: &SolidExchange,
    tolerance: TessellationTolerance,
    budget: TessellationBudget,
    tessellator: Option<&dyn SolidTessellator>,
    cancelled: &dyn Fn() -> bool,
) -> TessellationOutcome {
    let neutral = || tessellate_exchange_neutral(exchange, tolerance, budget);
    let Some(tessellator) = tessellator else {
        return neutral();
    };
    // Delegation rule (deliberate): a NURBS-bearing body always delegates. A body
    // of analytic faces keeps the neutral mesher **when that mesher can draw it**
    // (its curved arms are exact enough that a change of mesh would be churn, not
    // an improvement). A neutral failure is the one exception: a trimmed cylinder
    // band (a fillet's round face) has no two-circular-boundary form, so the
    // neutral mesher reports a missing face; the kernel mesher can plan the same
    // analytic face from its exact `(u, v)` form. Delegating only that failure
    // widens what is drawable without changing any mesh that already worked.
    let SolidExchange::Brep(brep) = exchange else {
        return neutral();
    };
    let has_nurbs = brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .any(|face| face_is_nurbs(&face.surface));
    let mut neutral_attempt = None;
    if !has_nurbs {
        let outcome = neutral();
        let usable = outcome.is_success() && outcome.mesh().is_some_and(|mesh| !mesh.is_empty());
        if usable {
            return outcome;
        }
        neutral_attempt = Some(outcome);
    }

    let request = TessellationRequest {
        geometry: GeometryHandle::Resolved(ObjectId(0)),
        exchange: exchange.clone(),
        tolerance,
        budget,
        stamp: TaskStamp::new(DocumentId(0), 0),
    };
    let refusal = match tessellator.tessellate(&request, cancelled) {
        Ok(result) => result.outcome,
        // The seam has no outcome to keep, so its error becomes one. A cancel is
        // its own code; the neutral path below still runs (it is not
        // cancellable), so the caller keeps a display and sees the refusal.
        Err(CadError::Cancelled) => TessellationOutcome::Failed {
            diagnostics: vec![Diagnostic {
                code: codes::KERNEL_CANCELLED.to_string(),
                object: None,
                message: "the solid tessellator reported the request as cancelled".into(),
            }],
        },
        Err(error) => TessellationOutcome::Failed {
            diagnostics: vec![Diagnostic {
                code: codes::SOLID_FAILED.to_string(),
                object: None,
                message: error.to_string(),
            }],
        },
    };
    if refusal.mesh().is_some_and(|mesh| !mesh.is_empty()) {
        return refusal;
    }
    with_refusal(neutral_attempt.unwrap_or_else(neutral), &refusal)
}
/// `BrepSurface::Nurbs` by name, with every other family listed explicitly: a new
/// variant has to be classified here rather than silently treated as analytic
/// (and therefore as "do not delegate").
pub(crate) fn face_is_nurbs(surface: &BrepSurface) -> bool {
    match surface {
        BrepSurface::Nurbs { .. } => true,
        BrepSurface::Plane { .. }
        | BrepSurface::Sphere { .. }
        | BrepSurface::Torus { .. }
        | BrepSurface::Cylinder { .. }
        | BrepSurface::Cone { .. }
        | BrepSurface::Unsupported { .. } => false,
    }
}
/// The neutral outcome, with the seam's refusal kept visible on it.
pub(crate) fn with_refusal(
    neutral: TessellationOutcome,
    refusal: &TessellationOutcome,
) -> TessellationOutcome {
    let mut diagnostics = refusal_diagnostics(refusal);
    match neutral {
        TessellationOutcome::Success {
            geometry,
            diagnostics: mut neutral_diagnostics,
        } => {
            diagnostics.append(&mut neutral_diagnostics);
            TessellationOutcome::Success {
                geometry,
                diagnostics,
            }
        }
        TessellationOutcome::Partial {
            geometry,
            degradation,
            diagnostics: mut neutral_diagnostics,
        } => {
            diagnostics.append(&mut neutral_diagnostics);
            TessellationOutcome::Partial {
                geometry,
                degradation,
                diagnostics,
            }
        }
        TessellationOutcome::Failed {
            diagnostics: mut neutral_diagnostics,
        } => {
            diagnostics.append(&mut neutral_diagnostics);
            TessellationOutcome::Failed { diagnostics }
        }
        // `Unsupported` carries no diagnostics list, so the seam's detail is
        // folded into its reason instead of dropped.
        TessellationOutcome::Unsupported { reason } => TessellationOutcome::Unsupported {
            reason: UnsupportedReason {
                code: reason.code,
                exchange: reason.exchange,
                detail: format!("{}; {}", refusal_detail(refusal), reason.detail),
            },
        },
    }
}
/// The diagnostics a refused seam outcome stands for.
pub(crate) fn refusal_diagnostics(refusal: &TessellationOutcome) -> Vec<Diagnostic> {
    match refusal {
        TessellationOutcome::Failed { diagnostics } => diagnostics.clone(),
        TessellationOutcome::Unsupported { reason } => vec![Diagnostic {
            code: reason.code.clone(),
            object: None,
            message: format!(
                "the solid tessellator cannot evaluate this body: {}",
                reason.detail
            ),
        }],
        // A non-empty success/partial is returned as it is, so these cannot reach
        // here; an empty one has nothing to say.
        TessellationOutcome::Success { .. } | TessellationOutcome::Partial { .. } => Vec::new(),
    }
}
/// One line naming what the seam refused, for an `Unsupported` reason's detail.
pub(crate) fn refusal_detail(refusal: &TessellationOutcome) -> String {
    match refusal {
        TessellationOutcome::Unsupported { reason } => {
            format!("{}: {}", reason.code, reason.detail)
        }
        TessellationOutcome::Failed { diagnostics } => {
            match (diagnostics.first(), diagnostics.len()) {
                (Some(first), count) => {
                    format!("{}: {} (+{} more)", first.code, first.message, count - 1)
                }
                (None, _) => "the solid tessellator produced no usable facet set".into(),
            }
        }
        TessellationOutcome::Success { .. } | TessellationOutcome::Partial { .. } => {
            "the solid tessellator produced no usable facet set".into()
        }
    }
}
impl SolidTessellator for BrepTessellator {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "yacr.kernel.brep".into(),
            version: 1,
            priority: 1,
            entity_types: vec![
                "3DSOLID".into(),
                "BODY".into(),
                "REGION".into(),
                "SURFACE".into(),
            ],
            // Deliberately no `nurbs-*` entry: a NURBS face is carried by the
            // neutral model (P2.1b part 1) but this tessellator has no mesh for
            // one (`solidcore-tess`, phase P2.1c), so nothing here may claim it.
            // This list is what is supported, not what may arrive.
            capabilities: vec![
                "planar-faces".into(),
                "planar-faces-with-holes".into(),
                "spherical-faces".into(),
                "toroidal-faces".into(),
                "cylindrical-faces".into(),
                "conical-faces".into(),
            ],
        }
    }

    fn tessellate(
        &self,
        request: &TessellationRequest,
        cancelled: &dyn Fn() -> bool,
    ) -> CadResult<TessellationResult> {
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        request
            .validate()
            .map_err(|e| CadError::InvalidInput(e.to_string()))?;

        if let GeometryHandle::Missing { key } = &request.geometry {
            return Ok(TessellationResult {
                stamp: request.stamp.clone(),
                outcome: Self::failed(
                    codes::KERNEL_MISSING_HANDLE,
                    format!("geometry handle '{key}' could not be resolved"),
                ),
            });
        }

        Ok(TessellationResult {
            stamp: request.stamp.clone(),
            outcome: tessellate_exchange(&request.exchange, request.tolerance, request.budget),
        })
    }
}
