#![allow(unused_imports, unused_macros)]
use super::*;

/// Synthetic drawing used before a real DWG is opened.
///
/// This is **not** a compatibility claim (the fixture manifest holds only
/// synthetic fixtures and one openly-distributed sample); it exercises the
/// shared UI/render pipeline with known geometry.
pub fn demo_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();

    let mut push = |id: u128, geometry: SemanticGeometry, layer: LayerId, order: i64| {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id),
                    type_key: class_name(&geometry).into(),
                    revision: Revision(0),
                    source_handle: Some(format!("{id:X}")),
                },
                id: EntityId(id),
                layer,
                space: SpaceId::Model,
                geometry,
                draw_order: order,
            })
            .unwrap();
    };

    // A simple room outline with a circle and a polyline-with-bulge.
    push(
        1,
        SemanticGeometry::Line {
            start: p(0.0, 0.0),
            end: p(4000.0, 0.0),
        },
        LayerId(1),
        0,
    );
    push(
        2,
        SemanticGeometry::Line {
            start: p(4000.0, 0.0),
            end: p(4000.0, 3000.0),
        },
        LayerId(1),
        1,
    );
    push(
        3,
        SemanticGeometry::Line {
            start: p(4000.0, 3000.0),
            end: p(0.0, 3000.0),
        },
        LayerId(1),
        2,
    );
    push(
        4,
        SemanticGeometry::Line {
            start: p(0.0, 3000.0),
            end: p(0.0, 0.0),
        },
        LayerId(1),
        3,
    );
    push(
        5,
        SemanticGeometry::Circle {
            center: p(2000.0, 1500.0),
            normal: pz(0.0, 0.0, 1.0),
            radius: 800.0,
        },
        LayerId(0),
        4,
    );
    push(
        6,
        SemanticGeometry::Polyline {
            points: vec![p(500.0, 500.0), p(1500.0, 500.0), p(1500.0, 1000.0)],
            bulges: vec![0.0, 1.0, 0.0],
            closed: false,
            width: 0.0,
        },
        LayerId(0),
        5,
    );
    builder.finish().unwrap()
}
/// Empty drawing with only the required layer `"0"`.
///
/// This is the document a host installs for "New": no entities, no bounds, and
/// exactly the default layer every DWG must contain. It makes no compatibility
/// or content claim.
pub fn blank_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    // Every AutoCAD drawing carries the STANDARD text style. TEXT/MTEXT/ATTDEF
    // resolve their style through it, and the ATTDEF write path validates the
    // reference, so a blank document must not leave the STYLE table empty.
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder.finish().unwrap()
}
pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn pz(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn class_name(geometry: &SemanticGeometry) -> &'static str {
    crate::app_drawing::class_name(geometry)
}
/// Whether the snap profiler is enabled.
///
/// Gated by the same `YACR_PROFILE_PICK` flag as the pick profiler, so one run
/// produces the measured before/after numbers for both paths. The lines are
/// prefixed `YACR_PROFILE_SNAP` to keep them distinguishable from pick output.
pub(crate) fn snap_profile_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("YACR_PROFILE_PICK").is_some())
}
/// The identity a baked snap-target list was built for.
///
/// It is the same `SceneIdentity` + document pair [`crate::picking::PickIndex`]
/// caches on, so the snap targets share that single invalidation truth instead
/// of keeping a private revision of their own.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SnapCacheKey {
    scene: SceneIdentity,
    document: DocumentId,
}
/// The transform-baked target list for one scene identity.
pub(crate) struct SnapTargetCache {
    key: SnapCacheKey,
    targets: Arc<Vec<SnapTarget>>,
}
/// The single candidate resolution of the last pointer move.
///
/// [`HostController::resolve_snap`] stores the snapped point in the tool
/// preview; [`HostController::snap_hints_near_cursor`] then reads that stored
/// point back. Keeping the resolved candidate set here lets the hint overlay
/// reuse the move's candidates instead of walking the drawing a second time,
/// without becoming a second source for the committed point.
pub(crate) struct SnapQueryCache {
    pub(crate) key: SnapQueryKey,
    /// The point the host stored for the query: the first candidate's point, or
    /// the raw cursor when nothing was found.
    pub(crate) stored: [u64; 3],
    pub(crate) candidates: Arc<Vec<SnapCandidate>>,
}
/// The exact inputs of one snap resolution.
#[derive(Clone, PartialEq)]
pub(crate) struct SnapQueryKey {
    pub(crate) scene: SceneIdentity,
    pub(crate) document: DocumentId,
    pub(crate) space: SpaceId,
    pub(crate) cursor: [u64; 3],
    pub(crate) world_per_px_bits: u64,
    /// The aperture the candidates were resolved with: a changed
    /// `view.aperture.sizePixels` must re-resolve, not reuse a candidate set
    /// computed under the previous tolerance.
    aperture_bits: u64,
}
impl SnapQueryKey {
    pub(crate) fn new(
        drawing: &DrawingDatabase,
        document: DocumentId,
        cursor: Point3,
        world_per_px: f64,
        space: &SpaceId,
        policy: &TolerancePolicy,
    ) -> Self {
        SnapQueryKey {
            scene: drawing.scene_identity(),
            document,
            space: space.clone(),
            cursor: point_bits(cursor),
            world_per_px_bits: world_per_px.to_bits(),
            aperture_bits: policy.interaction_logical_pixels.to_bits(),
        }
    }
}
pub(crate) fn point_bits(point: Point3) -> [u64; 3] {
    [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()]
}
/// How many baked snap-target lists this thread has built.
///
/// Test-only: it makes the cache contract (one build for repeated queries on
/// the same scene) directly observable without parsing a log.
#[cfg(test)]
pub(crate) fn snap_target_build_count() -> u64 {
    SNAP_TARGET_BUILD_COUNT.with(std::cell::Cell::get)
}
/// Build the local snap targets for a drawing's model-space geometry.
///
/// [`crate::drawing_pick_items`] expands `INSERT`s and returns each item's
/// geometry in its **own local** coordinates plus the accumulated world
/// transform; the snap engine has no transform parameter, so the transform is
/// baked into the geometry with [`transform_geometry`]. An item whose kind this
/// build cannot transform exactly (shape, opaque, compound) is **skipped**, never
/// snapped at a wrong location; a top-level entity carries the identity
/// transform and is passed through unchanged. A `SPLINE` **is** baked exactly
/// (a NURBS is affinely invariant, so its control points transform without
/// refitting), and `TEXT` is placed by its similarity limit; both snap to their
/// sampled points.
///
/// Every expanded item is presented in **world model space** (block children
/// are inlined by their composed transform), so all targets are tagged
/// [`SpaceId::Model`]. The precision mirrors the source: a spline's snap points
/// come from a fixed sample set ([`Precision::Approximate`]), a vendor proxy
/// cache's points come from a derived display snapshot
/// ([`Precision::Approximate`], no stated bound), analytic kinds are
/// [`Precision::Analytic`], and a body reports its own
/// [`BodyDisplay::precision`](cad_domain::BodyDisplay::precision). A non-body
/// target keeps the pick item's [`GeometrySource`], so a direct display mesh or
/// a vendor proxy cache is not relabelled as analytic.
pub(crate) fn snap_targets_for(drawing: &DrawingDatabase, document: DocumentId) -> Vec<SnapTarget> {
    let identity = Transform3::identity();
    crate::drawing_pick_items(drawing, document)
        .into_iter()
        .filter_map(|item| {
            let geometry = if item.transform == identity {
                item.geometry
            } else {
                match transform_geometry(&item.geometry, &item.transform) {
                    Ok(world) => world,
                    // A kind this build cannot bake exactly contributes nothing
                    // rather than a snap at an un-transformed location.
                    Err(_) => return None,
                }
            };
            Some(body_aware_target(
                drawing,
                item.source,
                item.geometry_source,
                geometry,
            ))
        })
        .collect()
}
/// Build one target, deriving body provenance and the display-edge gate.
///
/// A non-body keeps the pick item's geometry source ([`GeometrySource`]) instead
/// of collapsing to the [`SnapTarget::new`] `Analytic` default: a `Mesh` pick is
/// a `DirectMesh`, and a vendor-backed analytic stand-in is a `ProxyCache`. Its
/// [`Precision`] follows that source: a spline is sampled
/// ([`Precision::Approximate`]), and so is a proxy cache (a synthesized stand-in
/// drawn from a display snapshot cannot claim analytic accuracy); every other
/// non-body kind stays [`Precision::Analytic`]. A `Body3d` overrides that with
/// its own provenance: `KernelMesh` only when the body has an exact B-rep,
/// `DirectMesh` otherwise, plus its display precision (never a hardcoded
/// `Analytic`). Body-edge snapping stays limited to the SKP display carriers
/// that actually store real visible edges. ACIS and every other body stay
/// edge-snap disabled: their display cache is a tessellation, not a stored edge
/// set.
pub(crate) fn body_aware_target(
    drawing: &DrawingDatabase,
    source: SelectionRef,
    geometry_source: GeometrySource,
    geometry: SemanticGeometry,
) -> SnapTarget {
    let SemanticGeometry::Body3d(body) = &geometry else {
        let precision = match (&geometry, &geometry_source) {
            (SemanticGeometry::Spline { .. }, _) => Precision::Approximate { error_bound: None },
            // A proxy cache is a derived analytic stand-in, not the source
            // document's own analytic geometry: no bound is known for its
            // sampling, so `Approximate { error_bound: None }` is the most it
            // may claim.
            (_, GeometrySource::ProxyCache) => Precision::Approximate { error_bound: None },
            _ => Precision::Analytic,
        };
        return SnapTarget::new(geometry, source, SpaceId::Model, precision)
            .with_provenance(geometry_source);
    };
    let precision = body.display.precision.clone();
    let geometry_source = if body.is_exact() {
        GeometrySource::KernelMesh
    } else {
        GeometrySource::DirectMesh
    };
    let type_key = drawing
        .entity(source.entity)
        .map(|entity| entity.object.type_key.as_str());
    let edge_snaps = !body.display.edges.is_empty() && carrier_has_stored_edge_snaps(type_key);
    let target = SnapTarget::new(geometry, source, SpaceId::Model, precision)
        .with_provenance(geometry_source.clone());
    if edge_snaps {
        target.with_body_edge_snaps(geometry_source)
    } else {
        target
    }
}
/// Whether this entity type key is a carrier whose stored display edges are real
/// document geometry (rather than a pure tessellation).
///
/// Only the SketchUp preview carriers qualify. The predicate is feature-gated:
/// without `formats-skp` the constants do not exist, so no body is edge-snappable
/// instead of matching on a hand-copied string.
#[cfg(feature = "formats-skp")]
pub(crate) fn carrier_has_stored_edge_snaps(type_key: Option<&str>) -> bool {
    matches!(
        type_key,
        Some(key)
            if key == cad_connector_skp::SKP_MESH_TYPE_KEY
                || key == cad_connector_skp::SKP_EDGE_TYPE_KEY
    )
}
#[cfg(not(feature = "formats-skp"))]
pub(crate) fn carrier_has_stored_edge_snaps(_type_key: Option<&str>) -> bool {
    false
}
/// The cached, transform-baked targets for `drawing`/`document`.
///
/// On a key change the whole list is rebuilt; there is no partial/stale reuse.
/// The rebuild reason is always stated in the profile log (`cold`,
/// `scene_changed` or `document_changed`), so a miss is never mistaken for a
/// cache hit. Construction itself is total (untransformable items are skipped
/// by [`snap_targets_for`]), so the cache has no "unavailable" state to fall
/// back from: it either returns targets built for this exact identity or
/// rebuilds first.
pub(crate) fn cached_snap_targets(
    drawing: &DrawingDatabase,
    document: DocumentId,
) -> Arc<Vec<SnapTarget>> {
    let key = SnapCacheKey {
        scene: drawing.scene_identity(),
        document,
    };
    let profile = snap_profile_enabled();
    let lookup_started = profile.then(Instant::now);
    let cached = SNAP_TARGET_CACHE.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|cached| (cached.key, cached.targets.clone()))
    });
    if let Some((cached_key, targets)) = &cached {
        if *cached_key == key {
            if let Some(started) = lookup_started {
                eprintln!(
                    "YACR_PROFILE_SNAP snap_targets_cache mode=hit targets={} elapsed_ms={:.3}",
                    targets.len(),
                    started.elapsed().as_secs_f64() * 1000.0
                );
            }
            return targets.clone();
        }
    }
    let reason = match &cached {
        None => "cold",
        Some((cached_key, _)) if cached_key.document != document => "document_changed",
        Some(_) => "scene_changed",
    };
    let build_started = profile.then(Instant::now);
    let targets = Arc::new(snap_targets_for(drawing, document));
    #[cfg(test)]
    SNAP_TARGET_BUILD_COUNT.with(|count| count.set(count.get() + 1));
    if let Some(started) = build_started {
        eprintln!(
            "YACR_PROFILE_SNAP snap_targets_build reason={reason} targets={} elapsed_ms={:.3}",
            targets.len(),
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    SNAP_TARGET_CACHE.with(|cell| {
        *cell.borrow_mut() = Some(SnapTargetCache {
            key,
            targets: targets.clone(),
        })
    });
    targets
}
/// Validate the inputs every snap entry point shares.
pub(crate) fn validate_snap_inputs(cursor: Point3, world_per_px: f64) -> CadResult<()> {
    if !cursor.x.is_finite() || !cursor.y.is_finite() || !cursor.z.is_finite() {
        return Err(CadError::InvalidInput(
            "snap cursor must be finite".to_string(),
        ));
    }
    if !world_per_px.is_finite() || world_per_px <= 0.0 {
        return Err(CadError::InvalidInput(
            "snap world_per_px must be finite and positive".to_string(),
        ));
    }
    Ok(())
}
