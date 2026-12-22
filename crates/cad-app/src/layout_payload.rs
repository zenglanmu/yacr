//! Typed input for the 2026-11-07 layout / viewport batch.
//!
//! Kept out of `command_payload.rs` (which is already at the file-size ceiling)
//! and out of the command enum for the same reason. Every variant is an
//! **input**, never behaviour: `crate::app_layout` validates it and then reads,
//! switches space, or performs the one-transaction layout/viewport write
//! documented in [`crate::command_id::layout`].

use cad_db::{PlotRotation, PlotType};
use cad_domain::Point3;

/// One typed layout / viewport command input.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutPayload {
    /// `LAYOUT LIST`: read the paper layouts in `LayoutId` order.
    List,
    /// `LAYOUT NEW <name>`: validate the name, create the layout row and record
    /// one reversible layout patch.
    New { name: String },
    /// `LAYOUT RENAME <old> <new>`: resolve the old name, validate the new one,
    /// rename the row and record one before/after layout patch.
    Rename { old: String, new: String },
    /// `LAYOUT DELETE <name>`: unknown and last-layout refusals come first, then
    /// the layout and its plot settings are deleted in one undo step.
    Delete { name: String },
    /// `LAYOUT SET <name>`: resolve the paper layout and switch the session's
    /// active space (session state only).
    Set { name: String },
    /// `LAYOUT COPY <source> <new-name>`: duplicate one paper layout into a new
    /// row — its **viewports with their clips, `model_to_paper` scales and
    /// `layer_overrides`**, its stored `PLOTSETTINGS` row (re-keyed to the new
    /// id) and its paper-space entities (new entity ids, same draw order) — in
    /// one revision and one undo step.
    ///
    /// The geometry is copied verbatim: no viewport, clip or scale is
    /// re-derived, so a copied sheet frames exactly what the source framed. The
    /// copy never renames or re-points the source, and the source layout keeps
    /// every entity it had.
    ///
    /// `LAYOUT TEMPLATE` (import a layout from a DWT/DXF template) is **not**
    /// modelled: it is refused by name before anything is written.
    Copy { source: String, name: String },
    /// `LAYOUTMERGE <source> <target>`: move every source paper entity into the
    /// target and delete the source layout in one combined revision/undo step.
    Merge { source: String, target: String },
    /// `LAYOUTWIZARD <name> [<paper> <width> <height>] [ARRANGE <arrangement>]`:
    /// validate the name, paper numbers and arrangement, then create the layout
    /// row, its optional authored `PLOTSETTINGS` row **and** its optional
    /// arrangement viewports in one revision and one undo step.
    ///
    /// `arrangement` is the **spelling** the caller typed, exactly like
    /// `VPSCALE`'s `name`: the application resolves it against the bounded
    /// [`WizardArrangement`] set and refuses a miss by name
    /// (`layoutwizard.unknown_arrangement`), so an arrangement outside that set
    /// is never silently replaced by a default. `unavailable` carries the wizard
    /// steps this build cannot perform (plot device, plot style table, title
    /// block). They are **not** applied and are not silently dropped: the
    /// outcome reports each one with its own stable code
    /// ([`UnavailableWizardStep::code`]) while the layout is still created with
    /// the authored paper settings.
    Wizard {
        name: String,
        paper: Option<PaperSetup>,
        arrangement: Option<String>,
        unavailable: Vec<UnavailableWizardStep>,
    },
    /// `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]
    /// [AREA <kind>]`:
    /// write one authored page setup for an existing layout as one revision and
    /// one undo step.
    ///
    /// Grammar boundary: `<layout>` and `<paper>` are names — one token, or a
    /// double-quoted name when it contains spaces (a printed paper name such as
    /// `"ISO A4 (210.00 x 297.00 MM)"` is a real stored value). The width/height
    /// are millimetres. `scale` is `None` for the default `1:1`; rotation is one
    /// of the four typed quarter turns. `plot_type` is the optional trailing
    /// `AREA <layout|extents|limits|view|window|display>`: when absent the
    /// existing record's plot area is preserved (`PlotType::Layout` for a new
    /// record), and the existing record's margins are always preserved.
    PageSetup {
        layout: String,
        paper: PaperSetup,
        scale: Option<(f64, f64)>,
        rotation: PlotRotation,
        plot_type: Option<PlotType>,
    },
    /// `PSETUPIN <source-layout> <target-layout>`: copy a **stored** page setup
    /// from one layout of this drawing to another (same-drawing copy).
    ///
    /// The source must carry a stored `PLOTSETTINGS` row: the A4 fallback is
    /// never synthesized into a real record (`psetupin.no_source`). The copied
    /// record is re-keyed to the target and marked
    /// [`cad_db::PlotProvenance::Authored`].
    ///
    /// Cross-drawing import is the separate `PSETUPIN LIST <path>` /
    /// `PSETUPIN FROM <path> …` grammar ([`Self::PageSetupImportList`] /
    /// [`Self::PageSetupImport`]); it never reinterprets this same-drawing form.
    PageSetupIn { source: String, target: String },
    /// `PSETUPIN LIST <path>`: host-owned read of a source `.ymodel` archive's
    /// named page-setup library. It changes no drawing; the result is exposed
    /// through the next `cad_page_setups` read (the `import` block).
    PageSetupImportList { source: String },
    /// `PSETUPIN FROM <path> <name>... [REDEFINE]`: import named page setups
    /// from a source `.ymodel` archive into this drawing's named library.
    ///
    /// Host-owned: the host reads the source through the platform file seam,
    /// decodes it through the installed [`cad_platform::DocumentArchive`]
    /// (never a second archive implementation) and merges the rows through
    /// [`crate::PageSetupLibrary::import_from`]. An app-only carrier (no host
    /// archive/file lane) refuses by name (`psetupin.host_required`), never by
    /// faking an empty success.
    PageSetupImport {
        source: String,
        names: Vec<String>,
        redefine: bool,
    },
    /// `PAGESETUP SAVE <name> <layout>`: capture one layout's effective page
    /// setup into the drawing's **named page-setup library** under `name`.
    ///
    /// The captured fields are the layout's stored `PLOTSETTINGS` record, or the
    /// documented default page the reader reports for a layout with none. An
    /// existing name (case-insensitively) is **replaced** and moves to the
    /// newest position — that is the Plot dialog's `Add` overwrite rule — so the
    /// command is the one write both dialogs use.
    ///
    /// This is a header-only write: the layout's own record is **not** touched
    /// (that stays the typed `PAGESETUP <layout> <paper> …` form's job), and the
    /// library edit records no undo step, exactly like `LAYERSTATE SAVE`.
    PageSetupSave { name: String, layout: String },
    /// `PAGESETUP APPLY <name> <layout>`: apply one **named** page setup from
    /// the drawing's library to `layout` as its PLOTSETTINGS row and record the
    /// layout→named-setup binding (`page_setup_name = Some(name)`).
    ///
    /// The named row is a complete snapshot: every stored field, including the
    /// read-only device/style names, overwrites the layout's row (`None` clears a
    /// name the named row does not carry). One revision, one transaction and one
    /// undo step (`set_plot_settings`). An unknown name is
    /// `pagesetup.unknown_name`; an unknown layout is `layout.unknown`.
    PageSetupApply { name: String, layout: String },
    /// `PAGESETUP MODIFY <name> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`:
    /// update the named library row and propagate it to **every** layout bound to
    /// that name (case-insensitively) in one transaction and one undo step.
    ///
    /// The grammar carries paper/width/height/scale/rotation only; the entry's
    /// margins, plot type, paper units and captured device/style names are kept.
    /// An omitted scale resets to `1:1` and an omitted rotation to `0°`, exactly
    /// like the typed form. An unknown name is `pagesetup.unknown_name`; bad
    /// paper/scale numbers are `pagesetup.invalid_paper`/`pagesetup.invalid_scale`
    /// and write nothing.
    PageSetupModify {
        name: String,
        paper: PaperSetup,
        scale: Option<(f64, f64)>,
        rotation: PlotRotation,
    },
    /// `PAGESETUP RENAME <old> <new>`: rename one library entry in place.
    ///
    /// An unknown name is `pagesetup.unknown_name` and a name already used by a
    /// **different** entry is `pagesetup.name_duplicate`; the position in save
    /// order is preserved so a rename never reorders the library.
    PageSetupRename { old: String, new: String },
    /// `PAGESETUP DELETE <name>`: remove one library entry.
    ///
    /// An unknown name is `pagesetup.unknown_name` rather than a silent no-op.
    PageSetupDelete { name: String },
    /// `VPORTS <rows> <cols>`: build a real `rows * cols` viewport grid in the
    /// active paper layout as one reversible write.
    Viewports { rows: u32, cols: u32 },
    /// `VPORTS SINGLE|2 VERTICAL|2 HORIZONTAL|3 VERTICAL|3 HORIZONTAL|4 [EQUAL]`:
    /// one documented **standard** viewport configuration, resolved to the same
    /// equal-cell grid [`Self::Viewports`] writes.
    ///
    /// The configuration is a typed member of the bounded
    /// [`StandardViewportConfiguration`] set, never a free-form name: a spelling
    /// outside that set is refused by the parser before any document is touched.
    /// Named (`SAVE`/`RESTORE`/`DELETE`/`JOIN`) configurations are **not**
    /// modelled and are refused by name (see [`StandardViewportConfiguration`]).
    ViewportsConfiguration {
        configuration: StandardViewportConfiguration,
    },
    /// `VPCLIP RECT <minx> <miny> <maxx> <maxy>`: validate the rectangle and
    /// replace the clip of the targeted viewport.
    ///
    /// `viewport` is the **zero-based** `cad_db::Layout::viewports` index of the
    /// explicit-index form; `None` means "the session `CVPORT` current viewport
    /// of the active paper layout". A payload index always wins over the marker,
    /// and an index (or a stale marker) outside the viewport count is the named
    /// `vpclip.unknown_viewport` / `vpclip.current_viewport_out_of_range`
    /// refusal, never a silent redirect to the first viewport.
    ClipRect {
        min: Point3,
        max: Point3,
        viewport: Option<usize>,
    },
    /// `VPCLIP` with a **polygonal** boundary: validate the 3+ point coplanar,
    /// simple (non self-intersecting) polygon and replace the targeted
    /// viewport's clip with it.
    ///
    /// The boundary is stored verbatim in
    /// [`cad_db::PaperViewport::clip`], which is a `Vec<Point3>` polygon and
    /// therefore needs no new database field. The representation lane
    /// (`cad-representation`) resolves the same polygon as its viewport clip and
    /// limits every primitive to it, concave boundaries included, so the write is
    /// a drawable viewport and not stored-only data.
    ///
    /// `viewport` carries the same targeting contract as
    /// [`Self::ClipRect::viewport`]: `None` is the session `CVPORT` current
    /// viewport, `Some(index)` is the explicit zero-based index.
    ClipPolygon {
        points: Vec<Point3>,
        viewport: Option<usize>,
    },
    /// `MVIEW LOCK|UNLOCK [<index>]` / `MVIEW HIDEPLOT ON|OFF [<index>]` /
    /// `MVIEW ON|OFF [<index>]`: write the targeted viewport row's
    /// display-locked, hide-plot or display on/off flag.
    ///
    /// `viewport` is the zero-based `cad_db::Layout::viewports` index; `None`
    /// means the session `CVPORT` current viewport of the active paper layout
    /// (the same targeting contract as [`Self::ClipRect::viewport`]). The write
    /// goes to [`cad_db::PaperViewport::locked`] /
    /// [`cad_db::PaperViewport::hide_plot`] through one validated
    /// `set_layout_viewports` call: one revision and one undo step, and the
    /// linked `AcDbViewport` frame stays linked. A value that already matches
    /// is a named no-op (`mview.unchanged`) with no revision.
    ///
    /// The hide-plot flag is the one the plot narrow rule reads: a viewport
    /// with `hide_plot` contributes neither its model content nor its frame to
    /// `build_paper_space_plot`. `off` hides only the model content seen through
    /// the viewport; the linked frame stays visible and plots unless
    /// `hide_plot` (or the frame's layer) removes it. Options with no backing
    /// field (`SHADEPLOT`, `FIT`, `RESTORE`, `LAyer`, `OBJECT`) are named
    /// refusals in the parser, never stored guesses.
    ViewportState {
        locked: Option<bool>,
        hide_plot: Option<bool>,
        off: Option<bool>,
        viewport: Option<usize>,
    },
    /// `VPCLIP OBJECT`: replace the targeted viewport's clip boundary with the
    /// ring of one selected **closed straight-segment paper-space polyline**.
    ///
    /// This is a declared subset of the reference Object option: arcs, circles,
    /// ellipses, splines, bulged polylines and entities in another space are
    /// refused by name (`vpclip.object_*`), never approximated. The selected
    /// boundary entity is kept (the command is non-destructive). The boundary
    /// passes the same coplanar/simple/non-degenerate checks as the rectangular
    /// and polygonal forms and is written with them, including the linked
    /// frame entity's boundary geometry.
    ClipObject { viewport: Option<usize> },
    /// `VPCLIP DELETE`: a named refusal in this build.
    ///
    /// A [`cad_db::PaperViewport`] row stores exactly one current clip ring and
    /// no pre-clip rectangle to restore, so "delete the clipping boundary"
    /// would require inventing one (or adding a stored field, which would raise
    /// the archive minor). Nothing is written; the refusal code is
    /// `vpclip.delete_not_implemented`.
    ClipDelete { viewport: Option<usize> },
    /// `VPSCALE <scale>`: a standard scale name or ratio, resolved against the
    /// drawing's scale table and applied to the targeted viewport.
    ///
    /// `viewport` is the zero-based `cad_db::Layout::viewports` index; `None`
    /// means the session `CVPORT` current viewport. The explicit index always
    /// wins; both store the documented `1 / factor` paper→model diagonal and keep
    /// the model anchor of the clip centre.
    Scale {
        name: String,
        viewport: Option<usize>,
    },
    /// `LAYVPI <layer>[,<layer>...]`: resolve every name, then freeze those
    /// layers in **every viewport of the active paper layout except the current
    /// one** ([`cad_db::PaperViewport::layer_overrides`]) as one revision and
    /// one undo step. The global layer table is never written.
    ///
    /// That is AutoCAD's own `LAYVPI` default: the current viewport comes from
    /// the session `CVPORT` marker. A layout whose only viewport *is* the current
    /// one has no viewport left to freeze and refuses by name
    /// (`layvpi.no_other_viewport`) instead of freezing everywhere.
    FreezeViewportLayers { layers: Vec<String> },
    /// `LAYVPI` targeted at **one** viewport index of the active layout.
    ///
    /// This is the explicit-index form and it always wins over the `CVPORT`
    /// marker: `viewport` indexes [`cad_db::Layout::viewports`] of the active
    /// paper layout (zero-based), so a caller can still freeze the current
    /// viewport itself. The index is validated against the stored viewport count
    /// (`layvpi.unknown_viewport`).
    FreezeViewportLayersIn {
        layers: Vec<String>,
        viewport: usize,
    },
}

