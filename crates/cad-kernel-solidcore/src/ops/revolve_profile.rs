use super::extrude_profile::sweep_curves;
use super::{body_outcome, unlift, watched};
use crate::error::{self, LiftRefusal};
use crate::{EMPTY_RESULT, LIFT_UNSUPPORTED, REVOLVE_PROFILE_FAILED};
use cad_domain::{BrepCurve, CadError, CadResult, Point3};
use cad_kernel_adapter::{SolidOperationFamily, SolidOutcome};
use solidcore_ops::sweep::revolve;
const FAMILY: SolidOperationFamily = SolidOperationFamily::RevolveProfile;
pub(crate) fn revolve_profile(
    profile: &[BrepCurve],
    origin: Point3,
    axis: Point3,
    angle: f64,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> CadResult<SolidOutcome> {
    let curves = match sweep_curves(profile) {
        Ok(c) => c,
        Err(r) => {
            return Ok(error::unsupported(
                LiftRefusal::new(REVOLVE_PROFILE_FAILED, r.detail),
                FAMILY,
            ))
        }
    };
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    let result = watched(cancelled, || {
        revolve(
            &curves,
            [origin.x, origin.y, origin.z],
            [axis.x, axis.y, axis.z],
            angle,
            true,
        )
    });
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    match result {
        Ok(body) => finish(&body),
        Err(e) => error::from_revolve_profile(e),
    }
}
fn finish(body: &solidcore_ops::Body) -> CadResult<SolidOutcome> {
    let record = match body.to_record() {
        Ok((r, _)) => r,
        Err(e) => return error::from_ops(e, FAMILY),
    };
    let mut brep = match unlift(&record) {
        Ok(b) => b,
        Err(r) => return Ok(error::unsupported(r, FAMILY)),
    };
    brep.kernel_record = serde_json::to_value(&record).ok();
    super::remember_record(&brep, &record);
    if brep.face_count() == 0 {
        return Ok(error::failed(
            EMPTY_RESULT,
            "the revolution produced no face",
        ));
    }
    if brep.shells.len() != 1 {
        return Ok(error::unsupported(
            LiftRefusal::new(
                LIFT_UNSUPPORTED,
                format!("the revolution produced {} shells", brep.shells.len()),
            ),
            FAMILY,
        ));
    }
    Ok(body_outcome(brep))
}
