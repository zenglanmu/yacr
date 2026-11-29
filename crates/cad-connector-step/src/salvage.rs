//! Bounded salvage for STEP topology whose only decode failure is `EDGE_LOOP`
//! continuity.
//!
//! Some AP214 producers write an `EDGE_LOOP` record whose `ORIENTED_EDGE`
//! members are listed out of sequence, sometimes with a reversed `.T.`/`.F.`
//! flag, even though the loop's *undirected* edge set is a single closed cycle.
//! `cadmpeg-codec-step` 0.6.12 requires consecutive oriented edges to meet
//! head-to-tail, so it rejects every topology root that owns such a loop with
//! `topology.root-rejected: ... edge loop continuity #NNN missing or
//! unresolved` and transfers no face at all.
//!
//! This module is a deliberately narrow, line-oriented pre-pass over the
//! original Part 21 text. It runs only when the first decode produced no face
//! *and* the report carries an `edge loop continuity` root rejection. For every
//! syntactically complete, single-line `EDGE_LOOP` whose oriented edges all
//! resolve to `ORIENTED_EDGE` → `EDGE_CURVE` records, it finds a closed
//! traversal that uses each edge exactly once, then rewrites only that loop's
//! id list and the orientation flags that must flip. Every other byte and every
//! line ending is preserved; a loop that is not a single closed traversal is
//! left untouched.
//!
//! Establishing continuity is not enough: `cadmpeg-tessellate` only treats a
//! loop as an outer boundary when its signed area is positive in the face's
//! surface frame (a clockwise loop becomes a hole, and a face with only holes
//! is refused). The same pass therefore resolves `ADVANCED_FACE` /
//! `FACE_OUTER_BOUND` / `FACE_BOUND` / `PLANE` / `AXIS2_PLACEMENT_3D` /
//! `DIRECTION` / `VERTEX_POINT` / `CARTESIAN_POINT` references, computes the
//! traversal's Newell normal from the `EDGE_CURVE` endpoint vertices, and
//! reverses the traversal when its sign disagrees with the plane normal and the
//! bound's outer/hole role. Loop behaviour is `sign(N · effective_normal) ==
//! (outer_bound == bound_orientation)` where `effective_normal = face_sense *
//! plane_axis` (this is exactly `cadmpeg-tessellate`'s `orientation = face_sense
//! * carrier.normal_sign` with `normal_sign == 1` for a `PLANE`; `EDGE_CURVE`
//! `same_sense` cancels out of the mapping).
//!
//! The rewritten bytes are decoded again; if that still yields no face (or
//! fails), the original decode result is returned so the ordinary
//! [`crate::NO_BREP_FACES`] refusal remains honest.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Cursor;

use cadmpeg_codec_step::StepCodec;
use cadmpeg_ir::report::decode::DecodeReport;
use cadmpeg_ir::{Codec, DecodeOptions, DecodeResult};

mod find_cycle;
mod loop_repair;
mod split_args;
pub(crate) use find_cycle::{
    add, cross, dot, find_cycle, finite3, matching_paren, negate, orientation_decision, parse_line,
    resolve_plane_axis, vertex_pair,
};
pub(crate) use loop_repair::{
    decode, decode_once, has_loop_continuity_loss, normalize, BoundRef, EdgeLoop, FaceRef,
    LoopRepair, OrientedEdge, Parsed, Span,
};
pub(crate) use split_args::{
    parse_bool, parse_ref, parse_ref_list, parse_vec3, push_trimmed, split_args,
};
