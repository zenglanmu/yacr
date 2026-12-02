mod common;
use cad_domain::BrepCurve;
use cad_kernel_adapter::{SolidModeler, SolidOperation, SolidOutcome};
use cad_kernel_solidcore::SolidCoreModeler;
use common::*;
fn line(a: (f64, f64), b: (f64, f64)) -> BrepCurve {
    BrepCurve::Line {
        start: p(a.0, a.1, 0.0),
        end: p(b.0, b.1, 0.0),
    }
}
fn tube() -> Vec<BrepCurve> {
    vec![
        line((0.0, 1.0), (2.0, 1.0)),
        line((2.0, 1.0), (2.0, 3.0)),
        line((2.0, 3.0), (0.0, 3.0)),
        line((0.0, 3.0), (0.0, 1.0)),
    ]
}
fn rev(m: &dyn SolidModeler, pf: &[BrepCurve]) -> SolidOutcome {
    execute(
        m,
        SolidOperation::RevolveProfile {
            profile: pf,
            origin: p(0.0, 0.0, 0.0),
            axis: p(1.0, 0.0, 0.0),
            angle: std::f64::consts::TAU,
        },
    )
}
#[test]
fn tube_revolve() {
    let m = SolidCoreModeler::new();
    let b = body(rev(&m, &tube()));
    let e = 16.0 * std::f64::consts::PI;
    let v = volume(&m, &b);
    assert!(near(v, e), "expected {e}, got {v}");
    assert_eq!(b.shells.len(), 1);
    assert_eq!(b.face_count(), 4);
}
