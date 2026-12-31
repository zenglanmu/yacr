#[cfg(test)]
mod tests {
    use super::*;

    use cad_db::DbObject;
    use cad_domain::{
        BlockId, DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints,
        DimensionStyleValues, EntityId, LayerId, ObjectId, Point3, Revision, SpaceId, StyleId,
        TextAlignH, TextAlignV, TextLineSpacing, Transform3,
    };

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn entity(geometry: SemanticGeometry) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbEntity".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: 0,
        }
    }

    fn grip(kind: GripKind) -> Grip {
        Grip {
            id: super::super::GripId {
                entity: EntityId(1),
                kind,
                index: 0,
            },
            position: point(0.0, 0.0, 0.0),
        }
    }

    fn line_entity() -> DbEntity {
        entity(SemanticGeometry::Line {
            start: point(0.0, 0.0, 0.0),
            end: point(10.0, 5.0, 0.0),
        })
    }

    fn arc_entity() -> DbEntity {
        entity(SemanticGeometry::Arc {
            center: point(0.0, 0.0, 0.0),
            normal: point(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        })
    }

    fn polyline_entity() -> DbEntity {
        entity(SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0, 0.0),
                point(5.0, 0.0, 0.0),
                point(5.0, 5.0, 0.0),
            ],
            bulges: vec![0.0, 0.0, 0.0],
            closed: false,
            width: 0.0,
        })
    }

    fn text_entity() -> DbEntity {
        entity(SemanticGeometry::Text {
            text: "GRIP".into(),
            position: point(1.0, 2.0, 0.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        })
    }

    fn insert_entity() -> DbEntity {
        entity(SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        })
    }

    fn dimension_style() -> DimensionStyleValues {
        DimensionStyleValues {
            text_format: Default::default(),
            arrow_size: 2.5,
            ext_offset: 0.625,
            ext_beyond: 1.25,
            text_height: 2.5,
            text_gap: 0.625,
            center_mark: 0.0,
            dim_line_increment: 3.75,
            text_vertical: 1,
            text_vertical_position: 0.0,
            suppress_ext1: false,
            suppress_ext2: false,
            suppress_dim1: false,
            suppress_dim2: false,
            linear_factor: 1.0,
            decimals: 4,
            rounding: 0.0,
            postfix: String::new(),
            zero_suppression: 0,
            linear_unit_format: 2,
            decimal_separator: 46,
            text_style_name: "Standard".into(),
            text_style: StyleId(0),
            text_font: None,
        }
    }

    fn dimension_entity() -> DbEntity {
        let definition = DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first: point(0.5, -1.75, 0.25),
                second: point(12.25, 3.5, 0.25),
                dimension_line: point(0.5, -6.25, 0.25),
            },
            text_middle: point(6.125, -8.5, 0.25),
            text_rotation: 0.0,
            normal: point(0.0, 0.0, 1.0),
        };
        let geometry =
            DimensionGeometry::synthesized(definition, "ISO-25".into(), dimension_style(), None)
                .expect("the fixture definition synthesizes");
        entity(SemanticGeometry::Dimension(Box::new(geometry)))
    }

    /// The polyline-vertex table is exactly the screenshot's three rows, in order.
    #[test]
    fn the_polyline_vertex_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::PolylineVertex),
            &[
                GripMenuItem::mode(MENU_STRETCH_VERTEX, GripMode::Stretch),
                GripMenuItem::pending(MENU_ADD_VERTEX, PENDING_ADD_VERTEX),
                GripMenuItem::pending(MENU_REMOVE_VERTEX, PENDING_REMOVE_VERTEX),
            ][..]
        );
        assert_eq!(
            menu_context(&polyline_entity(), &grip(GripKind::Vertex)),
            Some(GripMenuContext::PolylineVertex)
        );
    }

    /// The segment-midpoint table is the screenshot's three rows, and no live grip
    /// can reach it because this build has no such handle kind.
    #[test]
    fn the_polyline_segment_midpoint_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::PolylineSegmentMidpoint),
            &[
                GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
                GripMenuItem::pending(MENU_ADD_VERTEX, PENDING_ADD_VERTEX),
                GripMenuItem::pending(MENU_CONVERT_TO_ARC, PENDING_CONVERT_TO_ARC),
            ][..]
        );
        assert!(
            !EVIDENCE_CONTEXTS.is_empty(),
            "the model-only context is still part of the evidence table"
        );
    }

    /// The arc-endpoint table is the screenshot's two rows, and only the endpoint
    /// handle — not the centre — selects it.
    #[test]
    fn the_arc_endpoint_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::ArcEndpoint),
            &[
                GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
                GripMenuItem::command(MENU_LENGTHEN, CommandId::Lengthen),
            ][..]
        );
        let arc = arc_entity();
        assert_eq!(
            menu_context(&arc, &grip(GripKind::Endpoint)),
            Some(GripMenuContext::ArcEndpoint)
        );
        assert_eq!(menu_context(&arc, &grip(GripKind::Center)), None);
        assert!(grip_menu(&arc, &grip(GripKind::Center)).is_empty());
    }

    /// The hatch table is the screenshot's four rows; no hatch grip exists, so the
    /// table is reachable only through `menu_items`.
    #[test]
    fn the_hatch_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::Hatch),
            &[
                GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
                GripMenuItem::command(MENU_ORIGIN_POINT, CommandId::HatchSetOrigin),
                GripMenuItem::command(MENU_HATCH_ANGLE, CommandId::HatchEdit),
                GripMenuItem::command(MENU_HATCH_SCALE, CommandId::HatchEdit),
            ][..]
        );
    }

    /// `Add Vertex`, `Remove Vertex` and `Convert to Arc` are pending rows with
    /// distinct stable keys; they are never command or mode rows.
    #[test]
    fn the_pending_rows_carry_stable_distinct_keys() {
        let mut keys = Vec::new();
        for context in EVIDENCE_CONTEXTS {
            for row in menu_items(context) {
                if let Some(key) = row.pending_key() {
                    assert_eq!(row.action, GripMenuAction::Pending(key));
                    keys.push(key);
                }
            }
        }
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(
            keys,
            vec![
                PENDING_ADD_VERTEX,
                PENDING_CONVERT_TO_ARC,
                PENDING_REMOVE_VERTEX
            ]
        );
        for row in menu_items(GripMenuContext::PolylineVertex) {
            if row.label_key == MENU_ADD_VERTEX || row.label_key == MENU_REMOVE_VERTEX {
                assert!(row.is_pending());
            }
        }
        for row in menu_items(GripMenuContext::PolylineSegmentMidpoint) {
            if row.label_key == MENU_CONVERT_TO_ARC {
                assert_eq!(row.pending_key(), Some(PENDING_CONVERT_TO_ARC));
            }
        }
    }

    /// Every non-pending object-specific row names a real backend command or a
    /// mode; the lengthen/origin/angle/scale rows are backed by the existing
    /// commands.
    #[test]
    fn the_backed_rows_name_real_commands_or_modes() {
        assert!(menu_items(GripMenuContext::ArcEndpoint)
            .iter()
            .any(|row| row.action == GripMenuAction::Command(CommandId::Lengthen)));
        assert!(menu_items(GripMenuContext::Hatch)
            .iter()
            .any(|row| row.action == GripMenuAction::Command(CommandId::HatchSetOrigin)));
        assert_eq!(
            menu_items(GripMenuContext::Hatch)
                .iter()
                .filter(|row| row.action == GripMenuAction::Command(CommandId::HatchEdit))
                .count(),
            2,
            "the angle and scale rows share the HATCHEDIT backend"
        );
        for context in EVIDENCE_CONTEXTS {
            for row in menu_items(context) {
                match row.action {
                    GripMenuAction::Mode(_) | GripMenuAction::Command(_) => {
                        assert!(!row.is_pending(), "a live row must not be pending")
                    }
                    GripMenuAction::Pending(_) => assert!(row.is_pending()),
                }
            }
        }
    }

    /// `LINE`, `TEXT` and `INSERT` have no screenshot-backed object menu: no
    /// context is returned and the menu slice is empty for every handle kind.
    #[test]
    fn line_text_and_insert_have_no_invented_object_menu() {
        let line = line_entity();
        for kind in [
            GripKind::Endpoint,
            GripKind::Midpoint,
            GripKind::Vertex,
            GripKind::Insertion,
        ] {
            assert_eq!(menu_context(&line, &grip(kind)), None, "LINE {kind:?}");
            assert!(grip_menu(&line, &grip(kind)).is_empty());
        }
        let text = text_entity();
        for kind in [GripKind::Insertion, GripKind::Endpoint] {
            assert_eq!(menu_context(&text, &grip(kind)), None, "TEXT {kind:?}");
            assert!(grip_menu(&text, &grip(kind)).is_empty());
        }
        let insert = insert_entity();
        assert_eq!(
            menu_context(&insert, &grip(GripKind::Insertion)),
            None,
            "INSERT"
        );
        assert!(grip_menu(&insert, &grip(GripKind::Insertion)).is_empty());
    }

    /// `DIMENSION` definition points have no invented object menu either.
    #[test]
    fn dimension_definition_points_have_no_invented_object_menu() {
        let dimension = dimension_entity();
        for kind in [GripKind::DefinitionPoint, GripKind::Endpoint] {
            assert_eq!(
                menu_context(&dimension, &grip(kind)),
                None,
                "DIMENSION {kind:?}"
            );
            assert!(grip_menu(&dimension, &grip(kind)).is_empty());
        }
    }

    /// Geometry with no screenshot evidence never returns a context, and an
    /// evidenced entity only matches its evidenced handle kind.
    #[test]
    fn only_evidenced_handle_pairs_return_a_context() {
        let circle = entity(SemanticGeometry::Circle {
            center: point(0.0, 0.0, 0.0),
            normal: point(0.0, 0.0, 1.0),
            radius: 3.0,
        });
        for kind in [GripKind::Center, GripKind::Quadrant] {
            assert_eq!(menu_context(&circle, &grip(kind)), None, "CIRCLE {kind:?}");
        }
        let point_entity = entity(SemanticGeometry::Point(point(1.0, 2.0, 3.0)));
        assert_eq!(
            menu_context(&point_entity, &grip(GripKind::Point)),
            None,
            "POINT"
        );
        let polyline = polyline_entity();
        for kind in [
            GripKind::Endpoint,
            GripKind::Midpoint,
            GripKind::Insertion,
            GripKind::ControlPoint,
        ] {
            assert_eq!(
                menu_context(&polyline, &grip(kind)),
                None,
                "POLYLINE {kind:?} has no evidenced menu"
            );
        }
    }

    /// Every evidenced context has a menu, a distinct key, and no duplicated
    /// label row.
    #[test]
    fn every_evidenced_context_has_a_distinct_non_empty_table() {
        let mut keys: Vec<&'static str> = EVIDENCE_CONTEXTS.iter().map(|c| c.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), EVIDENCE_CONTEXTS.len());
        for context in EVIDENCE_CONTEXTS {
            let rows = menu_items(context);
            assert!(!rows.is_empty(), "{context:?} has an empty table");
            let mut labels: Vec<&'static str> = rows.iter().map(|row| row.label_key).collect();
            labels.sort_unstable();
            labels.dedup();
            assert_eq!(labels.len(), rows.len(), "{context:?} duplicates a row");
        }
    }
}
