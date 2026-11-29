//! ADR-0036 phase C1/C2: real exact bodies and real background booleans.
//!
//! `BOX`, `WEDGE`, `PYRAMID`, `CYLINDER`, `SPHERE`, `CONE` and `TORUS` stop
//! being named refusals. Each handler turns an explicit point payload into one
//! [`cad_kernel_adapter::PrimitiveSpec`], asks the injected
//! [`cad_kernel_adapter::SolidModeler`] for the exact body, tessellates it with
//! the existing `cad-kernel-adapter` tessellator (the modeler never builds a
//! display mesh) and commits **one** `Body3d { kind: Solid, exact, display }` row
//! with the ACIS class key `AcDb3dSolid` — one transaction, one undo step.
//!
//! `UNION`/`SUBTRACT`/`INTERSECT` (phase C2) validate at least two selected
//! bodies and start a background job; the worker folds them through the modeler
//! and the host commits the result in one transaction (see
//! [`Application::boolean_solids`] and `crate::tasks::SolidBooleanJob`).
//!
//! P-MESH-1a (ADR-0061) extends the **same three commands** to triangle meshes:
//! after the shared selection/layer/space checks, every operand is classified as
//! exact (`AcDb3dSolid`) or mesh (`Mesh`, or a `Body3d { kind: Unknown }` display
//! body). A mixed selection refuses `boolean.operand_class_mismatch`; an
//! all-mesh selection starts a `MeshJob` instead (see
//! `crate::app_drawing::mesh_solids`). The result is a new `AcDbSubDMesh` row and
//! is never exact B-rep geometry.
//!
//! # Result representability
//!
//! Before the host may commit, the folded B-rep must be **one connected,
//! non-empty shell** ([`validate_boolean_result`]). This build stores a
//! `Body3d { kind: Solid }` that way, and every later lift (`MASSPROP`, another
//! boolean) requires it. A disjoint `UNION` (a multi-lump body, two or more
//! shells) or a cavity (an extra inner shell) is refused with the stable
//! [`BOOLEAN_RESULT_NOT_SINGLE_SHELL`] reason instead of being committed: the
//! refusal happens before any staging, so the drawing, its revision and history
//! stay untouched and the operands survive.
//!
//! # Construction contract (typed payloads; no interactive prompt yet)
//!
//! AutoCAD prompts for the dimensions interactively. This carrier has no such
//! prompt in C1 (the prompt capture is a declared ADR global-scope carve-out),
//! so every construction is one typed payload and the arity/option rules are
//! enforced here. Two payload shapes are accepted:
//!
//! * [`CommandPayload::Points`] — the **explicit 3D** form below. Every point
//!   keeps its own z, so the session `ELEV` token never translates it (AutoCAD
//!   behaves the same when all three coordinates are typed).
//! * [`CommandPayload::Solid`] — the AutoCAD option constructions
//!   (`Cube`/`Center`/`Length`, `Diameter`, `2P`, `Top radius`, …). Their base
//!   points are **plan** `[x, y]` coordinates and the base plane's z is the
//!   session `ELEV` token, exactly like a plan pick — except `Center` with a
//!   corner and `SPHERE 2P`, whose AutoCAD prompts are 3D and which keep their
//!   own z. This is the consumer of `ELEV` for explicit 3D solids; see
//!   [`super::solid_spec`] for the full per-kind grammar and the declared limits
//!   (positive extents only, `+Z` axes, no `3P`/`Ttr`/`Elliptical` base).
//!
//! The explicit 3D form (unchanged from C1):
//!
//! | command | points | meaning |
//! |---|---|---|
//! | `BOX` | 2 | opposite corners; `dx, dy, dz > 0`; `origin` = min corner |
//! | `WEDGE` | 3 | base corner `p0`, base opposite corner `p1`, height point `p2`; the two base points must be coplanar in z (`wedge.base_not_coplanar` otherwise) and `dx, dy > 0`; `height = p2.z - base.z > 0`; **the tall face is at the minimum-x corner** (`x = origin.x`, the `polyhedra::wedge_brep` convention) — reversing `p0`/`p1` never moves it |
//! | `PYRAMID` | 3 | base corner `p0`, base opposite corner `p1`, apex `p2`; the base plane is `z = p0.z = p1.z` (a tilted base is refused: `pyramid.base_not_coplanar`); square base (`dx == dy`) and the apex xy over the base centre; `height = p2.z - base.z > 0` |
//! | `CYLINDER` | 3 | base centre `c`, radius point `r`, top point `t`; `radius = |r - c|` in xy `> 0`; `height = t.z - c.z > 0` |
//! | `CONE` | 3 | base centre `c`, base radius point `r`, top point `t`; `radius_bottom = |r - c|` xy `> 0`; `radius_top = |t - c|` xy (`0` is a full cone); `height = t.z - c.z > 0` |
//! | `SPHERE` | 2 | centre, radius point; `radius = |p1 - p0|` (3D) `> 0` |
//! | `TORUS` | 3 | centre `c`, major point `m`, minor point `n`; `major = |m - c|` xy `> 0`; `minor = |n - m|` (3D) `> 0`; `minor < major` |
//!
//! AutoCAD's option constructions (the [`CommandPayload::Solid`] form):
//!
//! | command | construction | payload |
//! |---|---|---|
//! | `BOX`/`WEDGE` | `Cube` | `Cube { corner, edge }` |
//! | `BOX`/`WEDGE` | `Center` + corner | `CenterPoints { center, corner }` (centred on `center`; the corner's mirror image is the opposite corner) |
//! | `BOX`/`WEDGE` | `Center` + `Cube` | `CenterCube { center, edge }` (centred on all axes) |
//! | `BOX`/`WEDGE` | `Center` + `Length` | `CenterLengths { center, length, width, height }` |
//! | `BOX`/`WEDGE` | `Length` | `Length { corner, length, width, height }` |
//! | `CYLINDER` | any base + height | `CylinderPlan { base, height }` |
//! | `CONE` | any base + `Top radius` + height | `ConePlan { base, top_radius, height }` |
//! | `SPHERE` | `Diameter` | `SphereDiameter { center, diameter }` |
//! | `SPHERE` | `2P` (3D) | `SphereTwoPoint { first, second }` |
//! | `TORUS` | any ring + tube | `TorusPlan { ring, tube }` |
//! | `PYRAMID` | `Points`, `PyramidPolygon` | the explicit square-base form and the typed regular n-gon base (reusing the `POLYGON` ring math, plus the optional `Top radius` truncation — the same authored planar B-rep with a smaller parallel top ring) are written; `Edge` (interactive pick) and base-from-existing-polygon stay absent as interactive-prompt (ADR global-scope) branches |
//!
//! Every point must be finite (`<kind>.non_finite_point`). Non-positive or
//! non-finite extents are `<kind>.degenerate_extent`; a non-square pyramid base
//! or an off-centre apex is `<kind>.invalid_base`; a cone whose top radius equals
//! its base radius is `cone.equal_radii` (that is a `CYLINDER`), and a pyramid
//! whose top radius equals its base radius is `pyramid.equal_radii` (that is a
//! straight prism); a construction
//! the kind does not take is `solid.option_not_supported`. Every refusal happens
//! before the modeler call and before any staging, so it writes nothing.
//!
//! # Carrier capability
//!
//! A carrier that links no modeler passes `None` and every one of the seven
//! refuses with `unsupported-runtime: solid-modeler`, writing nothing (no
//! revision bump, no history entry).
//!
//! **Code fact (what is wired today)**: only the Linux `native-below` session
//! injects `cad_kernel_solidcore::SolidCoreModeler` **and**, beside it, the
//! display mesher `cad_kernel_solidcore::SolidCoreTessellator` (P2.1c part 1).
//! Linux `dom-canvas`
//! (X11/XWayland — its CAD session is the wasm one in the WebView), Web
//! (wasm), Windows, macOS and Android do **not** inject either, so the seven
//! commands refuse by name there and a NURBS face stays a missing face. Whether
//! those carriers can ever host the
//! modeler is a separate, unproven question: their runtime injection/behaviour
//! is **NOT VERIFIED** (only compile/contract evidence exists), never a claim
//! that the feature works there.
//!
//! # Cancellation
//!
//! The **primitive** seam is called synchronously on the command thread with an
//! always-`false` cancellation probe: a deliberate, bounded carve-out (one
//! primitive, shape-relative tessellation, so the facet count stays ~constant
//! regardless of the dimensions). Mid-command cancellation is **not** wired for
//! the primitives (C1).
//!
//! The C2 booleans (`boolean_solids`) deliberately do **not** reuse it: they only
//! validate and snapshot here, then start a real worker job
//! (`crate::tasks::SolidBooleanJob`) with a live cancellation token
//! (ADR-0036 P1/C1). The host commits when it polls a current, non-stale result.
//!
//! # What is *not* here
//!
//! `face_sources`/`VSCURRENT` stay C3, `MASSPROP` for exact bodies is C3a
//! (`crate::app_massprop_body`), curved-operand booleans are P2 (the modeler
//! refuses them), and `3DSOLID`/`BODY` remain **entity type keys**, not AutoCAD
//! commands: the modeler advertises them in its registration, and no command
//! variant is added for them.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_utility::require_none_payload;
use crate::command_payload::SolidPrimitiveCommand;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveKind, SolidExchange, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, TessellationBudget, TessellationOutcome,
};

mod solid_body;
mod solid_modeler_unsupported;
pub(crate) use solid_body::{kernel_failure_message, solid_body, tessellation_failure};
pub(crate) use solid_modeler_unsupported::{
    boolean_operand_brep, describe_operand, invalid, op_label, op_name, validate_boolean_result,
    SOLID_TYPE_KEY,
};
pub use solid_modeler_unsupported::{BOOLEAN_RESULT_NOT_SINGLE_SHELL, SOLID_MODELER_UNSUPPORTED};