/// The bounded set of viewport arrangements `LAYOUTWIZARD` may create.
///
/// Every member is an **equal-cell grid** built by the same helper as `VPORTS`
/// (`grid_viewports_on_sheet` in `crate::app_layout_geometry`), i.e. the same
/// declared simple-layout geometry; this build has no per-cell sizing, so
/// AutoCAD's asymmetric Standard configurations (`Three:Right`, `Three:Above`,
/// …) are deliberately absent instead of being approximated. `(rows, cols)` in
/// [`Self::grid`] is the `VPORTS` grid that produces the same cells.
///
/// `TwoVertical` / `TwoHorizontal` name the **divider**: a vertical divider
/// produces two side-by-side cells (`1 x 2`), a horizontal divider two stacked
/// cells (`2 x 1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WizardArrangement {
    /// One full-sheet viewport (`1 x 1`).
    Single,
    /// Two side-by-side cells (`1 x 2`).
    TwoVertical,
    /// Two stacked cells (`2 x 1`).
    TwoHorizontal,
    /// Three side-by-side cells (`1 x 3`).
    ThreeVertical,
    /// Three stacked cells (`3 x 1`).
    ThreeHorizontal,
    /// A `2 x 2` grid of four cells.
    Four,
}

impl WizardArrangement {
    /// Every supported arrangement, in the order a refusal message lists them.
    pub const ALL: [Self; 6] = [
        Self::Single,
        Self::TwoVertical,
        Self::TwoHorizontal,
        Self::ThreeVertical,
        Self::ThreeHorizontal,
        Self::Four,
    ];

