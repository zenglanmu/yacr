// First half of the typed-argument grammar table; `argument-commands.ts` spreads
// it ahead of its own rows so the record keeps its original order.
import { isEdgeColorArgument } from './argument-edge-color-grammar.ts';
import { isGuideArgument } from './argument-guide-grammar.ts';
import { isSectionPlaneArgument } from './argument-section-grammar.ts';
import { isHatchEditArgument } from './argument-hatchedit.ts';
import { FLATSHOT_ARGUMENT_COMMANDS } from './argument-flatshot.ts';
import { isColorArgument } from './argument-color-grammar.ts';
import {
  isApertureArgument, isPtypeArgument, isWipeoutFrameArgument,
} from './argument-session-grammar.ts';
import { isPositiveDecimal, isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import { isLayerStateArgument, isLayerStateSaveArgument } from './argument-3d-and-leader-grammar.ts';
import { isMlineArgument, splitQuotedTokens } from './argument-extras-grammar.ts';
import { isRevCloudArgument } from './argument-revcloud.ts';
import { SHARED_ARGUMENT_COMMANDS } from './argument-shared-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';
import {
  isCoordinatePair, isDecimalNumber, isFindArgument, isOneName, isPositiveSignedDecimal,
  isFilterArgument, isPropertyFilter, isQSelectArgument, isRenameArgument, isSysvdlgArgument,
  isZoomArgument,
} from './argument-command-predicates.ts';

export const ARGUMENT_COMMANDS_CORE: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  GUIDE: Object.freeze({ parse: isGuideArgument }),
  EDGECOLOR: Object.freeze({ parse: isEdgeColorArgument }),
  SECTIONPLANE: Object.freeze({ parse: isSectionPlaneArgument }),
  ZOOM: Object.freeze({
    /**
     * `ZOOM WINDOW`, `ZOOM PREVIOUS`, `ZOOM OBJECT`, `ZOOM nX` and `ZOOM nXP`
     * are **argument forms of the `ZOOM` selector**, not commands of their own:
     * the host adds no `CommandId` and advertises no extra name, so the words
     * are grammar here exactly like `ALL`/`EXTENTS` are, and the line still
     * travels as one `cad_command` (`"ZOOM OBJECT"`). They share the decimal
     * factor grammar, so no word can be read as one and no new row is needed.
     *
     * This table is the only place the words are listed for admission: the
     * command line and the ribbon use the same base-name path, and the ribbon's
     * `shell.canCommand('ZOOM OBJECT')` is that same call — so the button is
     * enabled iff `ZOOM` itself is admitted, with no second name list and no
     * `HOST_NAMES` entry the host does not publish. Semantics stay the host's:
     * a 3D view refuses `WINDOW`/`OBJECT` by name, `PREVIOUS` with no recorded
     * step is a diagnostic, `OBJECT` needs a selection, and `nXP` requires an
     * active paper layout (it is a Work-only `VPSCALE` write). `DYNAMIC` is not
     * admitted anywhere: it is a named unimplemented gap.
     */
    parse: isZoomArgument,
  }),
  SNAPUNIT: Object.freeze({
    parse: isPositiveDecimal,
  }),
  // Point display style (`$PDMODE` / `$PDSIZE`): the same one-number grammar as
  // `SNAPUNIT`, widened to the signed/zero form the DWG values themselves use.
  // The range semantics (which mode means dot/cross/…) and whether a value is
  // expressible stay the host's call — a value refused here is refused before
  // IPC with the shared `command.unsupported` sentence, and a value admitted
  // here is still validated by the router.
  PDMODE: Object.freeze({
    parse: isDecimalNumber,
  }),
  PDSIZE: Object.freeze({
    parse: isDecimalNumber,
  }),
  /**
   * `SPACE` carries the target space as one argument, matching the host's own
   * grammar: `MODEL`, `#<numeric LayoutId>`, or a layout display name (the whole
   * remainder, spaces included). The name is resolved against the authoritative
   * drawing by the host — exact first, then a unique case-insensitive match —
   * and an unknown or ambiguous name is a named refusal. The chrome therefore
   * only requires a non-empty argument; it must not reject a real layout name.
   */
  SPACE: Object.freeze({
    parse: (argument: string) => argument.trim().length > 0,
  }),
  TORIENT: Object.freeze({
    parse: (argument: string) => isSignedDecimal(argument.trim()),
  }),
  TCASE: Object.freeze({
    parse: (argument: string) => ['UPPER', 'LOWER', 'TITLE', 'SENTENCE', 'TOGGLE', 'U', 'L', 'T', 'S', 'G']
      .includes(argument.trim().toUpperCase()),
  }),
  /**
   * `PEDIT <option>` (AutoCAD 2026) is the declared v1 option subset: `CLOSE`,
   * `OPEN` and `REVERSE`, plus their single letters `C`, `O`, `R`. The bare
   * `PEDIT` is admitted by the base name and refused by the host with
   * `pedit.needs_option`, because this build has no in-command option prompt —
   * so a missing argument is never read as a default option. The host validates
   * the same grammar and refuses every other AutoCAD option (`JOIN`, `WIDTH`,
   * `FIT`, `SPLINE`, …) by name.
   */
  PEDIT: Object.freeze({
    parse: (argument: string) => ['CLOSE', 'OPEN', 'REVERSE', 'C', 'O', 'R']
      .includes(argument.trim().toUpperCase()),
  }),
  /**
   * `HATCHEDIT <option>` (AutoCAD 2026): the typed hatch edit.
   *
   * The predicate is `isHatchEditArgument` (in `argument-hatchedit.ts`), which
   * mirrors the host parser token for token: `STYLE IGNORE|OUTER|NORMAL`,
   * `ANGLE <degrees>`, `SCALE <factor>`, `PATTERN <name>`,
   * `PATTERNFILE <path.pat> [<name>]`, `PATTERNTYPE USER|PREDEFINED|CUSTOM`,
   * `SOLID`, `GRADIENT`, `COLOR <aci>|BYLAYER`,
   * `TRANSPARENCY <0..=90>|BYLAYER`, `LAYER <name>`,
   * `ORIGIN <x> <y>`, `DRAWORDER BEHIND|FRONT|BOUNDARY`, `RECREATEBOUNDARY`,
   * `SEPARATE`, `ADDBOUNDARIES`, `REMOVEBOUNDARIES`, `ASSOCIATE`, `DISASSOCIATE`,
   * plus the named-refusal form `ANNOTATIVE` (forwarded so the **host** names the
   * missing model). The bare `HATCHEDIT` is admitted by the base name and refused
   * by the host with `hatchedit.needs_option`.
   *
   * Nothing semantic is decided here: the pattern-name table, the pattern-fill
   * requirement, layer existence and reading a `PATTERNFILE` path are all the
   * host's.
   */
  HATCHEDIT: Object.freeze({ parse: isHatchEditArgument }),
  // `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>` (Round 63): the typed
  // options of the real FLATSHOT command. Inserted right after HATCHEDIT so the
  // record keeps the Rust selector-table order and no tail row moves; the bare
  // `FLATSHOT` stays the payload-free base command.
  ...FLATSHOT_ARGUMENT_COMMANDS,
  MEASUREGEOM: Object.freeze({
    parse: (argument: string) => ['DISTANCE', 'ANGLE', 'AREA', 'POLYLINE', 'RADIUS', 'VOLUME']
      .includes(argument.trim().toUpperCase()),
  }),
  // `MEASURE <distance>` (2026-12-19) is the **drawing** command's typed
  // interval: one positive segment length over the current selection, exactly
  // DIVIDE's `divideSegments` row expressed as a length instead of a count. The
  // host owns every semantic refusal (`measure.invalid_interval`,
  // `measure.needs_one`, `measure.no_marks`, `measure.too_many`); block placement
  // is DIVIDE's option and outside this grammar, so a `B`/`BLOCK` line is refused
  // here with the same sentence the router uses, and this predicate never
  // fabricates a length.
  MEASURE: Object.freeze({
    parse: isPositiveDecimal,
  }),
  JUSTIFYTEXT: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().toUpperCase().split(/\s+/).filter(part => part.length > 0);
      return parts.length === 2
        && ['LEFT', 'CENTER', 'RIGHT'].includes(parts[0])
        && ['BASELINE', 'BOTTOM', 'MIDDLE', 'TOP'].includes(parts[1]);
    },
  }),
  TJUST: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().toUpperCase().split(/\s+/).filter(part => part.length > 0);
      return parts.length === 2
        && ['LEFT', 'CENTER', 'RIGHT'].includes(parts[0])
        && ['BASELINE', 'BOTTOM', 'MIDDLE', 'TOP'].includes(parts[1]);
    },
  }),
  TSCALE: Object.freeze({
    parse: isPositiveDecimal,
  }),
  TEXTALIGN: Object.freeze({
    // The 15 alignment spellings (the original six single-axis words plus
    // AutoCAD 2026's nine combined TEXTALIGNMODE words), `DISTRIBUTE` with the
    // default Y axis or an explicit X|Y, and the three spacing words the host
    // accepts and then refuses by code. Admission is local; the host is the
    // write authority and every refusal comes from the session.
    parse: (argument: string) => {
      const parts = argument.trim().toUpperCase().split(/\s+/).filter(part => part.length > 0);
      if (parts.length === 1) {
        const keyword = parts[0];
        return [
          'LEFT', 'RIGHT', 'CENTER', 'TOP', 'MIDDLE', 'BOTTOM',
          'TOPLEFT', 'TOPCENTER', 'TOPRIGHT',
          'MIDDLELEFT', 'MIDDLECENTER', 'MIDDLERIGHT',
          'BOTTOMLEFT', 'BOTTOMCENTER', 'BOTTOMRIGHT',
          'DISTRIBUTE', 'SETSPACING', 'CURRENTVERTICAL', 'CURRENTHORIZONTAL',
        ].includes(keyword);
      }
      return parts.length === 2
        && parts[0] === 'DISTRIBUTE'
        && ['X', 'Y'].includes(parts[1]);
    },
  }),
  TCOUNT: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part.length > 0);
      if (parts.length < 2 || parts.length > 4) return false;
      if (!/^[+-]?\d+$/.test(parts[0]) || !/^[+-]?\d+$/.test(parts[1])) return false;
      return Number.parseInt(parts[1], 10) > 0;
    },
  }),
  TCIRCLE: Object.freeze({
    parse: (argument: string) => ['CIRCLE', 'RECTANGLE']
      .includes(argument.trim().toUpperCase()),
  }),
  LTSCALE: Object.freeze({
    parse: isPositiveDecimal,
  }),
  LAYERPMODE: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF'].includes(argument.trim().toUpperCase()),
  }),
  COLOR: Object.freeze({
    // The session current-colour token: one ACI or one symbolic word (both
    // spellings share `isColorArgument`). The closed `0..=256` domain is the
    // host's, so `COLOR 257` travels and is named there (`color.invalid_value`)
    // rather than becoming a local "unsupported".
    parse: isColorArgument,
  }),
  '-COLOR': Object.freeze({
    // AutoCAD's prompt spelling of the same token, same grammar: `-COLOR 5`.
    parse: isColorArgument,
  }),
  // The remaining session tokens and session-only vocabulary controls: a bare
  // name reports or keeps its handler default, and one value is admitted here
  // with its **domain** left to the host (`wipeoutframe.out_of_range`,
  // `aperture.*`, `ptype.invalid_argument`, the vocabulary's own refusals).
  WIPEOUTFRAME: Object.freeze({ parse: isWipeoutFrameArgument }),
  APERTURE: Object.freeze({ parse: isApertureArgument }),
  PTYPE: Object.freeze({ parse: isPtypeArgument }),
  REVCLOUDPROPERTIES: Object.freeze({ parse: isPositiveDecimal }),
  /**
   * `REVCLOUD <option>` (AutoCAD 2026): the mode/Arc-length line, plus the typed
   * construction forms `RECT|RECTANGULAR <x1,y1> <x2,y2> [ARC <n>]`,
   * `POLY|POLYGONAL <x1,y1> <x2,y2> [<x3,y3> …] [CLOSE] [ARC <n>]` and the same
   * run for `FREEHAND`. Coordinates are optional: the no-coordinate forms keep
   * the selection-derived path. The host grammar is the authority; this table
   * only admits the line before IPC (and the selection gate is relaxed for the
   * coordinate forms by `revCloudArgumentBuildsFromPoints`).
   */
  REVCLOUD: Object.freeze({ parse: isRevCloudArgument }),
  UNDEFINE: Object.freeze({ parse: isOneName }),
  REDEFINE: Object.freeze({ parse: isOneName }),
  LAYERSTATESAVE: Object.freeze({ parse: isLayerStateSaveArgument }),
  LAYERSTATE: Object.freeze({ parse: isLayerStateArgument }),
  LAYWALK: Object.freeze({
    parse: (argument: string) => {
      const names = argument.split(',').map(name => name.trim());
      return names.length > 0 && names.every(name => name.length > 0);
    },
  }),
  /**
   * `-LAYER <option> …` (AutoCAD's command-line layer editor): the typed write
   * forms `NEW|N`, `MAKE|M`, `SET|S`, `RENAME|R old new`, `DELETE|D`, `ON`,
   * `OFF`, `FREEZE|F`, `THAW|T`, `LOCK|LO`, `UNLOCK|U`, `COLOR|C <value>`,
   * `LTYPE|L <name>`, `LWEIGHT|LW <value>` and `PLOT|P Y|N`, each followed by
   * comma-separated layer names. The bare selector and `?` stay the read-only
   * table report.
   *
   * Only the presence of a non-empty argument is checked here: the grammar, the
   * name resolution and every refusal belong to the Rust parser and the command
   * layer (the host re-validates the whole line), so the chrome must not reject
   * a line it cannot judge — e.g. a layer name containing spaces.
   */
  '-LAYER': Object.freeze({
    parse: (argument: string) => argument.trim().length > 0,
  }),
  QSELECT: Object.freeze({
    parse: isQSelectArgument,
  }),
  FILTER: Object.freeze({
    parse: isFilterArgument,
  }),
  GETSEL: Object.freeze({
    parse: (argument: string) => isPropertyFilter(argument, ['LAYER', 'TYPE']),
  }),
  FIND: Object.freeze({
    parse: isFindArgument,
  }),
  // `-FIND` is the report-only selector: a `=>` replacement is refused locally
  // as well as by the host, so the button/line never promises a write.
  '-FIND': Object.freeze({
    parse: (argument: string) => isFindArgument(argument) && !argument.includes('=>'),
  }),
  PURGE: Object.freeze({
    /**
     * `PURGE <KIND>` keeps the whole-category form; `PURGE <KIND> <name>...`
     * names exact rows (quote-aware, empty names refused locally). The host
     * resolves the names against the drawing's tables and stays the semantic
     * authority for unknown/ambiguous/in-use refusals.
     */
    parse: (argument: string) => {
      const parts = splitQuotedTokens(argument);
      if (parts === null || parts.length === 0) return false;
      if (
        !['LAYER', 'BLOCK', 'STYLE', 'LINETYPE', 'DIMSTYLE', 'MLEADERSTYLE', 'MATERIAL', 'GROUP']
          .includes(parts[0].toUpperCase())
      ) return false;
      return parts.length === 1 || parts.slice(1).every(name => name.trim().length > 0);
    },
  }),
  RENAME: Object.freeze({
    parse: isRenameArgument,
  }),
  SETVAR: Object.freeze({
    parse: (argument: string) => /^[A-Za-z][A-Za-z0-9_]*(?:[ \t]+.+)?$/.test(argument.trim()),
  }),
  /**
   * `SYSVARMONITOR ADD|REMOVE [<name>]` / `LIST [<name>]`: the session watch set.
   * Only the line shape is checked here; the modelled name set and the stable
   * `sysvarmonitor.*` refusals belong to the host.
   */
  SYSVARMONITOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      const word = (parts[0] ?? '').toUpperCase();
      if (word === 'LIST') return parts.length <= 2;
      if (word !== 'ADD' && word !== 'REMOVE') return false;
      return parts.length === 2;
    },
  }),
  /** `SYSVDLG <name> [<value…>]` or `SYSVDLG SAVE|RESTORE <file.json>`. */
  SYSVDLG: Object.freeze({
    parse: isSysvdlgArgument,
  }),
  /** `SPACETRANS <distance>`: one positive plain decimal model distance. */
  SPACETRANS: Object.freeze({
    parse: isPositiveDecimal,
  }),
  // Navigation-chrome settings. The five names are host setting selectors, not
  // drawing commands: `NAVBAR`/`NAVVCUBE` take On/Off, the display sysvar takes
  // the AutoCAD 0..3 bit code, and the two registry gates take On/Off. The host
  // remains the semantic authority; this only admits the line shape.
  NAVBAR: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF', '1', '0'].includes(argument.trim().toUpperCase()),
  }),
  NAVVCUBE: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF', '1', '0', 'PROPERTIES']
      .includes(argument.trim().toUpperCase()),
  }),
  NAVVCUBEDISPLAY: Object.freeze({
    parse: (argument: string) => /^[0-3]$/.test(argument.trim()),
  }),
  DISPLAYVIEWCUBEIN2D: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF', '1', '0'].includes(argument.trim().toUpperCase()),
  }),
  DISPLAYVIEWCUBEIN3D: Object.freeze({
    parse: (argument: string) => ['ON', 'OFF', '1', '0'].includes(argument.trim().toUpperCase()),
  }),
  MREDO: Object.freeze({
    parse: (argument: string) => /^[0-9]+$/.test(argument.trim())
      && Number.parseInt(argument.trim(), 10) > 0,
  }),
  MULTIPLE: Object.freeze({
    parse: (argument: string) => argument.trim().length > 0,
  }),
  DONUT: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  SOLID: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return (parts.length === 3 || parts.length === 4) && parts.every(isCoordinatePair);
    },
  }),
  HELIX: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 5 && parts.every(isSignedDecimal);
    },
  }),
  /**
   * `MLINE <spacing> <offset> <x1,y1> <x2,y2> [<x3,y3> …]`: a positive spacing,
   * a signed offset and two or more baseline vertices (the grammar lives in
   * `argument-extras-grammar.ts`). The `2..=1024` vertex bound is the command
   * layer's `mline.point_count` refusal, so it is deliberately not imposed here.
   */
  MLINE: Object.freeze({
    parse: isMlineArgument,
  }),
  MLSTYLE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      const [word, ...rest] = parts;
      if (word.toUpperCase() === 'LIST') return rest.length === 0;
      return word.toUpperCase() === 'SET' && rest.length === 2
        && isPositiveDecimal(rest[1]);
    },
  }),
  TREX: Object.freeze({
    parse: (argument: string) => ['TRIM', 'EXTEND'].includes(argument.trim().toUpperCase()),
  }),
  MPEDIT: Object.freeze({
    parse: (argument: string) => ['CLOSE', 'OPEN', 'REVERSE', 'C', 'O', 'R']
      .includes(argument.trim().toUpperCase()),
  }),
  DRAWORDER: Object.freeze({
    parse: (argument: string) => ['FRONT', 'BACK', 'ABOVE', 'BELOW']
      .includes(argument.trim().toUpperCase()),
  }),
  VIEW: Object.freeze({
    parse: (argument: string) => {
      const text = argument.trim();
      const split = text.search(/[ \t]/);
      const keyword = (split < 0 ? text : text.slice(0, split)).toUpperCase();
      const rest = split < 0 ? '' : text.slice(split + 1).trim();
      if (keyword === 'LIST') return rest.length === 0;
      if (keyword === 'SAVE' || keyword === 'RESTORE' || keyword === 'DELETE') {
        if (rest.length === 0) return false;
        // A quoted name is one token with no escape sequence; unquoted names
        // keep the host's trimmed-remainder rule (spaces allowed, case kept).
        if (!rest.startsWith('"')) return true;
        if (rest.length < 2 || !rest.endsWith('"')) return false;
        const inner = rest.slice(1, -1);
        return inner.length > 0 && !inner.includes('"');
      }
      return false;
    },
  }),
  VIEWGO: Object.freeze({
    parse: (argument: string) => argument.trim().length > 0,
  }),
  // `VIEWSOURCE <id>`: one unsigned source element id (a plan/section/drafting
  // row with a derived camera). The host resolves the row and refuses an
  // unknown id or a row without a camera by name.
  VIEWSOURCE: Object.freeze({
    parse: (argument: string) => /^[0-9]+$/.test(argument.trim()),
  }),
  // `VIEWRANGE CUT <height>` / `VIEWRANGE OFF`: the active 2D plan view's cut
  // plane. A bare `VIEWRANGE` reports the current value and is admitted by the
  // selector itself.
  VIEWRANGE: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part.length > 0);
      const keyword = (parts[0] ?? '').toUpperCase();
      const one = (value: unknown) => typeof value === 'string'
        && isSignedDecimal(value)
        && Number.isFinite(Number(value));
      if (keyword === 'OFF') return parts.length === 1;
      if (['TOP', 'CUT', 'BOTTOM', 'DEPTH'].includes(keyword)) {
        return parts.length === 2 && one(parts[1]);
      }
      if (keyword === 'SET') {
        return parts.length === 5 && parts.slice(1).every(one);
      }
      if (keyword === 'CROP') {
        if (parts.length === 2) return parts[1].toUpperCase() === 'OFF';
        return parts.length === 5 && parts.slice(1).every(one);
      }
      return false;
    },
  }),
  VPOINT: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part.length > 0);
      if (parts.length === 1) {
        return ['TOP', 'BOTTOM', 'FRONT', 'BACK', 'LEFT', 'RIGHT']
          .includes(parts[0].toUpperCase());
      }
      return parts.length === 3 && parts.every(part => isSignedDecimal(part));
    },
  }),
  // Round 214: the 44 shared-base typed lines the r210 audit listed as Rust
  // `ARGUMENT_SELECTORS` without a React row. Appended last inside the core
  // spread so `argument-commands.ts` stays under the 1000-line gate.
  ...SHARED_ARGUMENT_COMMANDS,
});
