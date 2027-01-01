// file-size-exempt: single const data table exceeds the limit; splitting requires restructuring the table
// The typed-argument grammar `gating.ts` exposes as `ARGUMENT_COMMANDS`, split
// verbatim into a sibling module when the batch tables pushed the parent past the
// 1000-line code gate. Nothing here decides anything by itself: every predicate
// is a local syntax aid; the host stays the authority for semantics.
// The clip-family predicates (`CLIP`/`XCLIP`) live in `argument-clip-grammar.ts`,
// so the two clip
// grammars sit side by side and this table stays inside the code-size gate. The
// `HATCHEDIT` option grammar lives in `argument-hatchedit.ts` for the same reason,
// the `COLOR`/`-COLOR` token grammar in `argument-color-grammar.ts` (one predicate
// shared by both spellings), and the MULTILEADER/`SSX`/record grammars in
// `argument-{mleader,selection,record}-grammar.ts`. The `LINETYPE`/`MLINE`/
// `LAYOUT`/`TABLEEXPORT` shapes — plus the quote-aware tokenizer they share with
// `RENAME` live in `argument-extras-grammar.ts`.
import { CONSTRAINT_ARGUMENT_COMMANDS } from './argument-constraint-grammar.ts';
import { ASSEMBLY_ARGUMENT_COMMANDS } from './argument-assembly-grammar.ts';
import { DASH_INSERT_ARGUMENT_COMMANDS } from './argument-dash-insert-grammar.ts';
import { DASH_XREF_ARGUMENT_COMMANDS } from './argument-dash-xref-grammar.ts';
import { DESIGN_CENTER_INSERT_ARGUMENT_COMMANDS } from './argument-design-center-grammar.ts';
import { DRAWING_SHEET_ARGUMENT_COMMANDS } from './argument-drawing-sheet-grammar.ts';
import { EXPORT_ARGUMENT_SPEC } from './argument-export-grammar.ts';
import { WBLOCK_ARGUMENT_COMMANDS } from './argument-wblock-grammar.ts';
import { BLOCK_EDIT_ARGUMENT_COMMANDS } from './argument-block-edit-grammar.ts';
import { SPLINEDIT_ARGUMENT_COMMANDS } from './argument-splinedit-grammar.ts';
import { GEOGRAPHICLOCATION_ARGUMENT_COMMANDS } from './argument-geographiclocation-grammar.ts';
import { DIM_ARC_JOG_ARGUMENT_COMMANDS } from './argument-dim-arc-jog-grammar.ts';
import { NEWVIEW_ARGUMENT_SPEC } from './argument-newview-grammar.ts';
import { BOM_ARGUMENT_COMMANDS, MECHANICAL_DRAWING_ARGUMENT_COMMANDS } from './argument-bom-grammar.ts';
import {
  isPositiveDecimal, isSignedDecimal, tokens,
} from './argument-clip-grammar.ts';
import { isHoleArgument } from './argument-hole-grammar.ts';
import { isLoftArgument } from './argument-loft-grammar.ts';
import { isInterferenceCheckArgument } from './argument-interference-grammar.ts';
import { isExtrudeCutArgument } from './argument-extrudecut-grammar.ts';
import {
  isMLeaderAlignArgument, isMLeaderStyleArgument, isMLeaderEditArgument, isMlEditArgument, isToleranceArgument,
} from './argument-mleader-grammar.ts';
import {
  isBalloonArgument, isBalloonStackArgument, isDashParametersArgument, isDatumFeatureArgument, isGeomTolArgument,
  isHoleCalloutArgument, isRevisionArgument, isSurfaceFinishArgument,
  isDesignTablePathArgument, isLoadFamilyGeomPathArgument, isLoadFamilyPathArgument, isLoadFamilyTypeArgument,
  isLinkIfcPathArgument, isLinkRevitPathArgument, isAssemblyArgument,
} from './argument-extras-grammar.ts';
import { isAddSelectedArgument, isAliasEditArgument, isMvSetupArgument } from './argument-record-grammar.ts';
import { ACTION_RECORDER_ARGUMENT_COMMANDS } from './argument-recorder-commands.ts';
import { ATTRIBUTE_ARGUMENT_COMMANDS } from './argument-attribute-grammar.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from './argument-architecture-grammar.ts';
import { CONCEPT_ARGUMENT_COMMANDS } from './argument-concept-grammar.ts';
import { isSsxArgument } from './argument-selection-grammar.ts';
import { UCS_ARGUMENT_COMMANDS } from './argument-ucs-grammar.ts';
import { POINTCLOUD_ATTACH_ARGUMENT_COMMANDS } from './argument-pointcloud-grammar.ts';
import { isDwgPropsArgument } from './argument-drawing-properties-grammar.ts';
import { isDataExtractionPathArgument } from '../data-extraction/data-extraction.ts';
import { FIELD_ARGUMENT_COMMANDS } from './argument-field-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';
import { ARGUMENT_COMMANDS_CORE } from './argument-commands-core.ts';
import { ANNOTATION_ARGUMENT_COMMANDS } from './argument-command-annotation.ts';
import { VIEWPORT_ARGUMENT_COMMANDS } from './argument-command-viewport.ts';
import {
  isMaterialArgument, isPaintArgument, isTextStyleArgument,
} from './argument-command-predicates.ts';

