#![allow(unused_imports, unused_macros)]
use super::*;

/// Completeness reason (a) for a tessellated ACIS entity.
///
/// The exact B-rep is kept, but the **display** is the discrete mesh built at
/// import time; the tolerance is embedded so the report says **which**
/// discretisation was used, not merely that one was used. The sentence itself
/// is shared with command-time body creation
/// ([`cad_kernel_adapter::discrete_mesh_reason`]) so an imported and a created
/// solid never explain their display precision differently.
pub(crate) fn acis_approximation_reason(linear_deflection: f64) -> String {
    cad_kernel_adapter::discrete_mesh_reason(linear_deflection)
}
/// Completeness reason (b) for a tessellated ACIS entity: the source is gone.
pub(crate) const ACIS_SOURCE_NOT_RETAINED_REASON: &str = "the ACIS source is not \
retained: the entity carries tessellated mesh geometry instead of its original \
SAT/SAB bytes, so it cannot be round-tripped as a 3DSOLID";
/// Completeness reason for a RAY/XLINE reduced to a finite segment.
///
/// The segment is a stand-in for an infinite entity: it ends where the drawing
/// (or the guessed default box) ends, so zooming out shows a truncated line.
/// Even with the real drawing extents the source is infinite, so the import is
/// never `Complete` — and a DWG→DXF round-trip that writes a LINE is not exact.
pub(crate) const XLINE_SEGMENT_REASON: &str = "xline/ray display is a finite segment clipped \
     to the drawing extents (base point and unit direction are stored as construct semantics; \
     the infinite line itself is not stored, so the display is not scale invariant)";
/// Completeness reason for a RAY/XLINE clipped to the guessed default box.
///
/// This is the same loss as [`XLINE_SEGMENT_REASON`] plus the fact that the clip
/// extents themselves were guessed because no drawing geometry had been seen.
pub(crate) const XLINE_DEFAULT_BOX_REASON: &str = "ray/xline display clipped to a default \
     1000-unit box (base point and unit direction are stored as construct semantics; no \
     drawing bounds were available for the display segment)";
impl<'a> ImporterBuilder<'a> {
    /// Lift + tessellate one ACIS entity at import time.
    ///
    /// The importer is the only crate above the kernel seam that may parse
    /// SAT/SAB, so this is where the four ACIS entity types become a
    /// [`SemanticGeometry::Body3d`]: the lifted neutral B-rep is kept as the
    /// **exact** geometry and the kernel's facet set plus boundary polylines
    /// become the **display** cache. The display is never promoted to exact and
    /// the original SAT/SAB bytes are still not retained.
    /// A payload the kernel refuses stays [`SemanticGeometry::Opaque`] with the
    /// kernel's own named reason instead of an empty success.
    pub(crate) fn acis_semantics(
        &mut self,
        entity: &EntityType,
        acis: &acadrust::entities::AcisData,
    ) -> (SemanticGeometry, Completeness) {
        use cad_kernel_adapter::{
            tessellate_exchange, SolidExchange, TessellationBudget, TessellationTolerance,
        };

        let exchange = acis_exchange(acis);
        let (tolerance, _diagonal) = match &exchange {
            SolidExchange::Brep(brep) => crate::solid::acis_tolerance(brep),
            // Raw SAT/SAB that acadrust could not parse is refused below; the
            // tolerance is irrelevant to that refusal.
            _ => (TessellationTolerance::default(), 0.0),
        };
        let outcome = tessellate_exchange(&exchange, tolerance, TessellationBudget::default());

        if let Some(geometry) = outcome.mesh() {
            if !geometry.is_empty() {
                return self.acis_body(entity, &exchange, &outcome, geometry, tolerance);
            }
        }

        let reasons = acis_refusal_reasons(&outcome);
        let completeness = self.acis_partial("import.acis_unsupported", reasons);
        let (version, payload) = acis_raw_payload(acis);
        (
            SemanticGeometry::Opaque {
                type_key: entity_class_name(entity),
                version,
                payload,
            },
            completeness,
        )
    }

