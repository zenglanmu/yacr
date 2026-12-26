//! The fake `HOLE` modeler shared by the hole contract tests.
//!
//! Extracted from `hole.rs` (which sits at the 1000-line code-size ceiling) so
//! every `HoleInput` literal in that file can name the additive
//! `thread_nominal` field without exceeding the limit. `hole.rs` re-exports
//! [`HoleCall`], [`FakeHoleModeler`] and [`SHIFTED_SHELL`] for its callers.

use super::*;
use cad_domain::{BrepCurve, BrepData, Point3};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, PrimitiveSpec, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::solids::unit_box;

/// The shell id every fake subtract answers with, so tests can tell the
/// replaced body from the pristine unit box.
pub(crate) const SHIFTED_SHELL: u32 = 7;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum HoleCall {
    Extrude {
        profile: Vec<BrepCurve>,
        direction: Point3,
        distance: f64,
    },
    Primitive {
        spec: PrimitiveSpec,
    },
    Subtract {
        left: BrepData,
        right: BrepData,
    },
}

pub(crate) struct FakeHoleModeler {
    pub(crate) calls: Arc<Mutex<Vec<HoleCall>>>,
}

impl SolidModeler for FakeHoleModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-hole".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: false,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let (call, brep) = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => (
                HoleCall::Extrude {
                    profile: profile.to_vec(),
                    direction,
                    distance,
                },
                unit_box(),
            ),
            SolidOperation::Primitive { spec } => (HoleCall::Primitive { spec }, unit_box()),
            SolidOperation::Boolean { op, left, right } => {
                assert_eq!(op, BooleanOp::Subtract, "HOLE must subtract");
                let mut brep = unit_box();
                brep.shells[0].id = SHIFTED_SHELL;
                (
                    HoleCall::Subtract {
                        left: left.clone(),
                        right: right.clone(),
                    },
                    brep,
                )
            }
            ref other => panic!("HOLE sent an unexpected operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep,
                diagnostics: Vec::new(),
            }),
        })
    }
}