    /// The `(rows, cols)` grid of this arrangement (the `VPORTS` equivalent).
    pub fn grid(self) -> (u32, u32) {
        match self {
            Self::Single => (1, 1),
            Self::TwoVertical => (1, 2),
            Self::TwoHorizontal => (2, 1),
            Self::ThreeVertical => (1, 3),
            Self::ThreeHorizontal => (3, 1),
            Self::Four => (2, 2),
        }
    }

    /// The stable spelling used by diagnostics and by the command grammar.
    pub fn name(self) -> &'static str {
        match self {
            Self::Single => "Single",
            Self::TwoVertical => "TwoVertical",
            Self::TwoHorizontal => "TwoHorizontal",
            Self::ThreeVertical => "ThreeVertical",
            Self::ThreeHorizontal => "ThreeHorizontal",
            Self::Four => "Four",
        }
    }

    /// Resolve one arrangement spelling, case-insensitively.
    ///
    /// The separator is normalized away, so `TwoVertical`, `two-vertical` and
    /// `two_vertical` are the same member. Anything else is `None`; the caller
    /// refuses it by name rather than falling back to a default.
    pub fn from_name(text: &str) -> Option<Self> {
        let normalized: String = text
            .trim()
            .chars()
            .filter(|character| *character != '-' && *character != '_')
            .collect::<String>()
            .to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|arrangement| arrangement.name().to_ascii_lowercase() == normalized)
    }

    /// The refusal sentence for a name outside [`Self::ALL`].
    pub fn unknown_name_refusal(text: &str) -> String {
        let supported: Vec<&str> = Self::ALL
            .iter()
            .map(|arrangement| arrangement.name())
            .collect();
        format!(
            "layoutwizard.unknown_arrangement: {:?} is not a LAYOUTWIZARD arrangement; this build \
             supports the equal-cell arrangements {} and nothing else",
            text,
            supported.join(", ")
        )
    }
}

