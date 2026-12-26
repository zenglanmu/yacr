// Typed-line normalization and the base-name/argument split the chrome and the
// host share, plus the case-preserving tail table.
import { hatchEditArgumentCarriesPath } from './argument-hatchedit.ts';
import { linetypeCreateCarriesDescription } from './argument-extras-grammar.ts';
import { isAttributeFilePathArgument } from './argument-attribute-grammar.ts';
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
 * Two kinds of tail are not keywords:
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
 */
const CASE_PRESERVING_ARGUMENTS: Readonly<Record<string, (argument: string) => boolean>> = Object.freeze({
  IMAGEATTACH: () => true,
  POINTCLOUDATTACH: () => true,
  '-POINTCLOUDATTACH': () => true,
  HATCHEDIT: hatchEditArgumentCarriesPath,
  TOLERANCE: () => true,
  MLEADEREDIT: (argument) => /^TEXT(?:[ \t]|$)/.test(argument.trim()),
  TABLEEXPORT: () => true,
  BIMEXPORT: () => true,
  WELDCUTLISTEXPORT: () => true,
  DESIGNTABLEEXPORT: () => true,
  DESIGNTABLEIMPORT: () => true,
  DATAEXTRACTION: isDataExtractionPathArgument,
  EXPORTPDF: () => true,
  PUBLISH: () => true,
  ATTOUT: isAttributeFilePathArgument,
  ATTIN: isAttributeFilePathArgument,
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
