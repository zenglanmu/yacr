// Typed-line normalization and the base-name/argument split the chrome and the
// host share, plus the case-preserving tail table.
import { hatchEditArgumentCarriesPath } from './argument-hatchedit.ts';
import { linetypeCreateCarriesDescription } from './argument-extras-grammar.ts';
import {
  isAttributeExtractionArgument, isAttributeFilePathArgument,
} from './argument-attribute-grammar.ts';
import { isDataExtractionPathArgument } from '../data-extraction/data-extraction.ts';

/** A typed command line split into its base name and its argument. */
export interface SplitCommandText {
  readonly name: string;
  readonly argument: string | null;
  readonly text: string;
}
/** Normalize typed input the same way the host does (trim + upper-case). */
export function normalizeCommandText(text: unknown): string {
  return String(text ?? '').trim().toUpperCase();
}

/**
 * Split a typed command line into its base name and typed argument.
 *
 * `ZOOM 2` -> `{ name: 'ZOOM', argument: '2', text: 'ZOOM 2' }`; a name-only
 * line keeps `argument: null`. One or more spaces/tabs separate the two and
 * surrounding whitespace is trimmed (via [`normalizeCommandText`]), while the
 * argument keeps its own internal text — `ZOOM 2 3` yields `'2 3'`, so the
 * argument predicate (not a second split) decides about it. This is the same
 * grammar the Rust router reads, so a value the chrome admits is the value the
 * host validates.
 */
export function splitCommandText(text: unknown): SplitCommandText {
  const normalized = normalizeCommandText(text);
  if (!normalized) return { name: '', argument: null, text: normalized };
  const match = /^([^ \t]+)[ \t]+(.+)$/.exec(normalized);
  return match
    ? { name: match[1], argument: match[2], text: normalized }
    : { name: normalized, argument: null, text: normalized };
}

