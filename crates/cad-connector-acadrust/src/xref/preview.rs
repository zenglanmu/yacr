//! Bounded, read-only wireframe preview of one referenced drawing.
//!
//! The XREF Attach dialog shows a small line drawing of the source's model
//! space. It is derived from the **real geometry** the bounded importer
//! produces from the same source bytes the attach command reads: no thumbnail
//! is rendered, decoded or fabricated, and no guessed shape is ever added.
//!
//! The import is a temporary `ImportedDrawing` (dropped when this call returns)
//! with the same per-file byte limit and entity bound as a runtime xref load,
//! and nested external references are **not** followed (`ImportRequest::xref`
//! stays `None`; an xref block inside the source is simply not drawn). Nothing
//! is published to the open document, and no revision, undo entry or selection
//! is touched.
//!
//! # Supported geometry and ignored content
//!
//! Drawn (each becomes one path): `LINE`, `LWPOLYLINE`/`POLYLINE`
//! (`SemanticGeometry::Polyline`, including bulged segments sampled into short
//! chords), `CIRCLE` (64 segments), `ARC` and `ELLIPSE` (sampled chords), and
//! model-space `INSERT` references, which are expanded through the block table
//! with the instance transform (bounded depth and cycle cut).
//!
//! Ignored: text/MTEXT, points, hatches, dimensions, leaders, tables, meshes,
//! B-rep bodies, images, masks and every other non-linework entity; invisible
//! entities (source-baked invisible or an unloaded-xref instance) and entities
//! on off/frozen layers are skipped, as are zero-length lines, zero-radius
//! circles/arcs and degenerate polylines. `SPLINE` is not sampled in this
//! build and contributes nothing to the preview (it is reported as an explicit
//! divergence, not approximated or invented).
//!
//! # Bounds and caps
//!
//! At most [`XREF_PREVIEW_MAX_PATHS`] paths and [`XREF_PREVIEW_MAX_POINTS`]
//! total points are emitted. When the next drawable entity would exceed a cap,
//! it is dropped and `truncated` becomes `true`; the drawn count stays the real
//! number of entities represented. No drawable geometry answers `None` (the
//! dialog then shows its neutral "no preview" state).
//!
//! # Wire coordinates
//!
//! `bounds` is the real world-space `[minX, minY, maxX, maxY]` of the emitted
//! linework. Each point is normalized to `0..1` independently per axis:
//! `x = (worldX - minX) / (maxX - minX)` left to right and
//! `y = (worldY - minY) / (maxY - minY)` **bottom to top** (Y up, CAD
//! convention). The UI helper flips Y when building SVG paths. A zero-span axis
//! maps to `0.5`. Numbers are rounded to six decimal places and every emitted
//! value is finite.

use std::sync::Arc;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{BlockId, DatabaseId, DocumentId, LayerId, Point3, SemanticGeometry, Transform3};

use crate::{AcadrustImporter, ImportLimits, ImportRequest, Importer, RUNTIME_XREF_MAX_ENTITIES};
include!("xref_preview.rs");
include!("orbit_point.rs");
