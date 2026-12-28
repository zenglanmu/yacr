// Dimension-style/edit, scale-list, units, group, leader, array, image, clip
// and table typed-argument table rows, split out of `argument-commands.ts`
// verbatim so the command-table host stays inside the code-size gate. Every
// predicate here is a local syntax aid; the host stays the authority for
// semantics.
import {
  isLeaderArgument, isPyramidArgument,
} from './argument-3d-and-leader-grammar.ts';
import {
  isClipArgument, isPositiveDecimal, isSignedDecimal, isXclipArgument, tokens,
} from './argument-clip-grammar.ts';
import { isCannoscaleArgument } from '../cad/scale-list.ts';
import {
  isDimEditArgument, isDimStyleArgument, isDimTextEditArgument, isGroupArgument,
  isGroupEditArgument, isGroupNameArgument, isImageAdjustArgument, isMatchCellArgument,
  isScaleListArgument, isTableCreateArgument, isTableEditArgument, isTableStyleArgument,
  isUnitsArgument,
} from './argument-command-predicates.ts';
import { isTableExportArgument } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

export const ANNOTATION_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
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
});