/// The bounded set of **standard** viewport configurations `VPORTS` may create.
///
/// AutoCAD's Standard configurations include asymmetric cells (`Three:Left`,
/// `Four:Below`, …). This build writes every viewport through one **equal-cell**
/// grid helper, so only the symmetric arrangements below are members. An
/// asymmetric spelling is refused by the parser with
/// `vports.asymmetric_configuration_not_implemented` and writes nothing; it is
/// never approximated by the nearest equal grid.
///
/// Each member resolves to the `(rows, cols)` grid in [`Self::grid`] and is
/// written by the same `set_layout_viewports` path as `VPORTS <rows> <cols>`:
/// one revision and one undo step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardViewportConfiguration {
    /// `SINGLE`: one full-sheet viewport (`1 x 1`).
    Single,
    /// `TWO:VERTICAL`: two side-by-side cells (`1 x 2`).
    TwoVertical,
    /// `TWO:HORIZONTAL`: two stacked cells (`2 x 1`).
    TwoHorizontal,
    /// `THREE:VERTICAL`: three side-by-side cells (`1 x 3`).
    ThreeVertical,
    /// `THREE:HORIZONTAL`: three stacked cells (`3 x 1`).
    ThreeHorizontal,
    /// `FOUR:EQUAL`: a `2 x 2` grid of four cells.
    FourEqual,
}