// The round-9 worksharing grammar rows are appended after the link rows below
// so `ARGUMENT_COMMANDS` keeps the same order as the Rust selector table.
// They still live in `ARCHITECTURE_ARGUMENT_COMMANDS` for the grammar tests.
const {
  WORKSETS: _worksetsGrammar,
  SYNC: _syncGrammar,
  RELOADLATEST: _reloadLatestGrammar,
  OPENINGPROFILE: _openingProfileGrammar,
  OPENINGFREE: _openingFreeGrammar,
  FAMILYTYPEEDIT: _familyTypeEditGrammar,
  OPENINGPROFILESLAB: _openingProfileSlabGrammar,
  SCHEDULE: _scheduleGrammar,
  LEGEND: _legendGrammar,
  VIEWTEMPLATE: _viewTemplateGrammar,
  DESIGNOPTIONS: _designOptionsGrammar,
  PROJECTBASEPOINT: _projectBasePointGrammar,
  SURVEYPOINT: _surveyPointGrammar,
  SCOPEBOX: _scopeBoxGrammar,
  VIEWFILTER: _viewFilterGrammar,
  ROOMSEPARATOR: _roomSeparatorGrammar,
  AREABOUNDARY: _areaBoundaryGrammar,
  PROPERTYLINE: _propertyLineGrammar,
  KEYNOTE: _keynoteGrammar,
  GLOBALPARAM: _globalParamGrammar,
  SECTIONBOX: _sectionBoxGrammar,
  SCOPECROP: _scopeCropGrammar,
  ROOMTAG: _roomTagGrammar,
  KEYNOTELEADER: _keynoteLeaderGrammar,
  SPOTELEVATION: _spotElevationGrammar,
  KEYNOTEKEY: _keynoteKeyGrammar,
  SETTYPE: _setTypeGrammar,
  SPOTCOORDINATE: _spotCoordinateGrammar,
  DETAIL: _detailGrammar,
  AREATAG: _areaTagGrammar,
  SPACETAG: _spaceTagGrammar,
  SCHEDULEREFRESH: _scheduleRefreshGrammar,
  LEGENDREFRESH: _legendRefreshGrammar,
  FAMILYTYPE: _familyTypeGrammar,
  PROJECTINFO: _projectInfoGrammar,
  ASSEMBLY: _assemblyGrammar,
  ASSEMBLYDELETE: _assemblyDeleteGrammar,
  ASSEMBLYLIST: _assemblyListGrammar,
  ASSEMBLYRENAME: _assemblyRenameGrammar,
  MULLION: _mullionGrammar,
  MULLIONH: _mullionHGrammar,
  CURTAINGRID: _curtainGridGrammar,
  ASSEMBLYVIEW: _assemblyViewGrammar,
  ...ARCHITECTURE_ARGUMENTS_WITHOUT_WORKSHARING
} = ARCHITECTURE_ARGUMENT_COMMANDS;

/** The parser for the one typed-argument form a selector accepts. */
export type { ArgumentSpec } from './argument-spec.ts';

/**
 * The selectors that take a typed argument, with the **local syntax** predicate
 * for that argument.
 *
 * This is an admission aid only: the chrome decides "does this line look like a
 * command that could run" and the host stays the authority for semantics (a
 * `ZOOM 0` that slipped through would be refused by the router and recorded for
 * `cad_status.error`, never clamped). `ZOOM` mirrors the host grammar —
 * a positive decimal scale factor (`> 1` zooms in, `< 1` zooms out), `ALL` or
 * `EXTENTS` (the `FIT` framing), and the two word forms `WINDOW` / `PREVIOUS`
 * (below). `SNAPUNIT` is the session grid-snap spacing
 * sysvar and accepts the same positive-decimal shape (`25`, `0.5`, `2.5`).
 * `PDMODE`/`PDSIZE` (2026-10-26) are the drawing's POINT display-style sysvars:
 * one plain decimal each (`PDMODE 3`, `PDSIZE 2.5`), zero and negative included
 * because `PDMODE 0` (dot) and `PDSIZE 0` (viewport-relative) are the DWG
 * defaults and a negative `PDSIZE` is a viewport percentage. They change the
 * in-memory display style of the open drawing only — not undoable, and the
 * exporter writes neither — so nothing here may suggest persistence.
 * Every other selector takes no argument, so `LINE 2` and `SNAP 5` stay explicit
 * unsupported answers.
 */
