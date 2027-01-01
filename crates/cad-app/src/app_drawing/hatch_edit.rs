//! `HATCHEDIT` / `-HATCHEDIT` (AutoCAD 2026): the declared typed-option subset.
//!
//! AutoCAD's HATCHEDIT opens a dialog (or `-HATCHEDIT` prompts) and edits one or
//! more hatch/fill objects. This build has no Hatch Edit dialog, so the option is
//! typed as part of the command line (`HATCHEDIT STYLE OUTER`,
//! `HATCHEDIT COLOR 30`, `HATCHEDIT RECREATEBOUNDARY`, …) and carried in
//! [`CommandPayload::HatchEdit`](crate::CommandPayload::HatchEdit). The current
//! selection is the rest of the input: **one or more** directly addressable
//! `AcDbHatch` entities, all in the same space (model space or one paper
//! layout).
//!
//! Implemented options:
//!
//! * `STYLE IGNORE|OUTER|NORMAL` — the DXF group 75 island-detection style;
//! * `ANGLE` / `SCALE` / `PATTERNTYPE` — the pattern properties (pattern fill
//!   only for angle/scale);
//! * `PATTERN <name>` — replace the fill with the named built-in `.pat` library
//!   pattern, keeping the hatch's stored pattern angle/scale/`double` and
//!   recording DXF group 76 as `Predefined` (`1`, what the HATCH creation path
//!   writes for the same library name). Pattern fill only: a solid/gradient fill
//!   is `hatchedit.pattern_requires_pattern`. The name set is the one
//!   [`super::hatch_pattern::PatternLibrary`] table (the `.pat` loader pinned to
//!   `cad_domain::hatch::predefined_patterns`), matched ASCII
//!   case-insensitively; an unknown name is `hatchedit.unknown_pattern` and a
//!   missing name is `hatchedit.needs_pattern_name`;
//! * `PATTERNFILE <path.pat> [<name>]` — the same edit from a **user** `.pat`
//!   file, parsed by that same [`super::hatch_pattern::PatternLibrary`] reader and
//!   recording group 76 as `Custom` (`2`, the DXF classification of a user-file
//!   pattern). The host read the text (the payload carries it, see
//!   [`crate::PatternFileText`]), so this command never touches the filesystem; a
//!   payload without the text is `hatchedit.pattern_file_not_read`. With no name
//!   the file must hold exactly one pattern (`hatchedit.pattern_file_ambiguous`
//!   otherwise); with a name the file is searched first and the built-in table
//!   second, and a name in neither is `hatchedit.unknown_pattern` naming both
//!   sources;
//! * `SOLID` / `GRADIENT` — the fill variant;
//! * `COLOR <aci>` / `COLOR BYLAYER` — the entity display colour;
//! * `TRANSPARENCY <percent>` / `TRANSPARENCY BYLAYER` — the entity opacity
//!   (`0..=90` percent transparent, DXF/AutoCAD's entity bound);
//! * `LAYER <name>` — the owning drawing layer;
//! * `ORIGIN <x> <y>` — move the pattern origin (pattern fill only). The value is
//!   a hatch-plane displacement of the pattern's definition rows, because
//!   neither the DXF nor the DWG HATCH record has a dedicated origin group: both
//!   store the phase in each row's base point (groups 43/44), which export
//!   rewrites. `ORIGIN 0 0` is therefore the file's own origin, and the display
//!   (pattern lines and dash phase) is rebuilt from the domain constructor;
//! * `DRAWORDER BEHIND|FRONT|BOUNDARY` — draw order within the hatch's space
//!   (model space or its paper layout; `BOUNDARY` is a named refusal: there is
//!   no boundary record);
//! * `RECREATEBOUNDARY` — one closed polyline per stored loop;
//! * `SEPARATE` — split a multi-loop hatch into one hatch per loop;
//! * `ADDBOUNDARIES` / `REMOVEBOUNDARIES` — edit the stored loop set from the
//!   selected closed entities (see below).
//! * `ASSOCIATE` / `DISASSOCIATE` — edit the recorded boundary association.
//!   `DISASSOCIATE` clears the record on every selected hatch (one transaction);
//!   `ASSOCIATE` rebuilds the record for exactly one selected hatch from the
//!   other selected closed boundary entities, matching each converted boundary
//!   loop against the hatch's stored loops by points + bulges (`1e-9`). A
//!   source that matches no stored loop is `hatchedit.associate_no_match`: the
//!   command records provenance and never rewrites the boundary geometry (use
//!   `ADDBOUNDARIES` first). The internal-point form is not modelled; the
//!   pre-selection hatch + boundary entities is the declared project form.
//!   `LINE`/`ARC` sources are converted with the same stitcher and session
//!   `HPGAPTOL` tolerance as `ADDBOUNDARIES`, so a stored loop created from a
//!   bridged chain is re-associated from those same edges (a bridge segment is
//!   never a source; `HPGAPTOL 0` makes an open chain `hatch.boundary_open`).
//!
//! Named refusals (global scope, before the selection is read): `ANNOTATIVE`
//! (`hatchedit.annotative_unsupported`). `PATTERN <name>` resolves its name
//! against the built-in `.pat` library there too: an empty name is
//! `hatchedit.needs_pattern_name`, an unknown name is
//! `hatchedit.unknown_pattern` (with the accepted names), and both write
//! nothing. A `.pat` file that does not parse is `hatchedit.pattern_file_invalid`
//! (the parser's own refusal and the path in the detail). A Solid/Gradient fill
//! is the per-target `hatchedit.pattern_requires_pattern` refusal for
//! `PATTERN`/`PATTERNFILE`, and `hatchedit.not_pattern` for
//! `ANGLE`/`SCALE`/`ORIGIN`.
//!
//! `ADDBOUNDARIES` / `REMOVEBOUNDARIES` use the pre-selection model: the
//! selection must hold exactly **one** hatch (the target) plus one or more
//! boundary entities on that hatch's plane: closed `Polyline`/`Circle`/full
//! `Ellipse` shapes and `LINE`/`ARC` edges. Closed sources are converted with
//! the same `HATCHSETBOUNDARY` projection (`annot_batch::hatch::boundary_loop`),
//! so a non-coplanar or unsupported shape is refused by that code. `LINE`/`ARC`
//! sources are chained by the creation path's stitcher with the session
//! `HPGAPTOL` gap tolerance: free endpoints within it are bridged by straight
//! segments (bulge `0`, never a source entity); a chain left open or bridged
//! into a self-intersecting or degenerate loop is refused by the creation
//! path's own named errors with zero writes, and `HPGAPTOL 0` (default) bridges
//! nothing. A successful run that bridged gaps appends `hatch.gap_bridged`
//! (command `HATCHEDIT`). `ADDBOUNDARIES` appends the converted loops;
//! `REMOVEBOUNDARIES` removes the stored loops that match a converted loop by
//! **points + bulges** (`1e-9` tolerance, flags and source edges ignored) and
//! refuses when nothing matches or when the last loop would go. The rebuilt set
//! goes through `HatchGeometry::new` (constructor validation: duplicate/crossing
//! rings are `hatchedit.*_boundaries_invalid`), keeping the hatch plane, style,
//! fill, seeds, pixel size and pattern type.
//!
//! The edit rebuilds hatch geometry through the domain constructor
//! (`HatchGeometry::from_import` / `with_style_and_fill`) from the stored loops,
//! plane, style, seeds and pixel size — the display is never hand-edited — and
//! writes every target in **one transaction / one undo step**. A run that
//! changes nothing is the named `hatchedit.unchanged` outcome with no
//! transaction.
//!
//! Full contract: [`crate::command_id::hatchedit`].

use super::*;

use super::hatch_edit_draw_order::{behind_all_orders, front_all_orders, next_space_order};
use super::hatch_edit_labels::option_label;
use super::hatch_edit_pattern_file::{resolve_file_pattern, PatternChoice};
use super::hatch_edit_pattern_name::resolve_builtin_pattern;
use super::hatch_parameters::default_gradient;
use super::hatch_utilities::loop_world_ring;
use crate::{HatchDrawOrder, HatchEditOption};
use cad_db::{DbEntity, DrawingDatabase, EntityColor, EntityRenderAttributes, EntityTransparency};

#[path = "hatch_edit_commit.rs"]
mod commit;
#[path = "hatch_edit_plan.rs"]
mod plan;
include!("refusal_invalid.rs");