/**
 * The typed-argument selectors whose argument tail must be forwarded with the
 * **spelling the user typed**, with the predicate that says whether *this* line's
 * tail is such a tail.
 *
 * Everything else keeps the shared normal form (`normalizeCommandText`: trimmed,
 * upper-cased), which the host's grammars read case-insensitively on both sides.
 * The tails below are not keywords:
 *
 * * a **filesystem path** — upper-casing it changes a real file name, and on a
 *   case-sensitive filesystem that is "missing";
 * * **free text that is stored verbatim** — `TOLERANCE`'s frame compartment text
 *   becomes TEXT entities, so its case is content, not grammar.
 *
 * For these selectors the tail is forwarded as typed while the selector itself
 * stays upper-cased — the one exception, kept to tails whose bytes are
 * load-bearing.
 *
 * * `IMAGEATTACH <file> <x> <y> <width_px> <height_px> <units_per_pixel>`: the
 *   file is an opaque single-token path (`parse_imageattach_argument`).
 * * `HATCHEDIT PATTERNFILE <path.pat> [<name>]`: the path is opaque (the host's
 *   resource strategy reads it). The other `HATCHEDIT` forms stay upper-cased:
 *   their tails are keywords, numbers or names the host matches
 *   case-insensitively.
 * * `TOLERANCE <x> <y> <text…>`: the whole tail is the frame text, preserved
 *   verbatim by the host (`parse_tolerance_argument`). The two coordinates are
 *   numbers, so preserving their spelling is a no-op.
 * * `MLEADEREDIT TEXT <text…>`: the annotation string is stored verbatim, so its
 *   case is content. The other options (`ADD`/`REMOVE`/`PATHTYPE`/`ARROWSIZE`/
 *   `BYSTYLE`) are keywords and numbers the host reads case-insensitively, so
 *   preserving them is a no-op.
 * * `TABLEEXPORT <path.csv>`: the tail is one opaque host-written path (the host
 *   resolves the one selected table and writes the CSV). It may contain spaces,
 *   so the whole remainder is preserved.
 * * `BIMEXPORT <path.csv>`: the same opaque host-written path for the
 *   document's BIM schedule export; the whole remainder is preserved.
 * * `WELDCUTLISTEXPORT <path.csv>`: the same opaque host-written path for the
 *   document's weldment cut-list export; the whole remainder is preserved.
 * * `MATLISTEXPORT <path.csv>` / `SHEETLISTEXPORT <path.csv>`: the same opaque
 *   host-written paths for the material-list and sheet-list exports; the whole
 *   remainder is preserved.
 * * `REVISIONTABLEEXPORT <path.csv>`: the same opaque host-written path for the
 *   revision-table export; the whole remainder is preserved.
 * * `DATAEXTRACTION <path.csv>`: the same opaque host-written path for the
 *   top-level INSERT wide-table export; quote-aware and preserved verbatim.
 * * `EXPORTPDF <path.pdf>`: the same opaque host-written destination for the
 *   multi-page layout PDF; the whole remainder is preserved.
 * * `PUBLISH PDF <path.pdf> [layout...]`: the path and layout names keep their
 *   typed spelling (the `PDF` keyword stays case-insensitive in the host
 *   parser); the whole remainder is preserved.
 * * `ATTOUT <path.csv>` / `ATTIN <path.csv>`: the tail is one opaque host
 *   read/written path with no second argument. A path with spaces is legal, and
 *   upper-casing it would address a different file on a case-sensitive
 *   filesystem, so the whole remainder is preserved.
 * * `LINETYPE`/`-LINETYPE CREATE … DESCRIPTION <text>`: only the `CREATE` form
 *   with a `DESCRIPTION` is a content tail (the description is stored). The
 *   `SET`/`DELETE` tails are names the host matches, so they keep the shared
 *   normal form.
 * * `-PARAMETERS …`: the whole tail is data. Parameter names are compared
 *   **exactly** by the parameter table and an expression may reference a
 *   name, so upper-casing it would address a different (or no) row.
 * * `DWGPROPS <FIELD> <text>` / `CUSTOM <name> <value>`: summary metadata text
 *   is stored verbatim and displayed as typed, so its case is content.
 * * `REVISION ADD <description> [DATE <date>] [APPROVED <name>]`: the revision
 *   description (and the optional date/approver tokens) are stored verbatim and
 *   displayed as typed, so their case is content. `DELETE`/`CLEAR` keywords and
 *   the uppercased label are matched case-insensitively by the host parser.
 * * Mechanical drawing/BOM/weldment text:
 *   - `BOMSET <item> PART <text>` / `BOMSET <item> <KEY> <text>`: the part name
 *     and an extra-column value are stored verbatim by the host (`value.trim()`
 *     keeps case). `QTY` is a number and the two-token clear form has no text,
 *     so both keep the shared normal form.
 *   - `BOMINSERT <part> [<qty>]`: the quoted or bare part token is stored
 *     verbatim; the quantity is a number.
 *   - `BOMCOLUMN ADD <KEY> [<HEADER>]` and `BOMDERIVED ADD <KEY> <HEADER…>
 *     <SOURCE>`: the header text is stored verbatim (the host uppercases the
 *     key and the derived source); the `DELETE` forms have no text and keep the
 *     normal form.
 *   - `BOMTEMPLATE HEADER <slot> <text>`: the header label is stored verbatim;
 *     `WIDTH`/`HEIGHT`/`RESET` are numeric/keyword forms and keep the normal
 *     form.
 *   - `BOMTEMPLATESAVE|APPLY|DELETE <name>`: template names are compared and
 *     stored case-sensitively (`preset.name == name`), so the name keeps its
 *     typed case.
 *   - `DRAWTITLE <title|sheet|scale> <text>`: the title-block text is stored
 *     verbatim; the field word is matched case-insensitively by the host.
 *   - `DRAWNOTE`, `GEOMTOL`, `SURFACEFINISH`, `HOLECALLOUT`: the free
 *     annotation text is stored verbatim; the optional `LEADER` keyword and
 *     coordinates and the optional `HEIGHT` keyword and height are
 *     case-insensitive/numbers, so preserving them is a no-op.
 *   - `DATUMPLANE`/`DATUMAXIS <X|Y|Z> <offset> [name]`: the optional name
 *     becomes the `DATUM_<name>` layer and is displayed as typed; without a
 *     name the tail is only the axis word and a number (normal form).
 *   - `WELDPROFILE ADD|RENAME|DELETE`: profile names are compared and stored
 *     case-sensitively; `ADD`'s kind word and dimensions stay readable
 *     (case-insensitive keyword and numbers).
 * * Shared-base typed lines mirrored by round 214 (round 215 case-preserving
 *   wiring):
 *   - `ACADINFO <path.json>`: the whole trimmed tail is one host-written path
 *     (the `.json` extension check is case-insensitive, the path itself is
 *     not), so a mixed-case file name keeps its spelling.
 *   - `HATCH`/`-HATCH PATTERNFILE <path.pat> [<name>]`: only the `PATTERNFILE`
 *     form carries a host-read path (and an optional pattern name); the path
 *     and name are opaque and kept byte for byte. `PATTERN <name>` is a
 *     built-in library keyword matched case-insensitively, so its form keeps
 *     the shared normal form.
 *   - `MLEADER [STYLE <name>] [DOGLEG …] [DOGLEGANGLE …] [ATTACH …]
 *     [TEXTANGLE|ANGLE …] [CONTENT MTEXT|BLOCK <name>|TOLERANCE] <x y x y>
 *     [text…]`: the optional style/block name and the trailing annotation text
 *     are content stored as typed; the option keywords are matched
 *     case-insensitively by the host parser.
 *   - `TEXT3D <x> <y> <z> <height> <extrusion> <font|-> <text…>`: the font token
 *     and the text remainder are kept verbatim (the text keeps its internal
 *     spacing and case); the five numbers are no-ops under preservation.
 *   - `SHAPE <name-or-code> <x> <y> [size] [rotation]`: a name-form shape is
 *     stored as `shape_name` byte for byte; a code form is digits only, so
 *     preserving it is a no-op.
 *   - `MINSERT <block> <rows> <cols> <row-spacing> <col-spacing> <x> <y>`: the
 *     block name resolves exact-first (case-insensitive fallback), so the
 *     block token keeps its typed spelling; the counts/coordinates are numbers.
 *   - `VPLAYER FREEZE|THAW|RESET <layer,...> [<viewport-index>]` /
 *     `REMOVEOVERRIDES`: layer names are user data resolved exact-first with a
 *     unique ASCII case-insensitive fallback, so the tail keeps its typed
 *     spelling; the operation word and `ALL` are case-insensitive in the host.
 */

