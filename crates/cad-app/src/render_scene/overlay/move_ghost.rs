    use super::*;
    use crate::grips::{GripId, GripKind};
    use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
        TextAlignH, TextAlignV, Transform3,
    };

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    fn entity(id: u128, geometry: SemanticGeometry) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDbEntity".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: id as i64,
        }
    }

    fn line_drawing() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(entity(
                1,
                SemanticGeometry::Line {
                    start: p(0.0, 0.0),
                    end: p(2.0, 0.0),
                },
            ))
            .unwrap();
        builder.finish().unwrap()
    }

    fn text_drawing() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(entity(
                1,
                SemanticGeometry::Text {
                    text: "GHOST".into(),
                    position: p(0.0, 0.0),
                    style: cad_domain::StyleId(0),
                    height: 2.0,
                    rotation: 0.0,
                    font: None,
                    h_align: TextAlignH::Left,
                    v_align: TextAlignV::Baseline,
                    wrap_width: None,
                    width_factor: 1.0,
                    line_spacing: cad_domain::TextLineSpacing::default(),
                    mirrored: false,
                },
            ))
            .unwrap();
        builder.finish().unwrap()
    }

    fn model_ref(entity: u128) -> SelectionRef {
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(entity),
            instance: InstancePath::default(),
            sub_element: None,
        }
    }

    fn stamp() -> TaskStamp {
        TaskStamp::new(DocumentId(1), 1)
    }

    fn ghost(mode: GripMode, base: Point3, from: Point3, target: Point3) -> GripGhostPreview {
        GripGhostPreview {
            mode,
            base,
            from,
            target,
            copy: false,
            grip: GripId {
                entity: EntityId(1),
                kind: GripKind::Endpoint,
                index: 0,
            },
        }
    }

    fn world_points(overlay: &VisualOverlay) -> Vec<Point3> {
        let mut points = Vec::new();
        for batch in &overlay.batches {
            for vertex in &batch.vertices {
                points.push(Point3 {
                    x: batch.local_origin.x + f64::from(vertex[0]),
                    y: batch.local_origin.y + f64::from(vertex[1]),
                    z: batch.local_origin.z + f64::from(vertex[2]),
                });
            }
            for conic in &batch.conics {
                points.push(conic.center);
            }
        }
        points
    }

    fn has_point(points: &[Point3], x: f64, y: f64) -> bool {
        points
            .iter()
            .any(|point| (point.x - x).abs() <= 1e-6 && (point.y - y).abs() <= 1e-6)
    }

    /// A `Move` drag produces a real transformed overlay batch with ghost
    /// styling, and leaves the authoritative drawing untouched.
    #[test]
    fn a_move_ghost_transforms_the_selected_line_without_writing() {
        let db = line_drawing();
        let revision = db.revision();
        let before = db.entity(EntityId(1)).unwrap().geometry.clone();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let ghost = ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(5.0, 3.0));
        let overlay =
            grip_ghost_overlay(&db, &selection, Some(&ghost), DocumentId(1), stamp(), None);
        assert!(overlay.diagnostics.is_empty(), "{:?}", overlay.diagnostics);
        assert_eq!(overlay.completeness, Completeness::Complete);
        assert!(!overlay.batches.is_empty());
        for batch in &overlay.batches {
            assert_eq!(batch.draw_order, GRIP_GHOST_DRAW_ORDER);
            assert_eq!(batch.color, GRIP_GHOST_COLOR);
            assert_eq!(batch.alpha, GRIP_GHOST_ALPHA);
            assert!(
                batch.draw_order > GRIP_MARKER_DRAW_ORDER,
                "the ghost draws above the static grip markers"
            );
        }
        let points = world_points(&overlay);
        assert!(has_point(&points, 5.0, 3.0), "{points:?}");
        assert!(has_point(&points, 7.0, 3.0), "{points:?}");
        assert_eq!(
            db.revision(),
            revision,
            "the ghost never writes the database"
        );
        assert_eq!(db.entity(EntityId(1)).unwrap().geometry, before);
    }

    /// `Stretch` previews the hot entity's `apply_grip` geometry, not a
    /// whole-selection transform, and also never writes.
    #[test]
    fn a_stretch_ghost_previews_the_computed_grip_geometry() {
        let db = line_drawing();
        let revision = db.revision();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let preview = GripGhostPreview {
            grip: GripId {
                entity: EntityId(1),
                kind: GripKind::Endpoint,
                index: 1,
            },
            ..ghost(GripMode::Stretch, p(2.0, 0.0), p(2.0, 0.0), p(4.0, 1.0))
        };
        let overlay = grip_ghost_overlay(
            &db,
            &selection,
            Some(&preview),
            DocumentId(1),
            stamp(),
            None,
        );
        assert!(overlay.diagnostics.is_empty(), "{:?}", overlay.diagnostics);
        let points = world_points(&overlay);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, 4.0, 1.0), "{points:?}");
        assert!(
            !has_point(&points, 2.0, 0.0),
            "the moved endpoint is previewed"
        );
        assert_eq!(db.revision(), revision);
        assert_eq!(
            db.entity(EntityId(1)).unwrap().geometry,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(2.0, 0.0)
            }
        );
    }

    /// No-op drags and an absent ghost are explicit empty overlays with no
    /// diagnostics and no fabricated batch.
    #[test]
    fn no_ghost_and_noop_drags_draw_nothing() {
        let db = line_drawing();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let absent = grip_ghost_overlay(&db, &selection, None, DocumentId(1), stamp(), None);
        assert!(absent.is_empty());
        assert!(absent.diagnostics.is_empty());
        assert_eq!(absent.completeness, Completeness::Complete);
        for ghost in [
            ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 0.0)),
            ghost(GripMode::Rotate, p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.0)),
            ghost(GripMode::Scale, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 0.0)),
            ghost(GripMode::Mirror, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 0.0)),
        ] {
            let overlay =
                grip_ghost_overlay(&db, &selection, Some(&ghost), DocumentId(1), stamp(), None);
            assert!(overlay.is_empty(), "{ghost:?}");
            assert!(overlay.diagnostics.is_empty(), "{ghost:?}");
        }
    }

    /// `Rotate`, `Scale` and `Mirror` ghosts follow the same pure parameters as
    /// the release commands.
    #[test]
    fn rotate_scale_and_mirror_ghosts_follow_the_commit_parameters() {
        let db = line_drawing();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let rotated = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Rotate,
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(0.0, 1.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        let points = world_points(&rotated);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, 0.0, 2.0), "{points:?}");

        let scaled = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Scale,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(3.0, 4.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        let points = world_points(&scaled);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, 10.0, 0.0), "{points:?}");

        let mirrored = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Mirror,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(0.0, 1.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        let points = world_points(&mirrored);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, -2.0, 0.0), "{points:?}");
    }

    /// A negative-determinant mirror swaps triangle winding explicitly and does
    /// not also ask the renderer to flip back-face culling.
    #[test]
    fn a_mirror_ghost_swaps_triangle_winding() {
        let batch = RenderBatch {
            local_origin: p(0.0, 0.0),
            topology: RenderTopology::Mesh,
            vertices: vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            normals: vec![[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            indices: vec![[0, 1, 2]],
            edges: Vec::new(),
            text_glyph: false,
            conics: Vec::new(),
            mirrored: false,
            alpha: 1.0,
            color: [1.0, 1.0, 1.0],
            color_unresolved: false,
            lineweight: 0.0,
            lineweight_unresolved: false,
            linetype: cad_db::LinetypePattern::continuous(),
            linetype_unresolved: false,
            sources: Vec::new(),
            draw_order: 0,
        };
        let mirror = ghost_transform(GripMode::Mirror, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 1.0))
            .expect("Y-axis reflection");
        assert!(mirror.determinant() < 0.0);
        let transformed = transform_ghost_batch(&batch, &mirror);
        assert_eq!(transformed.indices, vec![[0, 2, 1]]);
        assert!(
            !transformed.mirrored,
            "the explicit swap is the winding fix"
        );
        assert!(transformed.vertices[0][0] < 0.0);
        assert!(transformed.normals[0][0] < 0.0);

        let identity = Transform3::identity();
        let unchanged = transform_ghost_batch(&batch, &identity);
        assert_eq!(unchanged.indices, vec![[0, 1, 2]]);
        assert_eq!(unchanged.vertices, batch.vertices);
    }

    /// Over the entity cap the ghost is omitted as a whole, with exactly one
    /// diagnostic naming the real count, and the database is untouched.
    #[test]
    fn an_over_limit_selection_omits_the_ghost_with_one_diagnostic() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        let count = GRIP_GHOST_ENTITY_LIMIT + 1;
        for index in 0..count {
            builder
                .insert_entity(entity(
                    index as u128 + 1,
                    SemanticGeometry::Line {
                        start: p(index as f64, 0.0),
                        end: p(index as f64, 1.0),
                    },
                ))
                .unwrap();
        }
        let db = builder.finish().unwrap();
        let revision = db.revision();
        let selection =
            SelectionSet::from_refs((0..count).map(|index| model_ref(index as u128 + 1)));
        let overlay = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Move,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(1.0, 0.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        assert!(overlay.batches.is_empty(), "never a truncated ghost");
        assert_eq!(overlay.diagnostics.len(), 1, "exactly one diagnostic");
        assert_eq!(overlay.diagnostics[0].code, DIAGNOSTIC_GHOST_LIMIT);
        assert!(overlay.diagnostics[0].message.contains(&count.to_string()));
        assert!(matches!(overlay.completeness, Completeness::Partial(_)));
        assert_eq!(db.revision(), revision);
        assert!(over_ghost_budget(GRIP_GHOST_BATCH_LIMIT + 1, 0));
        assert!(over_ghost_budget(0, GRIP_GHOST_VERTEX_LIMIT + 1));
        assert!(!over_ghost_budget(
            GRIP_GHOST_BATCH_LIMIT,
            GRIP_GHOST_VERTEX_LIMIT
        ));
    }

    /// Unshaped text (no font engine / missing font) draws no ghost and reports
    /// exactly one font diagnostic.
    #[test]
    fn a_missing_font_omits_the_ghost_with_one_diagnostic() {
        let db = text_drawing();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let overlay = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Move,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(2.0, 1.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        assert!(overlay.batches.is_empty());
        assert_eq!(overlay.diagnostics.len(), 1);
        assert_eq!(overlay.diagnostics[0].code, DIAGNOSTIC_GHOST_FONT);
        assert!(matches!(overlay.completeness, Completeness::Partial(_)));
    }

    /// The fingerprint sees every ghost input, so dragging the target rebuilds
    /// only the transient overlay.
    #[test]
    fn the_overlay_fingerprint_tracks_the_ghost_inputs() {
        let baseline = overlay_fingerprint(&OverlayInputs::default());
        let with = OverlayInputs {
            grip_ghost: Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(1.0, 0.0))),
            ..OverlayInputs::default()
        };
        let hashed = overlay_fingerprint(&with);
        assert_ne!(baseline, hashed);
        assert_eq!(hashed, overlay_fingerprint(&with));
        assert!(!with.is_empty());

        let moved = OverlayInputs {
            grip_ghost: Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(2.0, 0.0))),
            ..with.clone()
        };
        assert_ne!(hashed, overlay_fingerprint(&moved));
        let rotated = OverlayInputs {
            grip_ghost: Some(ghost(
                GripMode::Rotate,
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(0.0, 1.0),
            )),
            ..with.clone()
        };
        assert_ne!(hashed, overlay_fingerprint(&rotated));
        let mut copied = with.grip_ghost.expect("ghost");
        copied.copy = true;
        let copied = OverlayInputs {
            grip_ghost: Some(copied),
            ..with.clone()
        };
        assert_ne!(hashed, overlay_fingerprint(&copied));
        let mut base_moved = with.grip_ghost.expect("ghost");
        base_moved.base = p(1.0, 0.0);
        assert_ne!(
            hashed,
            overlay_fingerprint(&OverlayInputs {
                grip_ghost: Some(base_moved),
                ..with
            })
        );
    }
