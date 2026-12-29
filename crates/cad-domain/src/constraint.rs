//! Persisted 2D sketch constraints (`tables/constraints.json`, minor 33; axis/coordinate
//! dimension rows take minor 34).
//!
//! One row is a relation over whole entity ids, not solver variables: the
//! solver rebuilds its point vector from the current geometry on load. This keeps
//! the table resolution-independent and makes it survive undo/redo of geometry.
//!
//! First slice: the geometric relations over LINE entities plus driving length,
//! two-line angle and CIRCLE/ARC radius/diameter. A row is strict (no unknown
//! keys, bounded table) and an absent table is an empty relation set.
//!
//! `concentric` (two CIRCLE/ARC centers share a location) and `distance` (an
//! aligned driving distance between two points) are additive `kind` values in
//! the same row shape, so they keep the existing `.ymodel` minor instead of
//! introducing a new field or table.
//!
//! `tangent` (one LINE and one CIRCLE/ARC, or one LINE and one ELLIPSE) is an
//! additive `kind` value in the same row shape, but an older reader refuses
//! the unknown token instead of dropping the relation, so a document carrying
//! one is stamped `.ymodel` minor 86. Its optional `value` is the stored side
//! (`+1.0` or `-1.0`; a `None` value is a legacy row whose side the solver
//! derives from the current geometry on every solve). Because a pre-90 reader
//! refuses a `value` on a non-dimensional row, a document carrying a valued
//! `tangent` row is stamped `.ymodel` minor 90. A `tangent` row whose curve is
//! an ELLIPSE takes `.ymodel` minor 94: pre-94 readers map `tangent` only as a
//! LINE with a CIRCLE/ARC and refuse the ELLIPSE target when they rebuild the
//! solve model. The ELLIPSE is a constant supporting curve; the tangency point
//! along the line is not stored.
//!
//! `midpoint` (one POINT and one LINE or ARC, `[point, curve]`) and `symmetric` (two
//! POINTs mirrored about one LINE, `[point1, point2, line]`, two LINEs
//! mirrored about an axis LINE, `[line1, line2, axis]`, or two CIRCLE/ARC
//! entities mirrored about an axis LINE, `[radial1, radial2, axis]`, with the
//! two radii driven equal) are additive `kind` values in the same row shape;
//! because an older reader refuses the unknown token, a document carrying
//! either is stamped `.ymodel` minor 87. A `symmetric` row over three LINEs
//! takes `.ymodel` minor 92 (pre-92 readers only map the
//! two-POINTs-and-one-LINE form), and a `symmetric` row naming a CIRCLE/ARC
//! takes `.ymodel` minor 93 (pre-93 readers have no center/radius symmetry
//! primitive). Neither row stores a value: the solver derives every anchor
//! from the current geometry. A `midpoint` row whose curve is an ARC takes
//! `.ymodel` minor 95: a pre-95 reader solves midpoint only for a LINE and
//! refuses the ARC target when it rebuilds the solve model. The POINT lands on
//! the arc's mid-sweep point (`start + sweep / 2`); the arc sweep is not
//! constrained and a CIRCLE has no midpoint.
//!
//! `fix` (one LINE, POINT, CIRCLE or ARC) is an additive `kind` value whose
//! target geometry lives in the additive `fixed` array (`[x1, y1, x2, y2]` for
//! a LINE, `[x, y]` for a POINT, `[cx, cy, r]` for a CIRCLE/ARC). Because an
//! older reader refuses both the unknown token and the unknown row key, a
//! document carrying a `fix` row is stamped `.ymodel` minor 88. `fixed` is
//! written on every `fix` row and omitted on every other kind, so an absent
//! key decodes to an empty array and existing rows keep their exact JSON.
//!
//! `pierce` (one POINT and one LINE/CIRCLE/ARC/ELLIPSE, `[point, curve]`) is an
//! additive `kind` value in the same row shape: the point lies on the line, on
//! the supporting circle, on the **arc segment** (the sweep is clamped to the
//! nearer endpoint outside the sweep) or on the **XY ellipse arc segment**
//! (the same sweep clamp, minor 97). Because an older reader refuses the
//! unknown token, a document carrying a `pierce` row is stamped `.ymodel`
//! minor 89; a `pierce` row naming an ELLIPSE takes minor 97 (a pre-97 reader
//! solved the supporting ellipse without clamping the sweep, so a point
//! outside the ellipse sweep could be stored on the full support ellipse),
//! and a `pierce` row naming an ARC takes minor 96 (a pre-96 reader solved the
//! supporting circle without clamping the sweep). The row stores no value:
//! the solver derives the curve geometry on every solve. A partial ellipse
//! (`sweep < 2π`) now clamps its sweep; a full ellipse (`|sweep| = 2π`) keeps
//! the previous supporting-ellipse result.

use serde::{Deserialize, Serialize};
use serde_json::Value;
include!("constraint_cap.rs");
include!("concentric_distance.rs");