export const ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  ...ARGUMENT_COMMANDS_CORE,
  ...VIEWPORT_ARGUMENT_COMMANDS,
  ...ANNOTATION_ARGUMENT_COMMANDS,
  // The 2026-11-15 audit batch: nine selectors whose host parser already took the
  // typed argument while this table had no row (shapes in `argument-*-grammar.ts`;
  // every documented model boundary is unchanged and stays the host's refusal).
  ADDSELECTED: Object.freeze({ parse: isAddSelectedArgument }),
  ALIASEDIT: Object.freeze({ parse: isAliasEditArgument }),
  MLEDIT: Object.freeze({ parse: isMlEditArgument }),
  '-MLEDIT': Object.freeze({ parse: isMlEditArgument }),
  MLEADERALIGN: Object.freeze({ parse: isMLeaderAlignArgument }),
  MLEADEREDIT: Object.freeze({ parse: isMLeaderEditArgument }),
  MVSETUP: Object.freeze({ parse: isMvSetupArgument }),
  TOLERANCE: Object.freeze({ parse: isToleranceArgument }),
  SSX: Object.freeze({ parse: isSsxArgument }),
  /**
   * `IBL [ON|OFF|1|0]`: the renderer's image-based lighting switch for PBR
   * meshes. A bare `IBL` toggles and stays on the name-only funnel (the host
   * reads the current state); the explicit forms are admitted here,
   * case-insensitively, and everything else is the shared
   * `command.unsupported` refusal before IPC. Appended last so no shipped row
   * moves.
   */
  IBL: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF', '1', '0'].includes(argument.trim().toUpperCase()),
  }),
  // `EXPORT <format>`: the typed format token (grammar in `argument-export-grammar.ts`).
  EXPORT: EXPORT_ARGUMENT_SPEC,
  '-PARAMETERS': Object.freeze({ parse: isDashParametersArgument }),
  ...ATTRIBUTE_ARGUMENT_COMMANDS,
  ...ACTION_RECORDER_ARGUMENT_COMMANDS,
  // `NEWVIEW <name>` / `NEWVIEW WINDOW <name> <x1> <y1> <x2> <y2>`: the typed
  // named-view form. Appended last so no shipped row moves.
  NEWVIEW: NEWVIEW_ARGUMENT_SPEC,
  // `PAINT <name>` and `MATERIAL <name> …` are dispatched by the concept and
  // BIM Materials trays. The host parsers already existed (`paint_grammar.rs`,
  // `material_grammar.rs`); without these rows `admitCommandText` answered
  // `command.unsupported` locally and the swatch/edit buttons never reached
  // `cad_command`. Appended last so no shipped row moves.
  PAINT: Object.freeze({ parse: isPaintArgument }),
  MATERIAL: Object.freeze({ parse: isMaterialArgument }),
  ...CONSTRAINT_ARGUMENT_COMMANDS, ...ASSEMBLY_ARGUMENT_COMMANDS,
  // The BIM architecture/framing typed forms (`WALL …`, `BEAM …`, `COLUMN …`).
  ...ARCHITECTURE_ARGUMENTS_WITHOUT_WORKSHARING,
  // The remaining concept-domain typed forms (`SCENE …`, `SHADOWS …`, `FOG …`,
  // `SOFTENEDGES …`, `MAKE2D …`, `INSERT <name>`, `BLOCK <name>`). The host
  // parsers already existed; the tray buttons were refused locally without these
  // rows, exactly like `PAINT`/`MATERIAL` before them.
  ...CONCEPT_ARGUMENT_COMMANDS,
  // `RECTANG <width>,<height>` (or space-separated): the typed rectangle
  // extents, folded by the host into the same two measurement parameters the
  // Measurements box uses. Negative values are SketchUp's opposite-direction
  // form; a bare RECTANG keeps the ordinary two-corner capture.
  RECTANG: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.split(/[,\s]+/).filter(part => part.length > 0);
      return parts.length === 2 && parts.every(part => Number.isFinite(Number(part)));
    },
  }),
  // `SCALE AXES <x> <y> <z>`: the per-axis scale of the current selection. The
  // bare SCALE stays the interactive tool; only the `AXES` form is typed.
  SCALE: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part.length > 0);
      if (parts.length !== 4 || parts[0].toUpperCase() !== 'AXES') return false;
      return parts.slice(1).every(part => Number.isFinite(Number(part)) && Number(part) > 0);
    },
  }),
  // `BALLOON <item> <x> <y> [LEADER <tx> <ty>]` /
  // `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]` / `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: the three
  // paper annotation placements. Shapes mirror
  // `drawing_arguments/symbols_argument.rs`; every semantic refusal (no
  // sheet, missing layer 0, bad item/letter/text) stays with the host.
  BALLOON: Object.freeze({
    parse: isBalloonArgument,
  }),
  // `BALLOONSTACK <x> <y> <item> ...`: stacked paper balloons; the typed
  // grammar mirrors `drawing_arguments/symbols_argument.rs`.
  BALLOONSTACK: Object.freeze({
    parse: isBalloonStackArgument,
  }),
  DATUMFEATURE: Object.freeze({
    parse: isDatumFeatureArgument,
  }),
  GEOMTOL: Object.freeze({
    parse: isGeomTolArgument,
  }),
  // `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>` / `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: the two
  // callout placements that also take a paper text tail. Shapes mirror
  // `drawing_arguments/symbols_argument.rs`; the host owns the sheet/layer/text
  // refusals and their bounds.
  SURFACEFINISH: Object.freeze({
    parse: isSurfaceFinishArgument,
  }),
  HOLECALLOUT: Object.freeze({
    parse: isHoleCalloutArgument,
  }),
  // `DYNPROMPT [0|OFF|1|ON]`: the chrome-local near-cursor prompt switch. The
  // bare word toggles on the name-only funnel; the explicit system-variable
  // values are admitted here and answered by the local selector, never the router.
  DYNPROMPT: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF', '1', '0'].includes(argument.trim().toUpperCase()),
  }),
  // `DYNMODE 0|1|2|3`: the near-cursor dynamic-input mode. The bare word is not
  // admitted (a system variable needs a value). The local selector writes the
  // same `interaction.dynMode` preference the Options dialog/file carries.
  DYNMODE: Object.freeze({
    parse: (argument: string) => ['0', '1', '2', '3'].includes(argument.trim()),
  }),
  /**
   * `SLOT <x1> <y1> <x2> <y2> <width>`: the mechanical sketch slot. Exactly
   * five finite decimals and a strictly positive width; the two centreline
   * endpoints are the host's geometry input. Appended last so no shipped row
   * moves.
   */
  SLOT: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 5 && parts.every(isSignedDecimal) && isPositiveDecimal(parts[4]);
    },
  }),
  /**
   * `MIRROR3D X|Y|Z`: reflect the selection across a world coordinate plane.
   * One axis word, case-insensitive.
   */
  MIRROR3D: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && ['X', 'Y', 'Z'].includes(parts[0].toUpperCase());
    },
  }),
  /**
   * `ROTATE3D X|Y|Z <degrees>`: rotate the selection about a world axis. One
   * axis word plus one finite signed decimal; every other arity is refused.
   */
  ROTATE3D: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2
        && ['X', 'Y', 'Z'].includes(parts[0].toUpperCase())
        && isSignedDecimal(parts[1]);
    },
  }),
  /**
   * `FEATUREDELETE <order>`: delete one feature-history entry by its
   * non-negative order. One unsigned integer token; the host owns whether that
   * order exists. Appended last so no shipped row moves.
   */
  FEATUREDELETE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && /^[0-9]+$/.test(parts[0]);
    },
  }),
  /**
   * `FEATUREREORDER <order> <new_order>`: move one feature-history entry to a new
   * order. Two unsigned integer tokens naming **distinct** positions; equal
   * values are refused locally, the rest is the host's history reordering. The
   * comparison is numeric, so `01` and `1` are the same order. Appended last so
   * no shipped row moves.
   */
  FEATUREREORDER: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 2) return false;
      // Compare as canonical digit strings (leading zeros trimmed) so `01` and
      // `1` are the same order without letting a value too large for a JS number
      // look equal to another large value.
      const from = parts[0].replace(/^0+(?=[0-9])/, '');
      const to = parts[1].replace(/^0+(?=[0-9])/, '');
      return /^[0-9]+$/.test(from) && /^[0-9]+$/.test(to) && from !== to;
    },
  }),
  /**
   * `WELDCUTLIST <x> <y>`, `SHEETLIST <x> <y>` and `MATLIST <x> <y>`: the three
   * drawing-table placements at a finite paper coordinate. Same shape for all
   * three selectors, which the host answers separately.
   */
  WELDCUTLIST: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  SHEETLIST: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  MATLIST: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  /**
   * `BOMEXPORT <path.csv>`: export the active sheet BOM to a CSV file. The whole
   * trimmed tail is the path (it may contain spaces); the host owns the write.
   */
  BOMEXPORT: Object.freeze({
    parse: (argument: string) => {
      const path = argument.trim();
      if (path === '') return false;
      if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
      return path.toLowerCase().endsWith('.csv');
    },
  }),
  /**
   * `WELDCUTLISTEXPORT <path.csv>`: export the document's derived weldment cut
   * list (the same rows the paper `WELDCUTLIST` table prints) to a CSV file.
   * The whole trimmed tail is the path (it may contain spaces and keeps its
   * typed case through `CASE_PRESERVING_ARGUMENTS`); the host owns the rows, the
   * file write and every semantic refusal. The bare selector stays admitted like
   * `BOMEXPORT` and the host refuses the text-less IPC form by name
   * (`weldcutlistexport.needs_path`), never a fabricated path.
   */
  WELDCUTLISTEXPORT: Object.freeze({
    parse: (argument: string) => {
      const path = argument.trim();
      if (path === '') return false;
      if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
      return path.toLowerCase().endsWith('.csv');
    },
  }),
  /**
   * `BIMEXPORT <path.csv>`: export every BIM component of the open document to
   * a CSV file. The whole trimmed tail is the path (it may contain spaces); the
   * host owns the write.
   */
  BIMEXPORT: Object.freeze({
    parse: (argument: string) => {
      const path = argument.trim();
      if (path === '') return false;
      if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
      return path.toLowerCase().endsWith('.csv');
    },
  }),
  /**
   * `DATAEXTRACTION <path.csv>`: export the open document's top-level INSERT
   * wide table to a CSV file. The tail is quote-aware and may contain spaces;
   * the host owns the write.
   */
  DATAEXTRACTION: Object.freeze({
    parse: (argument: string) => isDataExtractionPathArgument(argument),
  }),
  // The UCS family (`UCS`, `UCSMAN`, `PLAN`, `UCSICON`) shares one grammar
  // module. Appended last so no shipped row moves.
  ...UCS_ARGUMENT_COMMANDS,
  // `POINTCLOUDATTACH <path> [x y z [scale]]` and its dashed spelling.
  ...POINTCLOUD_ATTACH_ARGUMENT_COMMANDS,
  // `DWGPROPS TITLE <text>` / `DWGPROPS CUSTOM <name> <text>`: the persisted
  // document summary metadata write (bare DWGPROPS is the dialog selector).
  DWGPROPS: Object.freeze({ parse: isDwgPropsArgument }),
  // `MLEADERSTYLE` typed table forms; the bare word opens the style manager.
  MLEADERSTYLE: Object.freeze({ parse: isMLeaderStyleArgument }),
  // `STYLE`/`-STYLE` typed text-style table forms; bare `STYLE` opens the manager.
  STYLE: Object.freeze({ parse: isTextStyleArgument }),
  '-STYLE': Object.freeze({ parse: isTextStyleArgument }),
  // `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]`: the bounded one-line
  // placement form; bare `INSERT` keeps the point-then-name capture. Appended
  // last so no shipped row moves.
  ...DASH_INSERT_ARGUMENT_COMMANDS,
  /**
   * `EXPORTPDF <path.pdf>`: export every non-empty paper-space layout to one
   * multi-page PDF through the host file channel. The whole trimmed tail is the
   * path (it may contain spaces and keeps its typed case through
   * `CASE_PRESERVING_ARGUMENTS`). The `.pdf` extension, the non-empty layout
   * rule, a runtime with no filesystem and a failed atomic write are the host's
   * named refusals (`exportpdf.*`, `unsupported-runtime: exportpdf`); this
   * predicate mirrors only the local shape. Appended last so no shipped row
   * moves.
   */
  EXPORTPDF: Object.freeze({
    parse: (argument: string) => {
      const path = argument.trim();
      if (path === '') return false;
      if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
      return path.toLowerCase().endsWith('.pdf');
    },
  }),
  /**
   * `-XREF DETACH "<name>"...` / `-XREF RELOAD "<name>"...` /
   * `-XREF UNLOAD "<name>"...` / `-XREF BIND "<name>"...` /
   * `-XREF INSERT "<name>"...`: the host's real xref write commands. Bare
   * `-XREF` stays the read-only report, so this table only adds the typed
   * argument shape; quoting, existence, nesting, detach cascade, reload
   * re-read/rollback, unload status and undo are the host's authority.
   * Appended last so no shipped row moves.
   */
  ...DASH_XREF_ARGUMENT_COMMANDS,
  // `ADCINSERT <path> <kind> <name> [REDEFINE]`: copy one source block
  // definition and its dependencies into the current drawing, or redefine an
  // existing block with the trailing `REDEFINE` (quote-aware; the host refuses
  // a non-`BLOCK` kind by name). The typed path/name keep their case through
  // `CASE_PRESERVING_ARGUMENTS`.
  ...DESIGN_CENTER_INSERT_ARGUMENT_COMMANDS,
  /**
   * `PUBLISH PDF <path.pdf> [layout...]` publishes the selected paper-space
   * layouts, in the given order, to one multi-page PDF through the host file
   * channel; `PUBLISH DSD <path.dsd> PDF <path.pdf>` publishes only the
   * current drawing's sheets (confirmed against the open `.dwg`) from a DSD
   * sheet list. The host owns the grammar and every named refusal
   * (`publish.path`, `publish.unknown_layout`, `publish.dsd.*`, ...), so this
   * predicate admits any non-empty tail instead of turning a named host answer
   * into `command.unsupported`. Bare `PUBLISH` opens the chrome Publish Sheets
   * dialog; `-PUBLISH` is not an argument form and keeps its Wave 6 refusal.
   * Appended last so no shipped row moves.
   */
  PUBLISH: Object.freeze({
    parse: (argument: string) => argument.trim() !== '',
  }),
  // `WBLOCK <block-name> <path.dxf|path.dwg>` / `-WBLOCK …`: the typed
  // block-definition export; the interactive prompts stay a named refusal.
  // Inserted right after PUBLISH to match the Rust `ARGUMENT_SELECTORS` order.
  ...WBLOCK_ARGUMENT_COMMANDS,
  // `BEDIT <block-name>` / `-BEDIT <block-name>` and `BCLOSE SAVE|DISCARD`:
  // the bounded block-definition editor (Round 62). Inserted after WBLOCK so no
  // shipped row moves and the relative offsets from the table tail stay put.
  ...BLOCK_EDIT_ARGUMENT_COMMANDS,
  // `SPLINEDIT <option>` typed NURBS edits (the host remains the semantic
  // authority); inserted after WBLOCK to match the Rust ARGUMENT_SELECTORS.
  ...SPLINEDIT_ARGUMENT_COMMANDS,
  // `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]`: the stored document
  // georeference; inserted after SPLINEDIT to match the Rust
  // ARGUMENT_SELECTORS order.
  ...GEOGRAPHICLOCATION_ARGUMENT_COMMANDS,
  // `DIMARC` / `DIMJOGGED` typed numeric forms (the host remains the semantic
  // authority); inserted after WBLOCK to match the Rust ARGUMENT_SELECTORS.
  ...DIM_ARC_JOG_ARGUMENT_COMMANDS,
  /**
   * `BIMTABLE <x> <y>`: write one static paper BIM schedule at a finite paper
   * coordinate. Same two-decimal shape as the other paper-table selectors; the
   * host decides whether a paper sheet is active, whether the document has BIM
   * components and whether the table fits. Appended last so no shipped row
   * moves.
   */
  BIMTABLE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  // `FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]`: the typed
  // creation form of the Field dialog command. Appended last so no shipped row
  // moves; the host owns every semantic refusal.
  ...FIELD_ARGUMENT_COMMANDS,
  /**
   * `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or
   * `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`: linear or
   * circular copies of the selected model-space INSERT components. `count` is
   * the total instance count including the retained source (`2..=64`). The
   * linear offset vector must be finite and non-zero; the circular angle must
   * be finite, non-zero and at most 360 in magnitude, with finite center
   * coordinates. The host owns the selection/INSERT/transaction refusals.
   * Appended last so no shipped row moves.
   */
  COMPONENTPATTERN: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      const form = parts[0].toUpperCase();
      if (parts.length === 5 && form === 'LINEAR') {
        if (!/^[0-9]+$/.test(parts[1])) return false;
        const count = Number(parts[1]);
        if (!Number.isSafeInteger(count) || count < 2 || count > 64) return false;
        if (!parts.slice(2).every(isSignedDecimal)) return false;
        return parts.slice(2).some(part => Number(part) !== 0);
      }
      if (parts.length === 6 && form === 'CIRCULAR') {
        if (!/^[0-9]+$/.test(parts[1])) return false;
        const count = Number(parts[1]);
        if (!Number.isSafeInteger(count) || count < 2 || count > 64) return false;
        if (!isSignedDecimal(parts[2])) return false;
        const angle = Number(parts[2]);
        if (angle === 0 || Math.abs(angle) > 360) return false;
        return parts.slice(3).every(isSignedDecimal);
      }
      return false;
    },
  }),
  /**
   * `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
   * CSINK <diameter> <angle>] [THREAD <nominal>]` and its `POINT`/`FACE` forms
   * (optional `CBORE`/`CSINK` pair followed by optional `THREAD <nominal>`):
   * the grammar lives in `argument-hole-grammar.ts`; the host owns the
   * cross-value refusals. Appended last so no shipped row moves.
   */
  HOLE: Object.freeze({ parse: isHoleArgument }),
  /**
   * `REVISION ADD <description> [DATE <date>] [APPROVED <name>]` / `DELETE` /
   * `CLEAR`: the drawing revision-row editor; the grammar lives in
   * `argument-extras-grammar.ts`. The host owns every semantic refusal.
   * Appended last so no shipped row moves.
   */
  REVISION: Object.freeze({ parse: isRevisionArgument }),
  /**
   * `REVISIONTABLE <x> <y>`: write the static paper revision table at a finite
   * paper coordinate. Same two-coordinate shape as the other paper tables; the
   * host owns the paper-sheet and non-empty-revision refusals. Appended last so
   * no shipped row moves.
   */
  REVISIONTABLE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  /**
   * `SKETCHFILLET <radius>`: round the shared corner of two selected model-space
   * lines. One plain positive decimal radius; the host owns the selection,
   * geometry and tangent-length refusals. Appended last so no shipped row moves.
   */
  SKETCHFILLET: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && isPositiveDecimal(parts[0]);
    },
  }),
  /**
   * `SKETCHCHAMFER <distance> [<distance2>]`: cut the shared corner of two
   * selected model-space lines. One or two plain positive decimal distances; the
   * host owns the selection, geometry and arm-length refusals. Appended last so
   * no shipped row moves.
   */
  SKETCHCHAMFER: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length < 1 || parts.length > 2) return false;
      return parts.every(isPositiveDecimal);
    },
  }),
  ...DRAWING_SHEET_ARGUMENT_COMMANDS,
  /**
   * `MATEFLIP [<index>]`: bare flips the last session mate; the typed form takes
   * one 1-based positive integer mate index. Range/empty-session refusals stay
   * in the host (`mateflip.unknown_mate` / `mateflip.no_mate`).
   */
  MATEFLIP: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 1 || !/^[0-9]+$/.test(parts[0])) return false;
      const value = Number(parts[0]);
      return value >= 1 && value <= 4294967295;
    },
  }),
  // `DESIGNTABLEEXPORT <path.csv>`: export the design table as CSV; the whole
  // trimmed tail is the path (may contain spaces, case preserved).
  DESIGNTABLEEXPORT: Object.freeze({ parse: isDesignTablePathArgument }),
  /**
   * `LOFT [CLOSED]`: bare keeps the open loft tool; the typed form takes the one
   * case-insensitive `CLOSED` token. Selection and section-count refusals stay
   * in the host (`loft.closed_sections`).
   */
  LOFT: Object.freeze({ parse: isLoftArgument }),
  // `DESIGNTABLEIMPORT <path.csv>`: import a design-table CSV; same path tail.
  DESIGNTABLEIMPORT: Object.freeze({ parse: isDesignTablePathArgument }),
  /**
   * `EXTRUDECUT [<depth> | SYMMETRIC <total>]`: bare keeps the through-all cut;
   * one plain positive decimal depth (finite, at most 1,000,000) selects a blind
   * cut from the profile plane toward the target body, and `SYMMETRIC <total>`
   * (case-insensitive keyword) selects a centred blind cut of that total width.
   * The grammar lives in `argument-extrudecut-grammar.ts`; the selection,
   * profile plane, target side and kernel transaction stay the host's. Appended
   * last so no shipped row moves.
   */
  EXTRUDECUT: Object.freeze({ parse: isExtrudeCutArgument }),
  // Round 210: the BOM row/column/template edits (`BOMSET …` through
  // `BOMTEMPLATEDELETE`) plus the drawing/feature/datum/weldment typed lines the
  // command line used to refuse locally. Appended last so no shipped row moves.
  ...BOM_ARGUMENT_COMMANDS,
  ...MECHANICAL_DRAWING_ARGUMENT_COMMANDS,
  /**
   * `INTERFERENCECHECK [IGNOREHIDDEN]`: bare keeps the original unfiltered
   * check; the typed form takes the one case-insensitive `IGNOREHIDDEN`
   * keyword. Selection, hidden filtering and the filtered 2..=8 limit stay in
   * the host (`interference.selection`). Appended last so no shipped row moves.
   */
  INTERFERENCECHECK: Object.freeze({ parse: isInterferenceCheckArgument }),
  // `LOADFAMILY <path.rfa|rft>` / `LOADFAMILYTYPE <path.rfa|rft> <type-name>`:
  // import a Revit family's PartAtom type rows into the document's BIM
  // definitions. Appended last so no shipped row moves.
  LOADFAMILY: Object.freeze({ parse: isLoadFamilyPathArgument }),
  LOADFAMILYTYPE: Object.freeze({ parse: isLoadFamilyTypeArgument }),
  // `LINKIFC <path.ifc>` / `LINKIFCMODEL <path.ifc>` / `LINKREVIT
  // <path.rvt|rte>` / `LINKREVITMODEL <path.rvt|rte>`: link one external
  // model from a host-read user-named file. One path only, spaces and case
  // preserved. Appended last so no shipped row moves.
  LINKIFC: Object.freeze({ parse: isLinkIfcPathArgument }),
  LINKIFCMODEL: Object.freeze({ parse: isLinkIfcPathArgument }),
  LINKREVIT: Object.freeze({ parse: isLinkRevitPathArgument }),
  LINKREVITMODEL: Object.freeze({ parse: isLinkRevitPathArgument }),
  // `WORKSETS <name> [ASSIGN]` / `SYNC` / `RELOADLATEST`: the round-9
  // worksharing lines. Appended after the link rows so the table order matches
  // the Rust `ARGUMENT_SELECTORS` (the grammar objects are shared with the
  // architecture table above).
  WORKSETS: ARCHITECTURE_ARGUMENT_COMMANDS.WORKSETS,
  SYNC: ARCHITECTURE_ARGUMENT_COMMANDS.SYNC,
  RELOADLATEST: ARCHITECTURE_ARGUMENT_COMMANDS.RELOADLATEST,
  // Round-10 BIM: profile/freestanding openings and family type editing.
  // Appended after the worksharing rows so the table order matches the Rust
  // `ARGUMENT_SELECTORS`.
  OPENINGPROFILE: ARCHITECTURE_ARGUMENT_COMMANDS.OPENINGPROFILE,
  OPENINGFREE: ARCHITECTURE_ARGUMENT_COMMANDS.OPENINGFREE,
  FAMILYTYPEEDIT: ARCHITECTURE_ARGUMENT_COMMANDS.FAMILYTYPEEDIT,
  // Round-11 BIM: non-rectangular slab openings, the static schedule and the
  // static legend. Appended after the round-10 rows so the table order matches
  // the Rust `ARGUMENT_SELECTORS`.
  OPENINGPROFILESLAB: ARCHITECTURE_ARGUMENT_COMMANDS.OPENINGPROFILESLAB,
  SCHEDULE: ARCHITECTURE_ARGUMENT_COMMANDS.SCHEDULE,
  LEGEND: ARCHITECTURE_ARGUMENT_COMMANDS.LEGEND,
  // Round-12 BIM: load one Revit family/model's real geometry as a local block.
  // Appended last so no shipped row moves (the host `ARGUMENT_SELECTORS` also
  // appends `LOADFAMILYGEOM` last on its side).
  LOADFAMILYGEOM: Object.freeze({ parse: isLoadFamilyGeomPathArgument }),
  // Round-13 BIM: named view templates (`VIEWTEMPLATE SAVE|APPLY|DELETE <name>`
  // / `VIEWTEMPLATE [LIST]`). Appended after `LOADFAMILYGEOM` so the table order
  // matches the Rust `ARGUMENT_SELECTORS`.
  VIEWTEMPLATE: ARCHITECTURE_ARGUMENT_COMMANDS.VIEWTEMPLATE,
  // Round-14 BIM: design options, datum points and scope box. Appended after
  // `VIEWTEMPLATE` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  DESIGNOPTIONS: ARCHITECTURE_ARGUMENT_COMMANDS.DESIGNOPTIONS,
  PROJECTBASEPOINT: ARCHITECTURE_ARGUMENT_COMMANDS.PROJECTBASEPOINT,
  SURVEYPOINT: ARCHITECTURE_ARGUMENT_COMMANDS.SURVEYPOINT,
  SCOPEBOX: ARCHITECTURE_ARGUMENT_COMMANDS.SCOPEBOX,
  // Round-15 BIM: view filters, reference boundary lines and the keynote.
  // Appended after `SCOPEBOX` so the table order matches the Rust
  // `ARGUMENT_SELECTORS`.
  VIEWFILTER: ARCHITECTURE_ARGUMENT_COMMANDS.VIEWFILTER,
  ROOMSEPARATOR: ARCHITECTURE_ARGUMENT_COMMANDS.ROOMSEPARATOR,
  AREABOUNDARY: ARCHITECTURE_ARGUMENT_COMMANDS.AREABOUNDARY,
  PROPERTYLINE: ARCHITECTURE_ARGUMENT_COMMANDS.PROPERTYLINE,
  KEYNOTE: ARCHITECTURE_ARGUMENT_COMMANDS.KEYNOTE,
  // Round-16 BIM: global parameters, the section box, the scope-box view crop
  // and the room tag. Appended after `KEYNOTE` so the table order matches the
  // Rust `ARGUMENT_SELECTORS`.
  GLOBALPARAM: ARCHITECTURE_ARGUMENT_COMMANDS.GLOBALPARAM,
  SECTIONBOX: ARCHITECTURE_ARGUMENT_COMMANDS.SECTIONBOX,
  SCOPECROP: ARCHITECTURE_ARGUMENT_COMMANDS.SCOPECROP,
  ROOMTAG: ARCHITECTURE_ARGUMENT_COMMANDS.ROOMTAG,
  // Round-17 BIM: the leadered keynote and the spot elevation. Appended after
  // `ROOMTAG` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  KEYNOTELEADER: ARCHITECTURE_ARGUMENT_COMMANDS.KEYNOTELEADER,
  SPOTELEVATION: ARCHITECTURE_ARGUMENT_COMMANDS.SPOTELEVATION,
  // Round-18 BIM: the keynote library, the type selector and the
  // spot-coordinate annotation. Appended after `SPOTELEVATION` so the table
  // order matches the Rust `ARGUMENT_SELECTORS`.
  KEYNOTEKEY: ARCHITECTURE_ARGUMENT_COMMANDS.KEYNOTEKEY,
  SETTYPE: ARCHITECTURE_ARGUMENT_COMMANDS.SETTYPE,
  SPOTCOORDINATE: ARCHITECTURE_ARGUMENT_COMMANDS.SPOTCOORDINATE,
  // Round-19 view detail level (`DETAIL <COARSE|MEDIUM|FINE>`): the shared
  // base view command. Appended last so the table order matches the Rust
  // `ARGUMENT_SELECTORS`.
  DETAIL: ARCHITECTURE_ARGUMENT_COMMANDS.DETAIL,
  // Round-20 BIM: the static area-tag and space-tag annotations. Appended
  // after `DETAIL` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  AREATAG: ARCHITECTURE_ARGUMENT_COMMANDS.AREATAG,
  SPACETAG: ARCHITECTURE_ARGUMENT_COMMANDS.SPACETAG,
  // Round-21 BIM: the in-place schedule refresh. Appended after `SPACETAG` so
  // the table order matches the Rust `ARGUMENT_SELECTORS`.
  SCHEDULEREFRESH: ARCHITECTURE_ARGUMENT_COMMANDS.SCHEDULEREFRESH,
  // Round-22 BIM: the in-place legend refresh. Appended after `SCHEDULEREFRESH`
  // so the table order matches the Rust `ARGUMENT_SELECTORS`.
  LEGENDREFRESH: ARCHITECTURE_ARGUMENT_COMMANDS.LEGENDREFRESH,
  // Round-23 BIM: the family type row lifecycle. Appended after `LEGENDREFRESH`
  // so the table order matches the Rust `ARGUMENT_SELECTORS`.
  FAMILYTYPE: ARCHITECTURE_ARGUMENT_COMMANDS.FAMILYTYPE,
  // Round-25 BIM: the document project information. Appended after `FAMILYTYPE`
  // so the table order matches the Rust `ARGUMENT_SELECTORS`.
  PROJECTINFO: ARCHITECTURE_ARGUMENT_COMMANDS.PROJECTINFO,
  // Round-26 BIM: the static assembly grouping marker. Appended after
  // `PROJECTINFO` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  ASSEMBLY: ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLY,
  // Round-27 BIM: the assembly delete and list management commands. Appended
  // after `ASSEMBLY` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  ASSEMBLYDELETE: ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYDELETE,
  ASSEMBLYLIST: ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYLIST,
  // Round-28 BIM: rename a stored assembly grouping marker in place. Appended
  // after `ASSEMBLYLIST` so the table order matches the Rust
  // `ARGUMENT_SELECTORS`.
  ASSEMBLYRENAME: ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYRENAME,
  // Round-31 BIM: one exact vertical mullion solid. Appended after
  // `ASSEMBLYRENAME` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  MULLION: ARCHITECTURE_ARGUMENT_COMMANDS.MULLION,
  // Round-36 BIM: one exact horizontal mullion solid. Appended after
  // `MULLION` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  MULLIONH: ARCHITECTURE_ARGUMENT_COMMANDS.MULLIONH,
  // Round-45 BIM: one exact curtain-wall grid of mullion solids. Appended
  // after `MULLIONH` so the table order matches the Rust `ARGUMENT_SELECTORS`.
  CURTAINGRID: ARCHITECTURE_ARGUMENT_COMMANDS.CURTAINGRID,
  // Round-52 BIM: create one named view from a stored assembly marker.
  // Appended after `CURTAINGRID` so the table order matches the Rust
  // `ARGUMENT_SELECTORS`.
  ASSEMBLYVIEW: ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYVIEW,
});