/** First whitespace-delimited word, upper-cased; empty for an empty tail. */
function leadingWord(argument: string): string {
  const trimmed = argument.trimStart();
  const separated = trimmed.search(/\s/);
  const word = separated < 0 ? trimmed : trimmed.slice(0, separated);
  return word.toUpperCase();
}

/** Whether the tail has at least three whitespace-delimited tokens. */
function hasThirdToken(argument: string): boolean {
  const trimmed = argument.trim();
  return trimmed !== '' && trimmed.split(/\s+/).length >= 3;
}

/**
 * `BOMSET <item> PART <text>` / `BOMSET <item> <KEY> <text>`: the part name or
 * the extra-column value is stored verbatim. `QTY` is a number and the
 * two-token clear form has no text, so neither needs preservation.
 */
function bomSetCarriesText(argument: string): boolean {
  const parts = argument.trim().split(/\s+/);
  if (parts.length < 3) return false;
  const field = parts[1].toUpperCase();
  if (field === 'QTY') return false;
  return field === 'PART' || /^[A-Z0-9_]{1,16}$/.test(field);
}

const CASE_PRESERVING_ARGUMENTS: Readonly<Record<string, (argument: string) => boolean>> = Object.freeze({
  IMAGEATTACH: () => true,
  POINTCLOUDATTACH: () => true,
  '-POINTCLOUDATTACH': () => true,
  HATCHEDIT: hatchEditArgumentCarriesPath,
  TOLERANCE: () => true,
  SPLINEDIT: () => true,
  // `GEOGRAPHICLOCATION SET` stores a CRS name and a unit name (user content),
  // so the tail keeps the typed spelling; keywords are matched case-insensitively.
  GEOGRAPHICLOCATION: () => true,
  MLEADEREDIT: (argument) => /^TEXT(?:[ \t]|$)/.test(argument.trim()),
  TABLEEXPORT: () => true,
  BIMEXPORT: () => true,
  WELDCUTLISTEXPORT: () => true,
  MATLISTEXPORT: () => true,
  SHEETLISTEXPORT: () => true,
  REVISIONTABLEEXPORT: () => true,
  DESIGNTABLEEXPORT: () => true,
  DESIGNTABLEIMPORT: () => true,
  LOADFAMILY: () => true,
  LOADFAMILYTYPE: () => true,
  LOADFAMILYGEOM: () => true,
  // The schedule/legend titles are user content stored verbatim, while the
  // coordinates are numbers (case-preserving is a no-op for them).
  SCHEDULE: () => true,
  LEGEND: () => true,
  LINKIFC: () => true,
  LINKIFCMODEL: () => true,
  LINKREVIT: () => true,
  LINKREVITMODEL: () => true,
  DATAEXTRACTION: isDataExtractionPathArgument,
  EXPORTPDF: () => true,
  PUBLISH: () => true,
  // `FLATSHOT EXPORT <path.dxf>` carries a destination path whose typed case is
  // significant on a case-sensitive filesystem; `REPLACE` is matched
  // case-insensitively by the host parser, so preserving the whole tail is safe.
  FLATSHOT: () => true,
  // `WBLOCK`/`-WBLOCK` carry a block name and a destination path: both keep the
  // typed spelling (the selector stays upper-cased).
  WBLOCK: () => true,
  '-WBLOCK': () => true,
  // `BEDIT`/`-BEDIT` carry a block name: the exact spelling is significant for
  // the block-table lookup, so the tail keeps its typed case (the selector
  // stays upper-cased). `BCLOSE`'s SAVE/DISCARD is matched case-insensitively
  // by the host, so it needs no case-preserving tail.
  BEDIT: () => true,
  '-BEDIT': () => true,
  // `BSAVEAS <new-name>` creates a new block definition whose registered name
  // is the typed spelling (the host trims it), so the tail keeps its case; the
  // selector stays upper-cased.
  BSAVEAS: () => true,
  ATTOUT: isAttributeFilePathArgument,
  ATTIN: isAttributeFilePathArgument,
  // Classic attribute extraction: the output path, the `TEMPLATE <path>` tail
  // and the template path keep their typed spelling (the option keywords are
  // matched case-insensitively by the host parser).
  ATTEXT: isAttributeExtractionArgument,
  '-EATTEXT': isAttributeExtractionArgument,
  EATTEXT: isAttributeExtractionArgument,
  LINETYPE: linetypeCreateCarriesDescription,
  '-LINETYPE': linetypeCreateCarriesDescription,
  '-PARAMETERS': () => true,
  // Layer-state names and descriptions are user data stored verbatim (and the
  // typed grammar's keywords are matched case-insensitively by the host), so
  // the upper-cased normal form would alter a real name/description.
  LAYERSTATE: () => true,
  LAYERSTATESAVE: () => true,
  DWGPROPS: () => true,
  // Style table names are stored and displayed as typed; the argument words
  // stay case-insensitive in the host parser.
  DIMSTYLE: () => true,
  '-DIMSTYLE': () => true,
  // `FIELD <category> <name> [FORMAT <fmt>] AT x y [HEIGHT h]`: the AcVar
  // property name and a date/format picture are content the host matches
  // exactly (a `yyyy-MM-dd` picture is not the same as `YYYY-MM-DD`), while
  // the category and option keywords are matched case-insensitively.
  FIELD: () => true,
  MLEADERSTYLE: () => true,
  STYLE: () => true,
  '-STYLE': () => true,
  UCS: () => true,
  UCSMAN: () => true,
  SCALELISTEDIT: () => true,
  '-SCALELISTEDIT': () => true,
  // Scale names are stored verbatim (case and spaces), so the tail is kept.
  CANNOSCALE: () => true,
  MLSTYLE: () => true,
  // `KEYNOTEKEY ADD <key> <text...>` / `SETTYPE <family> <type>`: keys, texts
  // and family/type names are stored and matched by exact case.
  KEYNOTEKEY: () => true,
  SETTYPE: () => true,
  // `PURGE <KIND> <name>...`: object names are stored verbatim; the kind word
  // is matched case-insensitively by the host parser, so the tail keeps its
  // typed spelling byte for byte.
  PURGE: () => true,
  // Named-view names are stored and displayed as typed; the `VIEW`
  // SAVE/RESTORE/DELETE keyword is matched case-insensitively by the host
  // parser, and a quoted name keeps its exact spelling (including spaces).
  VIEW: () => true,
  '-VIEW': () => true,
  VIEWGO: () => true,
  NEWVIEW: () => true,
  SYSVDLG: () => true,
  TABLESTYLE: () => true,
  // ADR-0056: a macro name/path and a user message are opaque content tails
  // (a path keeps its case; a message must keep its exact words).
  ACTRECORD: () => true,
  ACTSTOP: () => true,
  '-ACTSTOP': () => true,
  ACTUSERINPUT: () => true,
  ACTUSERMESSAGE: () => true,
  '-ACTUSERMESSAGE': () => true,
  ACTMANAGER: () => true,
  // Material rows are user data: a document material name keeps its spelling,
  // and a `TEXTURE` key is the drawing's own hashed lower-case entry
  // (`textures/<key>`), so upper-casing it would address a different (or no)
  // library entry. The host still resolves names case-insensitively.
  PAINT: () => true,
  MATERIAL: () => true,
  // Concept names are user/document entries whose spelling is content: a scene
  // name, a block name and a group name are stored and displayed as typed. The
  // selectors stay upper-cased; the tail is forwarded byte for byte.
  SCENE: () => true,
  INSERT: () => true,
  '-INSERT': () => true,
  // `REPLACECOMPONENT <name>`: the tail names a document block definition and
  // its spelling is content (the host prefers an exact match over the
  // ASCII-case-insensitive fallback), so it is forwarded byte for byte. The
  // same selector is shared by the concept and mechanical panels.
  REPLACECOMPONENT: () => true,
  // `PHASING <name>`: a phase name is user data stored verbatim and matched
  // exactly against the document's phase list, so the tail keeps its typed
  // spelling while the selector stays upper-cased; the host owns validation.
  PHASING: () => true,
  // `COLORSCHEME <label> <min> <max> <color>`: the rule label is user data
  // stored verbatim and the color's hex digits keep their typed spelling (the
  // host normalizes it); the selector stays upper-cased.
  COLORSCHEME: () => true,
  // `WORKSETS <name> [ASSIGN]`: the workset name is user data stored verbatim
  // and matched exactly, so the tail keeps its typed spelling/spaces.
  WORKSETS: () => true,
  // `VIEWTEMPLATE SAVE|APPLY|DELETE <name>`: the template name is user data
  // stored verbatim and matched exactly, so the tail keeps its typed
  // spelling/spaces (the action keyword stays case-insensitive in the host).
  VIEWTEMPLATE: () => true,
  // `DESIGNOPTIONS <name> [ASSIGN]`: the option name is user data stored
  // verbatim, so the tail keeps its typed spelling/spaces (the trailing
  // `ASSIGN` keyword stays case-insensitive in the host).
  DESIGNOPTIONS: () => true,
  // `SCOPEBOX <x1> <y1> <x2> <y2> [name]`: the optional box name is user data
  // stored verbatim, so the tail keeps its typed spelling/spaces.
  SCOPEBOX: () => true,
  // `VIEWFILTER ...`: the filter name and category are user data stored
  // verbatim (the action keyword stays case-insensitive in the host parser),
  // so the tail keeps its typed spelling/spaces.
  VIEWFILTER: () => true,
  // `KEYNOTE <x> <y> <key>`: the key is stored and displayed verbatim, so the
  // tail keeps its typed spelling (the coordinates are numbers).
  KEYNOTE: () => true,
  // `GLOBALPARAM ...`: the parameter name and formula are stored verbatim (the
  // action word stays case-insensitive in the host parser), so the tail keeps
  // its typed spelling.
  GLOBALPARAM: () => true,
  // `SCOPECROP <name...>`: the scope-box name is user data matched verbatim, so
  // the tail keeps its typed spelling/spaces.
  SCOPECROP: () => true,
  // `ROOMTAG <x> <y> <name...>`: the room name is stored and displayed
  // verbatim, so the tail keeps its typed spelling/spaces.
  ROOMTAG: () => true,
  // `AREATAG`/`SPACETAG <x> <y> <name...>`: the annotation name is stored and
  // displayed verbatim, so the tail keeps its typed spelling/spaces.
  AREATAG: () => true,
  SPACETAG: () => true,
  // `SCHEDULEREFRESH <name...>`: the schedule name is user data matched
  // verbatim, so the tail keeps its typed spelling/spaces.
  SCHEDULEREFRESH: () => true,
  // `LEGENDREFRESH <name...>`: the legend name is user data matched verbatim,
  // so the tail keeps its typed spelling/spaces.
  LEGENDREFRESH: () => true,
  // `FAMILYTYPE DELETE|RENAME <family> <type> [<new-type>]`: the family, type
  // and new type names are stored text matched exactly, so the tail keeps its
  // typed spelling, spaces and quotes byte for byte (the action keyword stays
  // case-insensitive in the host parser).
  FAMILYTYPE: () => true,
  // `PROJECTINFO LIST|SET|CLEAR ...`: the value is user data; its case and
  // inner spaces are content, and the field token is matched
  // case-insensitively by the host parser.
  PROJECTINFO: () => true,
  // `ASSEMBLY <name...>`: the assembly name is stored verbatim, so the tail
  // keeps its typed spelling, case and inner spaces.
  ASSEMBLY: () => true,
  // `ASSEMBLYDELETE <name...>`: the name is user data matched verbatim, so the
  // tail keeps its typed spelling, case and inner spaces.
  ASSEMBLYDELETE: () => true,
  // `ASSEMBLYRENAME <old> <new>`: both names are user data matched verbatim,
  // so the tail keeps its typed spelling, case, spaces and quotes byte for
  // byte.
  ASSEMBLYRENAME: () => true,
  // `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: the optional
  // name is user data stored verbatim, so the tail keeps its typed spelling,
  // case and inner spaces.
  MULLION: () => true,
  // `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`: the optional
  // name is user data stored verbatim, so the tail keeps its typed spelling,
  // case and inner spaces.
  MULLIONH: () => true,
  // `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
  // [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
  // [NAME <name...>]`: the tail is numbers, the optional keyword groups,
  // the optional material and the optional group name, kept verbatim as typed
  // (keyword, material and name case are preserved).
  CURTAINGRID: () => true,
  // `ASSEMBLYVIEW <name...>`: the assembly name is user data matched
  // verbatim, so the tail keeps its typed spelling, case and inner spaces.
  ASSEMBLYVIEW: () => true,
  // `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`:
  // the tail is numbers, the optional keyword and the optional face-group
  // name, kept verbatim as typed (keyword and name case are preserved).
  CURTAINBYFACE: () => true,
  // `KEYNOTELEADER <x> <y> <dx> <dy> <key>`: the key is stored and displayed
  // verbatim, so the tail keeps its typed spelling (the offsets are numbers).
  KEYNOTELEADER: () => true,
  // `FAMILYTYPEEDIT <family> <type> <parameter> <value>`: the family, type,
  // parameter and value are stored text matched exactly, so the tail keeps its
  // typed spelling, spaces and quotes byte for byte.
  FAMILYTYPEEDIT: () => true,
  // `CONNECTION`/`STRUCTURALCONNECTION`: the connection type and optional name
  // are stored as typed content, so the tail is forwarded byte for byte.
  CONNECTION: () => true,
  STRUCTURALCONNECTION: () => true,
  // `-XREF DETACH|RELOAD|UNLOAD|BIND|INSERT "<name>"...` and
  // `-XREF PATH "<name>" "<newpath>"` (and the D/R/U/B/I/P abbreviations): the
  // keyword is matched case-insensitively by the host, while the reference name
  // is the drawing's stored key and a new path keeps its case/spaces, so the
  // tail keeps the typed spelling byte for byte.
  '-XREF': () => true,
  BLOCK: () => true,
  GROUP: () => true,
  '-GROUP': () => true,
  UNGROUP: () => true,
  GROUPEDIT: () => true,
  // ADR-0055 M3: attribute tags/values/prompts are user text. The selector is
  // upper-cased, the tail keeps the typed spelling byte for byte.
  ATTDEF: () => true,
  '-ATTDEF': () => true,
  ATTREDEF: () => true,
  ATTEDIT: () => true,
  '-ATTEDIT': () => true,
  ATTIPEDIT: () => true,
  GATTE: () => true,
  EATTEDIT: () => true,
  ATTSYNC: () => true,
  BATTORDER: () => true,
  // `BATTMAN EDIT ...`: the manager's typed definition patch. Tags, prompts and
  // defaults are user text, so the tail keeps its typed spelling byte for byte.
  BATTMAN: () => true,
  // `ADCINSERT <path> <kind> <name> [REDEFINE]`: the path and block name are
  // user data and keep their typed case; the host keywords stay
  // case-insensitive.
  ADCINSERT: () => true,
  // Drawing revision descriptions are stored verbatim; the action keyword is
  // matched case-insensitively and the DELETE label is uppercased by the host.
  REVISION: () => true,
  // Mechanical drawing/BOM/weldment text tails (see the comment above): the
  // selector stays upper-cased and the text the host stores verbatim keeps its
  // typed spelling. Keywords/numbers the host matches case-insensitively or
  // parses as numbers are unchanged by preserving them.
  BOMSET: bomSetCarriesText,
  BOMINSERT: () => true,
  BOMCOLUMN: (argument) => leadingWord(argument) === 'ADD',
  BOMDERIVED: (argument) => leadingWord(argument) === 'ADD',
  BOMTEMPLATE: (argument) => leadingWord(argument) === 'HEADER',
  BOMTEMPLATESAVE: () => true,
  BOMTEMPLATEAPPLY: () => true,
  BOMTEMPLATEDELETE: () => true,
  DRAWTITLE: () => true,
  DRAWNOTE: () => true,
  GEOMTOL: () => true,
  SURFACEFINISH: () => true,
  HOLECALLOUT: () => true,
  DATUMPLANE: hasThirdToken,
  DATUMAXIS: hasThirdToken,
  WELDPROFILE: () => true,
  // Round 214 shared-base lines whose tail carries a path, a user name or
  // stored text (see the comment above): the selector stays upper-cased and
  // the tail keeps its typed spelling.
  ACADINFO: () => true,
  HATCH: (argument) => leadingWord(argument) === 'PATTERNFILE',
  '-HATCH': (argument) => leadingWord(argument) === 'PATTERNFILE',
  MLEADER: () => true,
  TEXT3D: () => true,
  SHAPE: () => true,
  MINSERT: () => true,
  VPLAYER: () => true,
});

/**
 * The line as it will be sent to `cad_command`.
 *
 * `split.text` is the shared normal form, except when the selector's tail is one
 * of the case-preserving tails ([`CASE_PRESERVING_ARGUMENTS`]): then the
 * **selector** stays upper-cased and the tail keeps the typed text (including its
 * internal separators, exactly like `split.text` keeps them). Nothing is
 * resolved, quoted or re-spaced: the tail is forwarded byte for byte and the host
 * decides whether it exists or names what it is.
 */
export function commandTextForHost(split: SplitCommandText, text: unknown): string {
  if (split.argument === null) return split.text;
  const isCasePreserving = CASE_PRESERVING_ARGUMENTS[split.name];
  if (!isCasePreserving || !isCasePreserving(split.argument)) return split.text;
  const typed = String(text ?? '').trim();
  const separated = typed.search(/[ \t]/);
  if (separated < 0) return split.text;
  return `${split.name}${typed.slice(separated)}`;
}
