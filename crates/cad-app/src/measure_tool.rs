//! Interactive measurement tool: point capture, preview and cancel.
//!
//! Spec v2.0 §3.3 (tasks F06/U04). The tool selects its algorithm from the
//! active tool kind instead of guessing from the raw point count, so a
//! three-point polyline is never silently measured as an angle. Measurement is
//! read-only and opens no database transaction, so cancelling produces zero
//! transactions by construction.

#![allow(unused_imports, unused_macros)]
use cad_db::MeasurementAlgorithm;
use cad_domain::Point3;

use crate::point_report::InputSnap;

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    #[test]
    fn each_kind_selects_its_own_algorithm() {
        assert_eq!(
            MeasurementToolKind::Distance.algorithm(),
            Some(MeasurementAlgorithm::Distance3d)
        );
        assert_eq!(
            MeasurementToolKind::PolylineLength.algorithm(),
            Some(MeasurementAlgorithm::PolylineLength)
        );
        assert_eq!(
            MeasurementToolKind::Angle.algorithm(),
            Some(MeasurementAlgorithm::Angle3Points)
        );
        assert_eq!(
            MeasurementToolKind::Area.algorithm(),
            Some(MeasurementAlgorithm::PlanarPolygonArea)
        );
        // ID is not a measurement: it must never be routed through the engine,
        // whose only scalar output would force a fabricated value.
        assert_eq!(MeasurementToolKind::Id.algorithm(), None);
    }

    #[test]
    fn id_is_a_single_pick_auto_completing_tool() {
        let kind = MeasurementToolKind::Id;
        assert_eq!(kind.key(), "id");
        assert_eq!(MeasurementToolKind::from_key("id"), Some(kind));
        assert_eq!(kind.min_points(), 1);
        assert_eq!(kind.exact_points(), Some(1));
        assert!(kind.auto_completes());
        assert_eq!(kind.label(), "ID", "the label stays ASCII");
        assert_eq!(MeasurementToolKind::from_label("ID"), Some(kind));

        let mut tool = MeasurementTool::new(kind);
        assert!(!tool.auto_ready(), "nothing is captured yet");
        tool.push_point_with_snap(p(1.0, 2.0), None);
        assert!(tool.is_ready());
        assert!(tool.auto_ready(), "one pick completes ID");
        assert_eq!(tool.snap(), None, "no snap resolved for this pick");

        // A later pick becomes the "last" snap without erasing the earlier
        // pick's entry: a stale snap is never attributed to a different point.
        let snap = InputSnap {
            kind: cad_measure::SnapKind::Endpoint,
            precision: cad_domain::Precision::Analytic,
            geometry_source: cad_domain::GeometrySource::Analytic,
            logical_pixel_distance: 2.0,
        };
        let mut tool = MeasurementTool::new(kind);
        tool.push_point_with_snap(p(1.0, 2.0), None);
        tool.push_point_with_snap(p(3.0, 4.0), Some(snap.clone()));
        assert_eq!(tool.snap(), Some(&snap));
        assert_eq!(tool.points().len(), 2);
        // Every pick keeps its own provenance, positionally parallel to the
        // points: the raw pick stays `None`, the snapped one keeps its snap.
        assert_eq!(tool.snaps(), &[None, Some(snap)]);
    }

    #[test]
    fn point_capture_advances_the_preview_and_ready_state() {
        let mut tool = MeasurementTool::new(MeasurementToolKind::Angle);
        assert_eq!(tool.remaining(), 3);
        assert!(!tool.is_ready());
        tool.push_point(p(0.0, 0.0));
        assert_eq!(tool.remaining(), 2);
        tool.push_point(p(1.0, 0.0));
        assert_eq!(tool.remaining(), 1);
        assert!(!tool.is_ready());
        tool.push_point(p(0.0, 1.0));
        assert_eq!(tool.remaining(), 0);
        assert!(tool.is_ready());
        assert!(tool.auto_ready());
    }

    #[test]
    fn open_ended_tool_is_ready_but_not_auto_complete() {
        let mut tool = MeasurementTool::new(MeasurementToolKind::PolylineLength);
        tool.push_point(p(0.0, 0.0));
        tool.push_point(p(1.0, 0.0));
        assert!(tool.is_ready());
        assert!(!tool.auto_ready());
        assert_eq!(tool.preview().points.len(), 2);
    }

    #[test]
    fn kind_keys_round_trip_and_index_matches_all() {
        for (index, kind) in MeasurementToolKind::ALL.iter().copied().enumerate() {
            assert_eq!(kind.index(), index);
            assert_eq!(MeasurementToolKind::from_index(index as i32), Some(kind));
            assert_eq!(MeasurementToolKind::from_key(kind.key()), Some(kind));
        }
        // Unknown keys/indices are rejected, never silently defaulted.
        assert_eq!(MeasurementToolKind::from_key("radius"), None);
        assert_eq!(MeasurementToolKind::from_index(-1), None);
        assert_eq!(
            MeasurementToolKind::from_index(MeasurementToolKind::ALL.len() as i32),
            None
        );
        // The combobox labels are unique and resolve back to their kind.
        for kind in MeasurementToolKind::ALL {
            assert_eq!(MeasurementToolKind::from_label(kind.label()), Some(kind));
        }
        assert_eq!(MeasurementToolKind::from_label("半径"), None);
    }

    #[test]
    fn preview_status_and_confirm_follow_the_state_machine() {
        let mut tool = MeasurementTool::new(MeasurementToolKind::Angle);
        // Not enough points: cannot confirm, status still counts down.
        tool.push_point(p(0.0, 0.0));
        let preview = tool.preview();
        assert!(!preview.can_confirm());
        assert_eq!(preview.status_line(), "角度：已选 1 点，还需 2 点");

        // Ready: confirmable.
        tool.push_point(p(1.0, 0.0));
        tool.push_point(p(0.0, 1.0));
        let preview = tool.preview();
        assert!(preview.can_confirm());
        assert_eq!(preview.status_line(), "角度：已选 3 点，可确认");
    }

    #[test]
    fn open_ended_preview_is_confirmable_once_minimum_met() {
        let mut tool = MeasurementTool::new(MeasurementToolKind::Area);
        assert!(!tool.preview().can_confirm());
        for point in [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)] {
            tool.push_point(point);
        }
        assert!(tool.preview().can_confirm());
    }
}
mod measurement_tool_kind;
pub use measurement_tool_kind::{
    GuideMode, MeasurementPreview, MeasurementTool, MeasurementToolKind,
};
