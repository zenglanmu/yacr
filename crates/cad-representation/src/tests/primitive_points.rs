#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
fn transformed_maps_every_point_of_a_points_primitive() {
    let primitive = DisplayPrimitive::Points(Arc::from(
        vec![p3(1.0, 2.0, 3.0), p3(-4.0, 0.5, 2.0)].into_boxed_slice(),
    ));
    let transform = Transform3::translation(p3(10.0, -2.0, 7.0));
    let transformed = primitive.transformed(&transform);
    let DisplayPrimitive::Points(points) = transformed else {
        panic!("transforming Points must stay Points");
    };
    assert_eq!(points.as_ref(), &[p3(11.0, 0.0, 10.0), p3(6.0, -1.5, 9.0)]);
}
