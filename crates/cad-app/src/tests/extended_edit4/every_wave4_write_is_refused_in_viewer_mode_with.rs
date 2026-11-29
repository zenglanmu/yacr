#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn every_wave4_write_is_refused_in_viewer_mode_without_writing() {
    for ext in [
        ExtendedCommandId::CenterMark,
        ExtendedCommandId::CenterLine,
        ExtendedCommandId::NCopy,
        ExtendedCommandId::CopyToLayer,
        ExtendedCommandId::DashCopyToLayer,
        ExtendedCommandId::CDOrder,
        ExtendedCommandId::Flatten,
        ExtendedCommandId::XPlode,
        ExtendedCommandId::BTrim,
        ExtendedCommandId::BExtend,
        ExtendedCommandId::Change,
        ExtendedCommandId::ChProp,
    ] {
        let (mut app, mut session) = build(
            vec![part(
                1,
                SemanticGeometry::Circle {
                    center: p3(0.0, 0.0, 0.0),
                    normal: p3(0.0, 0.0, 1.0),
                    radius: 1.0,
                },
                LayerId(0),
                SpaceId::Model,
                "AcDbCircle",
                0,
            )],
            Vec::new(),
        );
        session.switch_mode(AppMode::Viewer).unwrap();
        let before = revision(&app);
        select(&mut session, &[1]);
        let error = run(&mut app, &mut session, ext).unwrap_err();
        assert!(
            matches!(error, CadError::PermissionDenied),
            "{} must be Work-only",
            ext.selector()
        );
        assert_eq!(revision(&app), before, "{} writes nothing", ext.selector());
        assert_eq!(undo_depth(&app), 0, "{} records no history", ext.selector());
    }
}
