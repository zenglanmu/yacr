//! `BALLOON` shape outlines and the exact outline/leader-rim intersection.
//!
//! Every shape is a static paper outline in the same half-extent `R` as the
//! default circle. Square vertices sit at 45° + k·90° (axis aligned), triangle
//! vertices at 90° + k·120° (apex up), hexagon vertices at k·60° (flat top)
//! diamond vertices at k·90°, pentagon vertices at 90° + k·72° (regular
//! pentagon, point up), and the right-pointing flag triangle has vertices
//! `(x−R, y−R) → (x+R, y) → (x−R, y+R)`. The swallowtail flag spans `±R` in
//! both axes with a concave notch at `(x + 0.55·R, y)`. Polygon outlines are
//! closed paper `LINE` cycles on layer 0 in the symbol band. A leader starts
//! where the ray from the centre to the target meets the outline: the regular
//! polygons use the ray direction `theta` and the nearest edge normal `phi`,
//! with reach `r = R·cos(π/n) / cos(theta - phi)` (the circle keeps `R`), and
//! the flag and flag triangle intersect the ray with each edge, keeping the
//! nearest positive hit. The circular split line is a circle with one
//! horizontal diameter `LINE` through the centre and keeps the same `R` rim.
//! The box is a rectangle centred at `(x, y)` with half-width `R` and
//! half-height `R/2` that also intersects every edge with the same ray test.
//! The square split line keeps the axis-aligned square (half-extent
//! `R/√2`) and adds one horizontal `LINE` across its centre; its rim is the
//! same regular-square rim as `Square`.
//! The square circle inspection keeps that axis-aligned square outline and
//! adds its inscribed circle (centre `(x, y)`, radius `R/√2`); its rows are
//! the four outline `LINE` rows, then the circle, then the item `TEXT`, and
//! its leader rim is that inscribed circle.
//! `R` is 5 mm without a `SIZE` tail, `SIZE <mm> / 2` for a fixed millimetre
//! diameter and `max(2.5, digits·3.0·0.7/2 + 1.0)` for `SIZE TIGHT` (the same
//! digit estimate as the borderless text box).
//! `None` draws only the centred item `TEXT`; `Underline` draws that text plus
//! one horizontal `LINE` along the bottom of the text box. Their leader rim
//! is the invisible text box around the digits: half-width
//! `max(1.0, digits·3.0·0.7/2 + 1.0)` and half-height `3.0/2 + 1.0`, solved by
//! the same edge-by-edge nearest-hit ray test.

use cad_db::DbEntity;
use cad_domain::{CadError, CadResult, LayoutId};

use crate::app_drawing_symbols::{centered_text, circle, line, SYMBOL_ORDER, SYMBOL_TEXT_HEIGHT};
use crate::app_drawing_symbols_leader::{paper_line_at, SYMBOL_LEADER_MIN_DISTANCE};
use crate::{BalloonShape, BalloonSize};
include!("balloon_radius.rs");
include!("wrap_angle.rs");