impl StandardViewportConfiguration {
    /// Every supported configuration, in the order refusals list them.
    pub const ALL: [Self; 6] = [
        Self::Single,
        Self::TwoVertical,
        Self::TwoHorizontal,
        Self::ThreeVertical,
        Self::ThreeHorizontal,
        Self::FourEqual,
    ];

    /// The `(rows, cols)` grid of this configuration.
    pub fn grid(self) -> (u32, u32) {
        match self {
            Self::Single => (1, 1),
            Self::TwoVertical => (1, 2),
            Self::TwoHorizontal => (2, 1),
            Self::ThreeVertical => (1, 3),
            Self::ThreeHorizontal => (3, 1),
            Self::FourEqual => (2, 2),
        }
    }

    /// The documented AutoCAD spelling used in diagnostics.
    pub fn name(self) -> &'static str {
        match self {
            Self::Single => "Single",
            Self::TwoVertical => "Two:Vertical",
            Self::TwoHorizontal => "Two:Horizontal",
            Self::ThreeVertical => "Three:Vertical",
            Self::ThreeHorizontal => "Three:Horizontal",
            Self::FourEqual => "Four:Equal",
        }
    }
}

/// One `LAYOUTWIZARD` step this build cannot perform.
///
/// The wizard's printer/plotter, plot-style-table and title-block pages have no
/// implementation (and no plot device is ever opened), so the payload can only
/// name the request: the handler creates the layout with the authored paper
/// settings and reports the step with [`Self::code`], which is the refusal
/// record. Nothing about the requested device, style or block is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnavailableWizardStep {
    /// `PLOTDEVICE <name>`: printers and plot devices are not modelled.
    PlotDevice(String),
    /// `PLOTSTYLE <name>`: plot-style tables are not modelled.
    PlotStyle(String),
    /// `TITLEBLOCK <name>`: the wizard does not insert title blocks.
    TitleBlock(String),
}