    /// Build the [`Body3d`] for a payload the kernel could tessellate.
    ///
    /// The exact claim is the neutral B-rep itself, never the facets: the
    /// tessellation is only the derived display cache and keeps its own
    /// precision. When the exchange is raw SAT/SAB (no B-rep to keep) the body
    /// declares [`BodyExact::Unavailable`] with the retained-source reason, and
    /// a `Solid` is demoted to `Unknown` because `cad-db` refuses a solid
    /// without exact geometry. A `BODY` never claims a topology class the source
    /// entity does not prove.
    fn acis_body(
        &mut self,
        entity: &EntityType,
        exchange: &cad_kernel_adapter::SolidExchange,
        outcome: &cad_kernel_adapter::TessellationOutcome,
        geometry: &cad_kernel_adapter::TessellationMesh,
        tolerance: cad_kernel_adapter::TessellationTolerance,
    ) -> (SemanticGeometry, Completeness) {
        let exact = match exchange {
            cad_kernel_adapter::SolidExchange::Brep(brep) if !brep.is_empty() => {
                BodyExact::Exact(Box::new(brep.clone()))
            }
            // Never fabricate a B-rep: the display facets are not exact geometry.
            _ => BodyExact::Unavailable {
                reason: ACIS_SOURCE_NOT_RETAINED_REASON.to_string(),
            },
        };
        let kind = acis_body_class(entity, &exact);
        let mut reasons: Vec<String> = Vec::new();
        if let BodyExact::Unavailable { reason } = &exact {
            reasons.push(reason.clone());
        }
        // A curved body's facets are a discrete approximation at the deflection
        // actually requested; a planar body's facets are analytic.
        if matches!(geometry.precision, Precision::Approximate { .. }) {
            reasons.push(acis_approximation_reason(tolerance.linear_deflection));
        }
        // A partially tessellated body keeps the kernel's degradation reasons
        // (missing faces / open edges / dropped shells), never hides them.
        reasons.extend(
            outcome
                .diagnostics()
                .iter()
                .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message)),
        );
        let completeness = if reasons.is_empty() {
            Completeness::Complete
        } else {
            self.acis_partial("import.acis_tessellated", reasons)
        };

        let display = BodyDisplay {
            mesh: geometry.mesh.clone(),
            edges: geometry.edges.clone(),
            tolerance: Some(tolerance.linear_deflection),
            precision: geometry.precision.clone(),
            completeness: completeness.clone(),
        };
        (
            SemanticGeometry::Body3d(Box::new(Body3d {
                kind,
                exact,
                display,
            })),
            completeness,
        )
    }

    /// Record each named reason once per import and return the entity verdict.
    fn acis_partial(&mut self, code: &str, reasons: Vec<String>) -> Completeness {
        for reason in &reasons {
            if self.reported_reasons.insert(reason.clone()) {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: code.into(),
                    message: reason.clone(),
                });
            }
        }
        Completeness::Partial(reasons)
    }
}
/// The topology class the source ACIS entity class actually proves.
///
/// `3DSOLID` is a closed volumetric body; `REGION` (a planar 2D region) and
/// `SURFACE` are 2D sheets. An `AcDbBody` may be a wire, sheet or solid, so it
/// stays [`BodyKind::Unknown`] rather than guessing a class from the payload.
pub(crate) fn acis_body_kind(entity: &EntityType) -> BodyKind {
    match entity {
        EntityType::Solid3D(_) => BodyKind::Solid,
        EntityType::Region(_) | EntityType::Surface(_) => BodyKind::Sheet,
        _ => BodyKind::Unknown,
    }
}
/// The class a body may claim, given the exact geometry it actually kept.
///
/// A `Solid` claim rests on an exact B-rep (`cad-db` refuses a solid without
/// one), so a solid whose exact geometry is `Unavailable` is demoted to
/// [`BodyKind::Unknown`] — the reason stays on its display verdict. `Sheet` and
/// `Unknown` need no exact geometry to keep the class the source proves.
pub(crate) fn acis_body_class(entity: &EntityType, exact: &BodyExact) -> BodyKind {
    let kind = acis_body_kind(entity);
    if kind == BodyKind::Solid && !matches!(exact, BodyExact::Exact(_)) {
        BodyKind::Unknown
    } else {
        kind
    }
}
/// The kernel's own named reason(s) for refusing an ACIS payload.
pub(crate) fn acis_refusal_reasons(
    outcome: &cad_kernel_adapter::TessellationOutcome,
) -> Vec<String> {
    use cad_kernel_adapter::TessellationOutcome;
    let mut reasons: Vec<String> = match outcome {
        TessellationOutcome::Unsupported { reason } => {
            vec![format!("{}: {}", reason.code, reason.detail)]
        }
        TessellationOutcome::Failed { diagnostics } => diagnostics
            .iter()
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .collect(),
        // `Success`/`Partial` with no mesh is impossible today, but must not be
        // reported as a silent empty success if it ever happens.
        _ => Vec::new(),
    };
    if reasons.is_empty() {
        reasons.push("kernel produced no tessellatable geometry".to_string());
    }
    reasons
}
/// Whether the display pipeline can actually draw this geometry (audit B20).
///
/// Text has no scene batching yet and opaque geometry has no representation, so
/// neither is `Verified`; an INSERT depends on its block contents and is
/// resolved by the caller. A [`Body3d`] draws from its own derived display
/// cache, so whether that is `Verified` depends on its exact geometry (see
/// [`body_display_support`]); only a refused ACIS payload stays `Opaque`.
pub(crate) fn display_support(geometry: &SemanticGeometry) -> (SupportStatus, SupportStatus) {
    match geometry {
        SemanticGeometry::Opaque { .. } => (SupportStatus::Unsupported, SupportStatus::Unsupported),
        // Tessellated ACIS solids (3DSOLID/BODY/REGION/SURFACE) arrive as a body
        // whose display cache is drawable; see `body_display_support`.
        SemanticGeometry::Body3d(body) => body_display_support(body),
        SemanticGeometry::Mesh(_) => (SupportStatus::Verified, SupportStatus::Verified),
        // Text is a supported entity kind whose display is conditional on a
        // host font: the host registers arbitrary `name=path` keys and legacy
        // DXF names such as `txt` omit the `.shx` extension, so availability is
        // a host-resource question, not a missing representation. Whether the
        // font resolves is reported by the representation/text build, not here.
        SemanticGeometry::Text { .. } => (SupportStatus::Unverified, SupportStatus::Unverified),
        // An ATTDEF is text-like: its definition draws its own default at model
        // space, and the reference path draws the per-INSERT values. Glyph
        // availability is a host-font question, so it is never `Verified` here.
        SemanticGeometry::AttributeDefinition(_) => {
            (SupportStatus::Unverified, SupportStatus::Unverified)
        }
        SemanticGeometry::Insert { .. } => (SupportStatus::Unverified, SupportStatus::Unverified),
        SemanticGeometry::Compound(children) => {
            let mut render = SupportStatus::Verified;
            let mut pick = SupportStatus::Verified;
            for child in children {
                let (r, p) = display_support(child);
                render = weaker(render, r);
                pick = weaker(pick, p);
            }
            (render, pick)
        }
        // A dimension inherits the weakest status of its display children, so a
        // dimension with a `Text` child is `Unverified` (not the false
        // `Verified` the wildcard arm would give it; ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => {
            let mut render = SupportStatus::Verified;
            let mut pick = SupportStatus::Verified;
            for child in dimension.display() {
                let (r, p) = display_support(child);
                render = weaker(render, r);
                pick = weaker(pick, p);
            }
            (render, pick)
        }
        // A hatch mirrors the compound recursion, and additionally refuses to
        // claim `Verified` when its display lost the fill/pattern (boundary-only
        // because the fill failed, the gradient kind is unsupported or a pattern
        // had no families). The wildcard arm used to report every hatch as
        // `Verified` (ADR 0018 E).
        SemanticGeometry::Hatch(hatch) => {
            let mut render = SupportStatus::Verified;
            let mut pick = SupportStatus::Verified;
            for child in hatch.display() {
                let (r, p) = display_support(child);
                render = weaker(render, r);
                pick = weaker(pick, p);
            }
            if !hatch_display_is_complete(hatch) {
                render = weaker(render, SupportStatus::Partial);
                pick = weaker(pick, SupportStatus::Partial);
            }
            (render, pick)
        }
        // A multileader inherits the weakest status of its display children, so
        // one with a `Text` child is `Unverified` rather than the false
        // `Verified` the wildcard arm would give it (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => {
            let mut render = SupportStatus::Verified;
            let mut pick = SupportStatus::Verified;
            for child in multileader.display() {
                let (r, p) = display_support(child);
                render = weaker(render, r);
                pick = weaker(pick, p);
            }
            (render, pick)
        }
        // A table inherits the weakest status of its display children, so a
        // table with cell text is `Unverified` rather than the false `Verified`
        // the wildcard arm would give it.
        SemanticGeometry::Table(table) => {
            let mut render = SupportStatus::Verified;
            let mut pick = SupportStatus::Verified;
            for child in table.display() {
                let (r, p) = display_support(child);
                render = weaker(render, r);
                pick = weaker(pick, p);
            }
            (render, pick)
        }
        _ => (SupportStatus::Verified, SupportStatus::Verified),
    }
}
/// Whether a [`Body3d`]'s derived display cache is drawable, honestly.
///
/// The display cache is a facet mesh plus boundary polylines, so it draws when
/// it has either. It is `Verified` only while the exact B-rep it was derived
/// from is retained; a body whose exact geometry is `Unavailable` is a
/// tessellated-only approximation and reports `Partial` instead of claiming
/// exactness it does not have (audit B20).
pub(crate) fn body_display_support(body: &Body3d) -> (SupportStatus, SupportStatus) {
    let drawable = !body.display.mesh.triangles.is_empty()
        || body
            .display
            .edges
            .iter()
            .any(|polyline| polyline.len() >= 2);
    if !drawable {
        return (SupportStatus::Unsupported, SupportStatus::Unsupported);
    }
    if body.is_exact() {
        (SupportStatus::Verified, SupportStatus::Verified)
    } else {
        (SupportStatus::Partial, SupportStatus::Partial)
    }
}
/// Whether a hatch's derived display carries the fill/pattern its definition
/// asks for.
///
/// A solid/gradient hatch whose fill failed (or whose gradient kind is outside
/// the implemented subset) shows boundaries only; a pattern hatch whose families
/// are empty has nothing but its boundary loops. Both are lossy and must not be
/// reported `Verified`.
pub(crate) fn hatch_display_is_complete(hatch: &HatchGeometry) -> bool {
    match hatch.fill() {
        HatchFill::Solid | HatchFill::Gradient(_) => hatch
            .display()
            .iter()
            .any(|geometry| matches!(geometry, SemanticGeometry::Mesh(_))),
        HatchFill::Pattern(_) => {
            let polylines = hatch
                .display()
                .iter()
                .filter(|geometry| matches!(geometry, SemanticGeometry::Polyline { .. }))
                .count();
            polylines > hatch.loops().len()
        }
    }
}
/// Whether a proxy cache may contribute geometry for this entity.
///
/// Only entity types with no semantic representation of their own are expanded
/// from `graphic_data`. A known entity (LINE, HATCH, ...) is drawn from its
/// semantic geometry, so overlaying its proxy cache would draw it twice
/// (audit B21; `docs/proxy-support.md` §4).
pub(crate) fn proxy_geometry_allowed(entity: &EntityType) -> bool {
    matches!(entity, EntityType::Unknown(_))
        || matches!(entity, EntityType::Extended(x) if x.class_name() == "ACAD_PROXY_ENTITY")
}
/// Fold every geometry item decoded from one proxy cache into a single
/// semantic geometry without dropping any.
///
/// One item stays itself; two or more become a [`SemanticGeometry::Compound`]
/// so the representation layer emits one drawable per item. This replaces the
/// previous `.into_iter().next()`, which silently discarded all but the first
/// fragment (audit B21).
pub(crate) fn proxy_geometry_compound(mut geometry: Vec<SemanticGeometry>) -> SemanticGeometry {
    match geometry.len() {
        1 => geometry.pop().expect("length checked"),
        _ => SemanticGeometry::Compound(geometry),
    }
}
/// Combine import-stage problems with the render support of model content.
///
/// `Complete` only when everything in model space can be drawn and the stream
/// was whole; otherwise `Partial`, or `Missing` when nothing at all is
/// drawable and there was no separate import fault to report.
pub(crate) fn aggregate_completeness(
    model_render: SupportStatus,
    model_drawable: bool,
    mut model_render_types: Vec<String>,
    import_items: Vec<String>,
) -> Completeness {
    let mut items = import_items;
    let has_import_item = !items.is_empty();
    if model_render != SupportStatus::Verified {
        model_render_types.sort();
        // Covers both entities with no representation at all (Opaque/ACIS) and
        // entities whose representation is only conditionally drawable (text
        // needs a host font). Neither is a `Verified` claim.
        items.push(format!(
            "display representation not verified for: {}",
            model_render_types.join(", ")
        ));
    }
    if items.is_empty() {
        Completeness::Complete
    } else if model_drawable || has_import_item {
        Completeness::Partial(items)
    } else {
        Completeness::Missing(items)
    }
}
