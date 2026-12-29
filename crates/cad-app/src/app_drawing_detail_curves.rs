//! Model-XY helpers for the `DETAILVIEW` copies of model CIRCLE, ARC, ELLIPSE,
//! SPLINE and POINT geometry.
//!
//! A CIRCLE wholly inside the detail boundary with a float margin
//! (`circle_fully_inside`, `1e-6`), or an ARC whose arc segment lies inside
//! with the same margin (`arc_fully_inside`), is copied as the exact
//! `Circle`/`Arc` entity (original center, normal, radius, start and sweep;
//! only id, `DETAIL_<id>` layer and draw order change). An ARC is tested as
//! its segment and falls back to the whole-circle test for a full turn;
//! circle and rectangle boundaries are exact, ellipse/polygon sample
//! conservatively. An exact copy adds no line segment and is not counted by
//! `Copies::curves`.
//!
//! Any other CIRCLE/ARC is sampled as clipped chords: 64 chords for a CIRCLE
//! (`CIRCLE_SEGMENTS`, `2π k / 64`, closing back to point 0), and along a
//! signed `sweep` for an ARC with `ceil(|sweep| / 2π * 64)` chords clamped to
//! `2..=256` (a full turn is the 64-chord loop). Chords are clipped by
//! `clip_segment`; the inside pieces become LINE copies reported by
//! `drawing.detail_approx`.
//!
//! An ELLIPSE source is handled only in the model XY plane (normal parallel to
//! ±Z within `1e-9`, major axis in XY with `|major_axis.z| <= 1e-9`); other
//! planes and non-finite/non-positive parameters (or `|sweep| <= 1e-9`) are
//! skipped. Parameterisation: `center + major_axis cos t + minor_dir *
//! |major_axis| * ratio sin t`, `minor_dir = normalize(cross(normalize(normal),
//! normalize(major_unit)))` with the shared `ellipse_minor_direction`
//! fallback; `sweep >= TAU - 1e-12` is the whole ellipse. An ellipse (or arc)
//! is exact when conservative samples of its range (128 per turn, at least 16
//! for an arc, endpoints included) stay strictly inside with the `1e-6`
//! margin; otherwise it is sampled as chords (64 per full ellipse,
//! `ceil(|sweep| / 2π * 64)` clamped to `2..=256`) and counted by
//! `Copies::curves` when it contributes a line.
//!
//! A SPLINE source is handled only in the model XY plane (`|z| <= 1e-9` for
//! control and sampled points); other planes are skipped. The definition is
//! validated by `cad_geometry::NurbsCurve::new` (invalid data/degree/weights
//! skipped) and sampled adaptively (`discretize`, chord tolerance `1e-4` of
//! the control-net diagonal, at least `1e-9`, at most 512 segments, minimum
//! 8; a closed spline's first sample is appended when the ends differ). All
//! samples inside with the `1e-6` margin means an exact copy (closed flag
//! kept), else clipped chords counted by `Copies::curves`. The finite-sample
//! test can miss an excursion between samples (same conservative boundary as
//! circle/arc/ellipse).
//!
//! A POINT is copied as an `AcDbPoint` when it lies inside or on the boundary
//! (`Boundary::contains_point`). Curves use the model XY plane: the center's
//! `(x, y)` and the radius (the entity `normal` is not projected).
//!
//! `add_model_sources` expands `Body3d` sources like `DRAWVIEW`
//! (`expand_source_with_stats`, exact B-rep edges only, no display fallback). Body
//! CIRCLE/ARC edges in the model XY plane (a −Z ARC is re-expressed in the +Z
//! frame) follow the rules above; body CIRCLE/ARC edges in other planes are
//! projected onto model XY as sampled polylines clipped by the boundary
//! (`Copies::add_sampled_curve`, counted once by `Copies::curves` when at
//! least one chord survives); body LINEs clip by their XY projection, so a
//! vertical edge contributes nothing.

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    CadError, CadResult, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use cad_geometry::{NurbsCurve, TessellationParams};

use super::app_drawing_detail::{point_at, Boundary, DetailViewInput};
use crate::app_drawing_view::fit_transform;
include!("circle_segments.rs");
include!("arc_fully.rs");
include!("exact_entity.rs");