impl UnavailableWizardStep {
    /// The stable diagnostic code that names this refusal.
    pub fn code(&self) -> &'static str {
        match self {
            Self::PlotDevice(_) => "layoutwizard.plot_device_not_implemented",
            Self::PlotStyle(_) => "layoutwizard.plot_style_not_implemented",
            Self::TitleBlock(_) => "layoutwizard.title_block_not_implemented",
        }
    }

    /// The spelling the caller used for the step.
    pub fn step(&self) -> &'static str {
        match self {
            Self::PlotDevice(_) => "PLOTDEVICE",
            Self::PlotStyle(_) => "PLOTSTYLE",
            Self::TitleBlock(_) => "TITLEBLOCK",
        }
    }

    /// The value the caller attached to the step.
    pub fn value(&self) -> &str {
        match self {
            Self::PlotDevice(value) | Self::PlotStyle(value) | Self::TitleBlock(value) => value,
        }
    }
}

/// The page setup of `PAGESETUP` / `LAYOUTWIZARD`.
///
/// `name` is the paper-size name the caller typed (for example `A4`); the
/// numeric fields are **positive finite** paper dimensions in millimetres. The
/// parsed setup is written to the drawing as an authored
/// [`cad_db::PlotSettingsRecord`] ([`cad_db::PlotProvenance::Authored`]), never
/// as an imported or fallback record.
#[derive(Debug, Clone, PartialEq)]
pub struct PaperSetup {
    pub name: String,
    pub width: f64,
    pub height: f64,
}
