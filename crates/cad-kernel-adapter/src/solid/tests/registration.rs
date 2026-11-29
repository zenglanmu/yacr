#![allow(unused_imports, unused_macros)]
use super::*;

impl SolidModeler for ToyModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.toy.solid-modeler".into(),
            version: 1,
            priority: 0,
            entity_types: vec!["3DSOLID".into(), "BODY".into()],
            capabilities: vec!["primitives.box".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        self.caps
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> cad_domain::CadResult<SolidResult> {
        // Pre-check: cancellation wins over validation and kernel work.
        if cancelled() {
            return Err(cad_domain::CadError::Cancelled);
        }
        request
            .validate()
            .map_err(|e| cad_domain::CadError::InvalidInput(e.to_string()))?;

        let outcome = if !self.caps.supports(&request.operation) {
            SolidOutcome::Unsupported {
                reason: self.caps.refusal(&request.operation),
            }
        } else {
            match &request.operation {
                SolidOperation::Primitive { .. } => SolidOutcome::Success(SolidProduct::Body {
                    brep: cube_brep(),
                    diagnostics: Vec::new(),
                }),
                SolidOperation::MassProperties { density, .. } => {
                    SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
                        volume: 1.0,
                        surface_area: 6.0,
                        centroid: p(0.5, 0.5, 0.5),
                        inertia: Some([[0.0; 3]; 3]),
                        density: *density,
                        accuracy: MassAccuracy::Requested { relative: 1e-6 },
                    }))
                }
                other => SolidOutcome::Failed {
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: codes::SOLID_FAILED.into(),
                        message: format!("toy modeler has no {} path", other.family()),
                    }],
                },
            }
        };

        // Post-check: a result that arrived after cancellation is dropped.
        if cancelled() {
            return Err(cad_domain::CadError::Cancelled);
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}
pub(crate) fn assert_send_sync<T: Send + Sync + ?Sized>() {}
#[test]
pub(crate) fn toy_modeler_is_object_safe_and_shareable_across_threads() {
    // Compile-time: the trait is object safe and its trait object is Send + Sync.
    assert_send_sync::<dyn SolidModeler>();

    let modeler: Arc<dyn SolidModeler> = Arc::new(ToyModeler::new());
    assert_eq!(modeler.registration().type_key, "test.toy.solid-modeler");

    let worker = {
        let modeler = Arc::clone(&modeler);
        std::thread::spawn(move || {
            let req = request(SolidOperation::Primitive { spec: box_spec() });
            let result = execute_solid(modeler.as_ref(), &req, &|| false).expect("box operation");
            assert_eq!(result.stamp, req.stamp);
            result.outcome.body().map(BrepData::face_count)
        })
    };
    assert_eq!(worker.join().expect("worker thread"), Some(6));

    // The same shared modeler answers mass properties from the main thread.
    let brep = cube_brep();
    let req = request(SolidOperation::MassProperties {
        brep: &brep,
        density: 7.85,
    });
    let result = execute_solid(modeler.as_ref(), &req, &|| false).expect("mass operation");
    assert_eq!(result.outcome.mass().map(|m| m.density), Some(7.85));
}
#[test]
pub(crate) fn toy_modeler_refuses_undeclared_capability() {
    let modeler = ToyModeler::new();
    let brep = cube_brep();
    let req = request(SolidOperation::Boolean {
        op: BooleanOp::Union,
        left: &brep,
        right: &brep,
    });
    let result = modeler.execute(&req, &|| false).expect("unsupported is Ok");
    let SolidOutcome::Unsupported { reason } = &result.outcome else {
        panic!("expected Unsupported, got {:?}", result.outcome);
    };
    assert_eq!(reason.code, codes::SOLID_UNSUPPORTED);
    assert_eq!(reason.operation, SolidOperationFamily::Boolean);
    assert!(!reason.detail.is_empty());
    assert!(result.outcome.diagnostics().is_empty());
    assert!(result.outcome.body().is_none());
}
#[test]
pub(crate) fn toy_modeler_maps_bad_input_to_invalid_input() {
    let modeler = ToyModeler::new();
    let req = request(SolidOperation::Primitive {
        spec: PrimitiveSpec::Box {
            origin: p(0.0, 0.0, 0.0),
            length: 0.0,
            width: 1.0,
            height: 1.0,
        },
    });
    match modeler
        .execute(&req, &|| false)
        .expect_err("zero length must be InvalidInput")
    {
        cad_domain::CadError::InvalidInput(message) => {
            assert!(
                message.contains(codes::SOLID_INVALID_DIMENSION),
                "{message}"
            );
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
#[test]
pub(crate) fn toy_modeler_honours_pre_and_post_cancellation() {
    let modeler = ToyModeler::new();
    let req = request(SolidOperation::Primitive { spec: box_spec() });

    // Pre-cancel wins even when the request is also invalid.
    let invalid = request(SolidOperation::Primitive {
        spec: PrimitiveSpec::Sphere {
            origin: p(0.0, 0.0, 0.0),
            radius: f64::NAN,
        },
    });
    assert_eq!(
        modeler.execute(&invalid, &|| true).unwrap_err(),
        cad_domain::CadError::Cancelled
    );

    // Post-cancel: the kernel call happened, the result is dropped.
    let calls = AtomicUsize::new(0);
    let cancel_after_start = || calls.fetch_add(1, Ordering::SeqCst) >= 1;
    assert_eq!(
        modeler.execute(&req, &cancel_after_start).unwrap_err(),
        cad_domain::CadError::Cancelled
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        2,
        "pre and post checks both ran"
    );
}
