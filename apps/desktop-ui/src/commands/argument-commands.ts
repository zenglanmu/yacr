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
import { NEWVIEW_ARGUMENT_SPEC } from './argument-newview-grammar.ts';
import { BOM_ARGUMENT_COMMANDS, MECHANICAL_DRAWING_ARGUMENT_COMMANDS } from './argument-bom-grammar.ts';
import {
  isClipArgument, isPositiveDecimal, isSignedDecimal, isXclipArgument, tokens,
} from './argument-clip-grammar.ts';
import { isLeaderArgument, isPyramidArgument } from './argument-3d-and-leader-grammar.ts';
import { isHoleArgument } from './argument-hole-grammar.ts';
import { isLoftArgument } from './argument-loft-grammar.ts';
import { isExtrudeCutArgument } from './argument-extrudecut-grammar.ts';
import {
  isMLeaderAlignArgument, isMLeaderStyleArgument, isMLeaderEditArgument, isMlEditArgument, isToleranceArgument,
} from './argument-mleader-grammar.ts';
import {
  isBalloonArgument, isDashParametersArgument, isDatumFeatureArgument, isGeomTolArgument,
  isHoleCalloutArgument, isLayoutArgument, isLinetypeArgument, isRevisionArgument,
  isSurfaceFinishArgument, isTableExportArgument, isDesignTablePathArgument, parseVportsGrid,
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
import { isCannoscaleArgument } from '../cad/scale-list.ts';
import {
  isDimEditArgument, isDimStyleArgument, isDimTextEditArgument, isGroupArgument,
  isGroupEditArgument, isGroupNameArgument, isImageAdjustArgument, isMaterialArgument,
  isMatchCellArgument, isOneName, isPaintArgument, isPositiveSignedDecimal,
  isTableCreateArgument, isScaleListArgument, isTableEditArgument, isTableStyleArgument,
  isTextStyleArgument,
  isUnitsArgument,
  parsePageSetupArgument,
} from './argument-command-predicates.ts';

/** Split a `PSETUPIN` line into quote-aware tokens; mirrors the host parser. */
function splitPsetupinTokens(text: string): { readonly text: string; readonly quoted: boolean }[] | null {
  const tokens: { text: string; quoted: boolean }[] = [];
  const source = text.trim();
  let index = 0;
  while (index < source.length) {
    const ch = source[index];
    if (/\s/.test(ch)) {
      index += 1;
      continue;
    }
    if (ch === '"') {
      const end = source.indexOf('"', index + 1);
      if (end < 0) return null;
      const value = source.slice(index + 1, end).trim();
      if (value.length === 0 || /[\u0000-\u001f\u007f]/.test(value)) return null;
      const next = source[end + 1];
      if (next !== undefined && !/\s/.test(next)) return null;
      tokens.push({ text: value, quoted: true });
      index = end + 1;
      continue;
    }
    let end = index;
    while (end < source.length && !/\s/.test(source[end])) {
      if (source[end] === '"') return null;
      end += 1;
    }
    const value = source.slice(index, end);
    if (value.length === 0 || /[\u0000-\u001f\u007f]/.test(value)) return null;
    tokens.push({ text: value, quoted: false });
    index = end;
  }
  return tokens;
}

/**
 * `PSETUPIN` admission: same-drawing copy (`<source> <target>`), source listing
 * (`LIST <path>`) or cross-drawing import (`FROM <path> <name>... [REDEFINE]`).
 */
function isPsetupinArgument(argument: string): boolean {
  const parts = splitPsetupinTokens(argument);
  if (parts === null || parts.length === 0) return false;
  const first = parts[0];
  if (!first.quoted && first.text.toUpperCase() === 'LIST') {
    return parts.length === 2;
  }
  if (!first.quoted && first.text.toUpperCase() === 'FROM') {
    if (parts.length < 3) return false;
    const last = parts[parts.length - 1];
    const flagged = !last.quoted && last.text.toUpperCase() === 'REDEFINE';
    if (flagged && parts.length === 3) return false;
    return true;
  }
  return parts.length === 2;
}

/** The parser for the one typed-argument form a selector accepts. */
export type { ArgumentSpec } from './argument-spec.ts';

/**
 * Whether a `POLY` tail is coordinate tokens (`x y` pairs or `x,y` tokens).
 * Only the shape/finiteness is checked locally; the host validates the pair
 * count and the polygon geometry (`mview.invalid_polygon` /
 * `vpclip.invalid_polygon`, then `*.degenerate_polygon` / `*.self_intersecting`
 * / `*.non_coplanar`), so a malformed-but-numeric tail still reaches that
 * stable refusal.
 */
function isPolygonCoordinateTail(argument: string): boolean {
  return tokens(argument).every(token =>
    token.split(',').every(part => isSignedDecimal(part.trim())));
}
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
  // The 2026-11-07 extras batch. `-PAN` and `-LINETYPE` share their canonical
  // grammar so a typed dash form is not refused locally.
  PAN: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return (parts.length === 2 || parts.length === 4) && parts.every(isSignedDecimal);
    },
  }),
  '-PAN': Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return (parts.length === 2 || parts.length === 4) && parts.every(isSignedDecimal);
    },
  }),
  TRACE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 5 && parts.every(isSignedDecimal) && isPositiveDecimal(parts[4]);
    },
  }),
  MOCORO: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      const word = (parts[0] ?? '').toUpperCase();
      if (word === 'MOVE' || word === 'COPY') {
        return parts.length === 3 && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2]);
      }
      if (word === 'ROTATE') {
        return parts.length === 4
          && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2])
          && isSignedDecimal(parts[3]);
      }
      return word === 'SCALE' && parts.length === 4
        && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2])
        && isPositiveSignedDecimal(parts[3]);
    },
  }),
  VIEWRES: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 1 || !/^[0-9]+$/.test(parts[0])) return false;
      const percent = Number(parts[0]);
      return percent >= 1 && percent <= 1000;
    },
  }),
  VSCURRENT: Object.freeze({
    // The host names every unsupported style, so the local gate admits the
    // shape (one word) and lets that refusal speak.
    parse: (argument: string) => tokens(argument).length === 1,
  }),
  /**
   * `LINETYPE LIST|SET <name>|DELETE <name>|CREATE <name> <dash>,<gap>,…
   * [DESCRIPTION <text>]`; `-LINETYPE` is the command-line spelling of the same
   * grammar (one predicate for both rows, exactly like `-PAGESETUP`). The
   * `CREATE` tail's `DESCRIPTION` text is content, so admission preserves the
   * typed case through `CASE_PRESERVING_ARGUMENTS` in `commands.ts`; whether the
   * name exists, whether the pattern is a valid dash/gap sequence and the table's
   * limits stay `linetype.*` refusals.
   */
  LINETYPE: Object.freeze({
    parse: isLinetypeArgument,
  }),
  '-LINETYPE': Object.freeze({
    parse: isLinetypeArgument,
  }),

  /**
   * `LAYOUT LIST|NEW|RENAME|DELETE|SET|COPY <source> <new-name>|TEMPLATE …`.
   * `TEMPLATE` stays admitted so the host can answer its own
   * `layout.template_not_implemented` instead of the chrome's generic refusal.
   */
  LAYOUT: Object.freeze({
    parse: isLayoutArgument,
  }),
  LAYOUTMERGE: Object.freeze({
    parse: (argument: string) => tokens(argument).length >= 2,
  }),
  LAYOUTWIZARD: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 1) return true;
      return parts.length === 4 && isPositiveDecimal(parts[2]) && isPositiveDecimal(parts[3]);
    },
  }),
  /**
   * `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`:
   * one authored page setup for an existing layout. `<layout>` and `<paper>` are
   * names — one token, or a double-quoted name when they contain spaces (the
   * host grammar's own name convention, so a printed paper name round-trips) —
   * the dimensions are positive decimals, the optional scale is two positive
   * decimal components and the optional rotation is exactly one of the four
   * quarter turns. `-PAGESETUP` is a distinct extended selector with the same
   * grammar, not an alias.
   *
   * The same selector carries the drawing's **named library** writes —
   * `APPLY <name> <layout>`, `MODIFY <name> <paper> <width> <height>
   * [<num>:<den>] [0|90|180|270]`, `SAVE <name> <layout>`,
   * `RENAME <old> <new>`, `DELETE <name>` — as its reserved unquoted first
   * word, so the one predicate admits every shape (a layout literally named
   * `SAVE` is quoted: `"SAVE" <paper> …`).
   */
  PAGESETUP: Object.freeze({
    parse: parsePageSetupArgument,
  }),
  '-PAGESETUP': Object.freeze({
    parse: parsePageSetupArgument,
  }),
  /**
   * `PSETUPIN` shares one selector across three forms: the same-drawing copy
   * `<source-layout> <target-layout>`, `LIST <path>` and
   * `FROM <path> <name>... [REDEFINE]`. Mirrors the host's quote-aware parser;
   * the host remains the authority for the file/archive semantics.
   */
  PSETUPIN: Object.freeze({
    parse: isPsetupinArgument,
  }),
  '-PSETUPIN': Object.freeze({
    parse: isPsetupinArgument,
  }),
  /**
   * `MVIEW <minx> <miny> <maxx> <maxy>` (one non-degenerate rectangle),
   * `MVIEW POLY <x> <y> ...` (polygonal boundary),
   * `MVIEW LOCK|UNLOCK [<index>]`, `MVIEW HIDEPLOT ON|OFF [<index>]` and
   * `MVIEW ON|OFF [<index>]` (viewport-row state). The named-refusal options
   * (`SHADEPLOT`, `FIT`, `RESTORE`, `LAyer`, `OBJECT`) are admitted by word
   * alone so the host's own `mview.*_not_implemented` refusal can speak.
   */
  MVIEW: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      const head = parts[0].toUpperCase();
      if (head === 'POLY' || head === 'POLYGONAL') {
        return isPolygonCoordinateTail(parts.slice(1).join(' '));
      }
      if (head === 'LOCK' || head === 'UNLOCK') {
        return parts.length === 1 || (parts.length === 2 && /^\d+$/.test(parts[1]));
      }
      if (head === 'HIDEPLOT') {
        const flag = (parts[1] ?? '').toUpperCase();
        if (flag !== 'ON' && flag !== 'OFF') return false;
        return parts.length === 2 || (parts.length === 3 && /^\d+$/.test(parts[2]));
      }
      if (head === 'ON' || head === 'OFF') {
        return parts.length === 1 || (parts.length === 2 && /^\d+$/.test(parts[1]));
      }
      if (['SHADEPLOT', 'SHADE', 'FIT', 'RESTORE', 'LAYER', 'LA', 'OBJECT'].includes(head)) {
        return true;
      }
      if (parts.length !== 4 || !parts.every(isSignedDecimal)) return false;
      return Number(parts[0]) < Number(parts[2]) && Number(parts[1]) < Number(parts[3]);
    },
  }),
  VPORTS: Object.freeze({
    parse: parseVportsGrid,
  }),
  VPCLIP: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      const head = parts[0].toUpperCase();
      // `OBJECT` uses the selected boundary polyline; `DELETE` is a named host
      // refusal (`vpclip.delete_not_implemented`), admitted so it can speak.
      if (head === 'OBJECT' || head === 'DELETE') return parts.length === 1;
      if (head === 'POLY' || head === 'POLYGONAL') {
        return isPolygonCoordinateTail(parts.slice(1).join(' '));
      }
      // Any other option word with four numeric tokens is admitted so the
      // host's own `vpclip.unknown_option` / `vpclip.degenerate_rect` refusal
      // speaks instead of a generic chrome answer.
      return parts.length === 5 && parts.slice(1).every(isSignedDecimal);
    },
  }),
  VPSCALE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 1) return false;
      if (!parts[0].includes(':')) return true;
      const ratio = parts[0].split(':');
      return ratio.length === 2 && ratio.every(isSignedDecimal);
    },
  }),
  LAYVPI: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.split(',').map(part => part.trim());
      return parts.length > 0 && parts.every(part => part.length > 0);
    },
  }),
  // `-VPORTS` is an alias spelling; it shares the canonical grid grammar so a
  // typed `-VPORTS 2 3` is not refused locally before the host can normalize it.
  '-VPORTS': Object.freeze({
    parse: parseVportsGrid,
  }),

  DIMSTYLE: Object.freeze({
    parse: isDimStyleArgument,
  }),
  '-DIMSTYLE': Object.freeze({
    parse: isDimStyleArgument,
  }),
  // The drawing scale list: the bare selector opens the dialog (chrome-local);
  // the typed `?`/ADD/RENAME/DELETE/RESET forms share one grammar.
  SCALELISTEDIT: Object.freeze({
    parse: isScaleListArgument,
  }),
  '-SCALELISTEDIT': Object.freeze({
    parse: isScaleListArgument,
  }),
  // The drawing's active annotation-scale header (`CANNOSCALE <name>`).
  CANNOSCALE: Object.freeze({
    parse: isCannoscaleArgument,
  }),
  // Drawing units: the bare selector opens the chrome dialog; both spellings
  // share the typed unit/length/angle/direction grammar.
  UNITS: Object.freeze({
    parse: isUnitsArgument,
  }),
  '-UNITS': Object.freeze({
    parse: isUnitsArgument,
  }),
  DIMTEDIT: Object.freeze({
    parse: isDimTextEditArgument,
  }),
  DIMEDIT: Object.freeze({
    parse: isDimEditArgument,
  }),
  DIMOVERRIDE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 2 && /^[A-Za-z][A-Za-z0-9_]*$/.test(parts[0]);
    },
  }),
  DIMJOGLINE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      const word = (parts[0] ?? '').toUpperCase();
      if (word === 'REMOVE') return parts.length === 1;
      return word === 'ADD' && parts.length === 3
        && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2]);
    },
  }),
  // The 2026-11-07 annotation/group batch typed forms.
  GROUP: Object.freeze({ parse: isGroupArgument }),
  '-GROUP': Object.freeze({ parse: isGroupArgument }),
  UNGROUP: Object.freeze({ parse: isGroupNameArgument }),
  GROUPEDIT: Object.freeze({ parse: isGroupEditArgument }),
  PYRAMID: Object.freeze({ parse: isPyramidArgument }),
  QLEADER: Object.freeze({ parse: (argument: string) => isLeaderArgument(argument, true) }),
  LEADER: Object.freeze({ parse: (argument: string) => isLeaderArgument(argument, false) }),
  TEXTFIT: Object.freeze({ parse: (argument: string) => isSignedDecimal(argument.trim()) }),
  HATCHSETORIGIN: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  /**
   * `ARRAYPATH <count> [ALIGN]` (2026-11-10): the typed 2D path-array form. The
   * current selection is the input — the first selected entity is the path, the
   * rest are items — so only the count and the optional `ALIGN` word are grammar
   * here. `<count>` is the number of **copies** (the N source objects stay). The
   * count is one positive safe integer no larger than the host's
   * `MAX_ARRAY_ENTITIES` cap (`100_000`); the host re-checks both the count and
   * the total `count × items`.
   */
  ARRAYPATH: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0 || parts.length > 2) return false;
      if (!/^[0-9]+$/.test(parts[0])) return false;
      const count = Number(parts[0]);
      if (!Number.isSafeInteger(count) || count <= 0 || count > 100_000) return false;
      return parts.length === 1 || parts[1].toUpperCase() === 'ALIGN';
    },
  }),
  /**
   * `IMAGEATTACH <file> <x> <y> <width_px> <height_px> <units_per_pixel>`: the
   * file is one token (a path with spaces cannot be typed in v1), the point is a
   * pair of signed decimals, and the pixel size plus the units-per-pixel scale
   * are positive decimals. The host re-checks the reference (safe relative key)
   * and every value; nothing is clamped here.
   */
  IMAGEATTACH: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 6
        && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2])
        && isPositiveDecimal(parts[3]) && isPositiveDecimal(parts[4])
        && isPositiveDecimal(parts[5]);
    },
  }),
  /**
   * `IMAGECLIP <minx> <miny> <maxx> <maxy>` or `IMAGECLIP OFF`: four signed
   * decimals in the image's pixel space, or the `OFF` word. Ordering
   * (`minx < maxx`, `miny < maxy`) is the host's `imageclip.invalid_rect`
   * refusal, so it is deliberately not rejected locally.
   */
  IMAGECLIP: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 1) return parts[0].toUpperCase() === 'OFF';
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  /**
   * `XCLIP RECT <minx> <miny> <maxx> <maxy>`, `XCLIP POLY <x1> <y1> …`,
   * `XCLIP ON|OFF|DELETE|INVERT` or `XCLIP ?`: the **display-only**
   * block-reference clip on exactly one selected INSERT. Every coordinate is
   * **block-local**; the host owns the rectangle ordering
   * (`xclip.degenerate_rect`), polygon validity, the axis-aligned world mapping
   * (`xclip.rotation_not_renderable` / `.non_xy_plane`) and the declared render
   * limits (`INVERT` and polygon boundaries are refused/reported there), so this
   * predicate checks only the token shape. A bare `XCLIP` stays name-only.
   */
  XCLIP: Object.freeze({
    parse: isXclipArgument,
  }),
  /**
   * `CLIP RECT|POLY|ON|OFF|DELETE`: the generic boundary form over the same two
   * clip models `IMAGECLIP`/`XCLIP` write, on exactly one selected image or
   * block reference. The target kind, the target's clip space, the "images have
   * no ON/OFF" rule and every geometry refusal stay the host's (`clip.*`,
   * `imageclip.*`, `xclip.*`). A bare `CLIP` stays name-only; `CLIPIT` takes no
   * argument at all.
   */
  CLIP: Object.freeze({
    parse: isClipArgument,
  }),
  /**
   * `IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` or
   * `IMAGEADJUST RESET`: the display transfer of the one selected image. The
   * three percentages are plain integers (the host owns the `0..=100` range and
   * refuses an overshoot by name), and the optional word is `MONO`/`COLOR`.
   * `RESET` restores 50/50/0/off. `-IMAGEADJUST` takes the same grammar.
   */
  IMAGEADJUST: Object.freeze({
    parse: isImageAdjustArgument,
  }),
  '-IMAGEADJUST': Object.freeze({
    parse: isImageAdjustArgument,
  }),
  /**
   * `TABLE <rows> <cols> <col_width> <row_height> <x> <y>` and its `-TABLE`
   * spelling: an empty table grid on the world XY plane. The counts are positive
   * integers, the two cell sizes are positive decimals and the origin is a pair
   * of signed decimals. The host owns the 1000 × 1000 / 100 000-cell caps and
   * every semantic refusal (`table.invalid_dimensions` / `.create_too_large` /
   * `.invalid_origin` / `.invalid_size`), so nothing is clamped here.
   */
  TABLE: Object.freeze({
    parse: isTableCreateArgument,
  }),
  '-TABLE': Object.freeze({
    parse: isTableCreateArgument,
  }),
  /**
   * `TABLEDIT <row> <col> [text...]`: a 1-based cell address on the single
   * selected table. The text is the remainder of the line and may contain
   * spaces (it is preserved by the host); an empty remainder clears the cell.
   * The host owns the range and selection refusals (`tabledit.out_of_range` /
   * `.no_selection` / `.multiple` / `.not_table`).
   *
   * The same selector carries the row/column edits anchored on the current
   * `tableCell` (`TABLEDIT INSERTROW ABOVE|BELOW`, `DELETEROW`, `INSERTCOL
   * LEFT|RIGHT`, `DELETECOL`) plus the address-first `MERGE`/`UNMERGE`/`FORMAT`
   * forms; the host owns every range, merge and `tabledit.no_cell` refusal.
   */
  TABLEDIT: Object.freeze({
    parse: isTableEditArgument,
  }),
  /**
   * `TABLEEXPORT <path.csv>`: the destination is typed (AutoCAD opens a dialog;
   * this build has none) and the host writes the CSV through its file channel,
   * like `SAVE`/`PLOT`. The whole remainder is the path, so its typed case is
   * preserved (`CASE_PRESERVING_ARGUMENTS`); the `.csv` requirement, the
   * one-table selection rule, a runtime with no filesystem and a failed write are
   * all named host refusals (`tableexport.*`, `unsupported-runtime:
   * table-export`) that this predicate must not pre-empt.
   */
  TABLEEXPORT: Object.freeze({
    parse: isTableExportArgument,
  }),
  TABLESTYLE: Object.freeze({
    parse: isTableStyleArgument,
  }),
  /**
   * `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> …`: one 1-based source
   * cell plus at least one 1-based destination cell. The contextual Table tab
   * assembles this line from `cad_status.tableCell` (source = the picked cell,
   * destination = its neighbour) instead of leaving the copy as a pending row.
   * The one-table selection rule, a covered/invalid address and an empty target
   * list are the host's named refusals (`matchcell.*`), never pre-empted here.
   */
  MATCHCELL: Object.freeze({
    parse: isMatchCellArgument,
  }),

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
  // `PAINT <name>` and `MATERIAL <name> …` are dispatched by the concept
  // Materials tray. The host parsers already existed (`paint_grammar.rs`,
  // `material_grammar.rs`); without these rows `admitCommandText` answered
  // `command.unsupported` locally and the swatch/edit buttons never reached
  // `cad_command`. Appended last so no shipped row moves.
  PAINT: Object.freeze({ parse: isPaintArgument }),
  MATERIAL: Object.freeze({ parse: isMaterialArgument }),
  ...CONSTRAINT_ARGUMENT_COMMANDS, ...ASSEMBLY_ARGUMENT_COMMANDS,
  // The BIM architecture/framing typed forms (`WALL …`, `BEAM …`, `COLUMN …`).
  ...ARCHITECTURE_ARGUMENT_COMMANDS,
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
});
