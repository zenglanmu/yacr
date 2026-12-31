// The BIM architecture/framing typed-argument grammars.
//
// These are **syntax** gates only: the host parses the same line and owns every
// semantic refusal (a zero wall thickness, an unselected column profile, a
// missing solid modeler). Keeping the local shape permissive (signed decimals,
// optional trailing name) means the user sees the host's named refusal instead of
// a local "unsupported".
//
// * `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`
// * `FLOOR|ROOF [thickness]`
// * `DOOR <offset> <width> <height>`
// * `WINDOW <offset> <width> <height> <sill>`
// * `OPENING <offset> <width> <height> <sill>` (wall-hosted rectangular opening; no leaf)
// * `OPENING FLOOR|ROOF <x> <y> <width> <depth>` (slab-hosted rectangular opening; no leaf)
// * `LEVEL <elevation> [name]`
// * `LEVELEDIT <name> ELEVATION <value>|NAME <new-name>|DELETE`
// * `GRIDLINE <x1> <y1> <x2> <y2> [name]`
// * `ROOM <name>`
// * `ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP|PLAN>`
// * `BEAM|BRACE <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`
// * `COLUMN <height> [name]`
// * `CEILING <thickness>`
// * `STAIR <x1> <y1> <x2> <y2> <width> <risers> <riser_height> [name]`
// * `RAMP <x1> <y1> <x2> <y2> <width> <rise> [name]`
// * `FOOTING <x> <y> <width> <depth> <height> [name]`
// * `DUCT|CABLETRAY <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`
// * `PIPE|CONDUIT <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`
// * `BIMAREA|BIMSPACE <name>`
// * `RAILING <x1> <y1> <x2> <y2> <height> <spacing> [name]`
// * `TRUSS <x1> <y1> <x2> <y2> <height> <panels> [name]`
// * `WALLFOUNDATION <x1> <y1> <x2> <y2> <width> <height> [name]`
// * `PILEFOUNDATION <x> <y> <diameter> <depth> [name]`
// * `REBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`
// * `REBARSET <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]`
// * `MECHANICALEQUIPMENT|PLUMBINGFIXTURE|ELECTRICALEQUIPMENT|LIGHTINGFIXTURE
//   <x> <y> <width> <depth> <height> [name]`
// * `DUCTFITTING <x> <y> <z> <width> <arm> <height> [name]`
// * `PIPEFITTING <x> <y> <z> <diameter> <arm> [name]`
// * `TAG [<x> <y>]`
// * `SYMBOL <x> <y> [label]`
// * `CALLOUT <x1> <y1> <x2> <y2> [name]`
// * `DUPLICATEVIEW <source> <new>`
// * `TOPOSURFACE [name]`
// * `BUILDINGPAD <x1> <y1> <x2> <y2> <thickness> [name]`
// * `BIMZONE <name>`
// * `HVACZONE <name>`
// * `MASSINSITU <height> [name]`
// * `MATERIALTAG [<x> <y>]`
// * `COLORFILLLEGEND <x> <y> [title]`
// * `PLATE <x1> <y1> <x2> <y2> <thickness> [name]`
// * `BOLTS <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]`
// * `WELDS <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]`
// * `PRECASTELEMENT <x1> <y1> <x2> <y2> <thickness> <height> [name]`
// * `PRECASTREBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`
// * `PRECASTCONNECTION <x> <y> <z> <size> [name]`
// * `PRECASTSEGMENT <x1> <y1> <x2> <y2> <count> <thickness> <height> [name]`
// * `SITESPLIT <x1> <y1> <x2> <y2> [name]`
// * `COVER <distance> [name]`
// * `WALLBYFACE <thickness> [name]`
// * `ROOFBYFACE <thickness> [name]`
// * `WORKPLANESET <X|Y|Z> <offset>`
// * `WORKPLANESHOW [ON|OFF|TOGGLE]`
// * `PHASING <name>`
// * `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`
// * `SHORTEN <START|END> <distance>`
// * `MITER <START|END> <angle_deg>`
// * `CORNERCUT <START|END> <leg>`
// * `COPE <START|END> <depth> <length>`
// * `CONNECTION <type> <width> <height> <thickness> [name]`
// * `MODIFYCONNECTION <width> <height> <thickness>`
// * `STRUCTURALCONNECTION <type> [name]`
// * `STEELAUTOMATION <width> <height> <thickness> <tolerance>`
// * `COPYMONITOR <dx> <dy> <dz>`
// * `COORDINATIONREVIEW` (bare)
// * `COLORSCHEME <label> <min> <max> <color>`
// * `WORKSETS <name> [ASSIGN]` (name may contain spaces; trailing ASSIGN is case-insensitive)
// * `SYNC` (bare)
// * `RELOADLATEST` (bare)
// * `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`
// * `OPENINGFREE <x> <y> <z> <width> <depth> <height>`
// * `FAMILYTYPEEDIT <family> <type> <parameter> <value>` (four quoted/unquoted fields)
// * `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <CIRCLE|ELLIPSE>`
// * `SCHEDULE <x> <y> [title]` (title may contain spaces)
// * `LEGEND <x> <y> [title]` (title may contain spaces)
// * `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]` (action
//   case-insensitive; name is the whole remaining text and may contain spaces)
// * `DESIGNOPTIONS <name> [ASSIGN]` (name may contain spaces; a trailing
//   `ASSIGN` token is case-insensitive and needs a non-empty name before it)
// * `PROJECTBASEPOINT|SURVEYPOINT <x> <y> <z>` (three signed decimals)
// * `SCOPEBOX <x1> <y1> <x2> <y2> [name]` (four signed decimals plus an
//   optional name that may contain spaces)
// * `VIEWFILTER [ADD|DELETE|APPLY|CLEAR|LIST ...]` (bare/`LIST`/`CLEAR` take
//   no argument; `DELETE|APPLY <name...>` takes at least one name token;
//   `ADD <name...> <category> [PARAM <parameter> <value...>]` takes at least
//   three tokens, or with a case-insensitive `PARAM` token at least two tokens
//   before it (`name` and `category`) and at least two after it (`parameter`
//   and one value token), at most one `PARAM`; action words are
//   case-insensitive)
// * `ROOMSEPARATOR|AREABOUNDARY|PROPERTYLINE` (exactly four signed decimals)
// * `KEYNOTE <x> <y> <key>` (two signed decimals plus one non-empty key token)
// * `GLOBALPARAM [ADD|SET <name> <formula...>|DELETE <name>|LIST]` (bare and
//   `LIST` take no argument; `DELETE` takes exactly one name token; `ADD`/`SET`
//   take a one-token name plus at least one formula token; actions are
//   case-insensitive)
// * `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>` (six signed decimals)
// * `SCOPECROP <name...>` (at least one token; the name is the whole remainder)
// * `ROOMTAG <x> <y> <name...>` (two signed decimals plus at least one name
//   token)
// * `KEYNOTELEADER <x> <y> <dx> <dy> <key>` (four signed decimals plus one
//   non-empty key token)
// * `SPOTELEVATION <x> <y>` (exactly two signed decimals)
// * `KEYNOTEKEY [ADD <key> <text...>|DELETE <key>|LIST]` (bare/`LIST` take no
//   argument; `DELETE` takes exactly one key token; `ADD` takes one key token
//   plus at least one text token; the key is `1..=64` characters and the text
//   `1..=128` characters, both without control characters; actions are
//   case-insensitive)
// * `SETTYPE <family> <type>` (two quoted/unquoted fields with the
//   `FAMILYTYPEEDIT` quoting rules; each trimmed field is `1..=64` characters
//   without control characters)
// * `SPOTCOORDINATE <x> <y>` (exactly two signed decimals)
// * `DETAIL <COARSE|MEDIUM|FINE>` (exactly one case-insensitive level token;
//   the host stays the authority for the session token and its display effect)
// * `AREATAG <x> <y> <name...>` / `SPACETAG <x> <y> <name...>` (two signed
//   decimals plus at least one name token; the trimmed name is `1..=64`
//   characters without control characters)
// * `SCHEDULEREFRESH <name...>` (the trimmed rest of the line is the schedule
//   name, `1..=64` characters without control characters; spaces and case are
//   preserved)
// * `LEGENDREFRESH <name...>` (the trimmed rest of the line is the legend name,
//   `1..=64` characters without control characters; spaces and case are
//   preserved)
// * `FAMILYTYPE DELETE <family> <type>` / `FAMILYTYPE RENAME <family> <type>
//   <new-type>` (quoted/unquoted fields with the `FAMILYTYPEEDIT` rules; the
//   action is case-insensitive `DELETE`/`RENAME`, the name fields are trimmed
//   `1..=64` characters)
// * `PROJECTINFO LIST` / `PROJECTINFO SET <field> <value...>` /
//   `PROJECTINFO CLEAR <field>` (whitespace-split tokens with quotes as
//   ordinary characters; `LIST` takes no argument, `SET` takes one of the
//   seven fields and a `1..=256`-character value, `CLEAR` one field; the
//   action and field tokens are case-insensitive and values keep their case
//   and inner spaces)
// * `ASSEMBLY <name...>` (at least one token; the tokens join with one space
//   and trim to a `1..=64`-character name without control characters; quotes
//   are ordinary characters; the host owns every semantic refusal)
// * `ASSEMBLYDELETE <name...>` (the same name grammar as `ASSEMBLY`; the host
//   owns every semantic refusal)
// * `ASSEMBLYVIEW <name...>` (the same name grammar as `ASSEMBLY`; the host
//   owns every semantic refusal)
// * `ASSEMBLYLIST` (no argument; only an empty tail is admitted)
// * `ASSEMBLYRENAME <old> <new>` (two quoted/unquoted fields with the
//   `FAMILYTYPEEDIT` rules; each trimmed field is `1..=64` characters
//   without control characters)
// * `MULLION <x> <y> <z> <height> <width> <depth> [name...]` (six finite
//   signed decimals plus an optional `1..=64`-character name without control
//   characters; the host owns the coordinate/size bounds)
// * `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//   [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
//   [NAME <name...>]`
//   (eight finite signed decimals plus an optional case-insensitive `PANEL`
//   keyword with one finite positive decimal thickness, then optional
//   `XPOS`/`ZPOS` groups of one or more finite signed decimal grid-line
//   positions, then an optional `MATERIAL` keyword whose tokens collect until
//   the `NAME` keyword or the end into a `1..=64`-character material without
//   control characters (`PANEL`/`XPOS`/`ZPOS`/`MATERIAL` words stay material
//   text), and finally an optional `NAME` keyword whose remaining tokens join
//   with one space into a `1..=64`-character group name without control
//   characters; `NAME` must be last, so keyword-looking tokens after it stay
//   name text; the host owns the coordinate/size/panel bounds, the position
//   range/order/count checks, the material/name validation and the frame cap)
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import {
  isAssemblyArgument,
  isAssemblyDeleteArgument,
  isAssemblyViewArgument,
  isAssemblyListArgument,
  isAssemblyRenameArgument,
  isFamilyTypeArgument,
  isFamilyTypeEditArgument,
  isMullionArgument,
  isMullionHArgument,
  isCurtainGridArgument,
  isCurtainByFaceArgument,
  isProjectInfoArgument,
  isSetTypeArgument,
} from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

/** The first `count` tokens are all decimal shapes. */
function numericPrefix(parts: readonly string[], count: number): boolean {
  return parts.length >= count && parts.slice(0, count).every(isSignedDecimal);
}

/** Whether one token is a non-negative digit run (host owns the zero/range check). */
function isDigits(text: string): boolean {
  return /^[0-9]+$/.test(text);
}

/**
 * `AREATAG`/`SPACETAG <x> <y> <name...>`: at least three tokens, the first
 * two finite signed decimals and the trimmed remainder a `1..=64`-character
 * name without control characters (the same contract the host parser holds).
 */
function isTagPlacementArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!isSignedDecimal(parts[0]) || !isSignedDecimal(parts[1])) return false;
  const name = parts.slice(2).join(' ').trim();
  return name.length > 0
    && Array.from(name).length <= 64
    && !/[\u0000-\u001f\u007f-\u009f]/.test(name);
}

/**
 * `SCHEDULEREFRESH <name...>`: the trimmed remainder is a `1..=64`-character
 * schedule name without control characters (spaces and case preserved).
 */
function isScheduleRefreshArgument(argument: string): boolean {
  const name = argument.trim();
  return name.length > 0
    && Array.from(name).length <= 64
    && !/[\u0000-\u001f\u007f-\u009f]/.test(name);
}

/**
 * `LEGENDREFRESH <name...>`: the trimmed remainder is a `1..=64`-character
 * legend name without control characters (spaces and case preserved).
 */
function isLegendRefreshArgument(argument: string): boolean {
  const name = argument.trim();
  return name.length > 0
    && Array.from(name).length <= 64
    && !/[\u0000-\u001f\u007f-\u009f]/.test(name);
}

const ELEVATION_DIRECTIONS = new Set(['FRONT', 'BACK', 'LEFT', 'RIGHT', 'TOP', 'PLAN']);

/** Whether one token is a case-insensitive `START`/`END` steel member end. */
function isSteelEndToken(text: string): boolean {
  const word = text.toUpperCase();
  return word === 'START' || word === 'END';
}

/** Whether one token is a `#RRGGBB` / `RRGGBB` color (case-insensitive). */
function isColorToken(text: string): boolean {
  const hex = text.startsWith('#') ? text.slice(1) : text;
  return /^[0-9a-fA-F]{6}$/.test(hex);
}

/** The architecture/framing selectors that take a typed argument. */
export const ARCHITECTURE_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  WALL: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  FLOOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && isSignedDecimal(parts[0]);
    },
  }),
  ROOF: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && isSignedDecimal(parts[0]);
    },
  }),
  DOOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3 && parts.every(isSignedDecimal);
    },
  }),
  WINDOW: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  OPENING: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 4) return parts.every(isSignedDecimal);
      if (parts.length === 5) {
        const host = parts[0].toUpperCase();
        return (host === 'FLOOR' || host === 'ROOF') && parts.slice(1).every(isSignedDecimal);
      }
      return false;
    },
  }),
  LEVEL: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  LEVELEDIT: Object.freeze({
    parse: (argument: string) => {
      const text = argument.trim();
      if (text.length === 0) return false;
      const upper = text.toUpperCase();
      const splitLast = (keyword: string): readonly [string, string] | null => {
        const needle = ` ${keyword} `;
        const index = upper.lastIndexOf(needle);
        if (index < 0) return null;
        return [text.slice(0, index).trim(), text.slice(index + needle.length).trim()] as const;
      };
      const elevation = splitLast('ELEVATION');
      if (elevation) {
        if (elevation[0].length === 0) return false;
        const parts = tokens(elevation[1]);
        return parts.length === 1 && isSignedDecimal(parts[0]);
      }
      const renamed = splitLast('NAME');
      if (renamed) return renamed[0].length > 0 && renamed[1].length > 0;
      if (upper.endsWith(' DELETE')) return text.slice(0, -7).trim().length > 0;
      return false;
    },
  }),
  GRIDLINE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 4) }),
  ROOM: Object.freeze({ parse: (argument: string) => argument.trim().length > 0 }),
  ELEVATION: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && ELEVATION_DIRECTIONS.has(parts[1].toUpperCase());
    },
  }),
  BEAM: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 8) }),
  BRACE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 8) }),
  COLUMN: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  CEILING: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && isSignedDecimal(parts[0]);
    },
  }),
  STAIR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 7
        && parts.slice(0, 5).every(isSignedDecimal)
        && isDigits(parts[5])
        && isSignedDecimal(parts[6]);
    },
  }),
  RAMP: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  FOOTING: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  DUCT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 8) }),
  CABLETRAY: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 8) }),
  PIPE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 7) }),
  CONDUIT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 7) }),
  BIMAREA: Object.freeze({ parse: (argument: string) => argument.trim().length > 0 }),
  BIMSPACE: Object.freeze({ parse: (argument: string) => argument.trim().length > 0 }),
  RAILING: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  TRUSS: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 6
        && parts.slice(0, 5).every(isSignedDecimal)
        && isDigits(parts[5]);
    },
  }),
  WALLFOUNDATION: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  PILEFOUNDATION: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 4) }),
  REBAR: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 7) }),
  REBARSET: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 7) }),
  MECHANICALEQUIPMENT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  PLUMBINGFIXTURE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  ELECTRICALEQUIPMENT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  LIGHTINGFIXTURE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  DUCTFITTING: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  PIPEFITTING: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  TAG: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 0 || (parts.length === 2 && parts.every(isSignedDecimal));
    },
  }),
  SYMBOL: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 2) }),
  CALLOUT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 4) }),
  DUPLICATEVIEW: Object.freeze({ parse: (argument: string) => tokens(argument).length === 2 }),
  // The host accepts an absent or arbitrary whole-remainder name, so the local
  // gate stays permissive and leaves every name/semantic refusal to the host.
  TOPOSURFACE: Object.freeze({ parse: () => true }),
  BUILDINGPAD: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  BIMZONE: Object.freeze({ parse: (argument: string) => argument.trim().length > 0 }),
  HVACZONE: Object.freeze({ parse: (argument: string) => argument.trim().length > 0 }),
  MASSINSITU: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  MATERIALTAG: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 0 || (parts.length === 2 && parts.every(isSignedDecimal));
    },
  }),
  COLORFILLLEGEND: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 2) }),
  PLATE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 5) }),
  BOLTS: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 8
        && parts.slice(0, 7).every(isSignedDecimal)
        && isDigits(parts[7]);
    },
  }),
  WELDS: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 7) }),
  PRECASTELEMENT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  PRECASTREBAR: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 7) }),
  PRECASTCONNECTION: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 4) }),
  PRECASTSEGMENT: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 7
        && parts.slice(0, 4).every(isSignedDecimal)
        && isDigits(parts[4])
        && parts.slice(5, 7).every(isSignedDecimal);
    },
  }),
  SITESPLIT: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 4) }),
  COVER: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  WALLBYFACE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  ROOFBYFACE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  WORKPLANESET: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2
        && ['X', 'Y', 'Z'].includes(parts[0].toUpperCase())
        && isSignedDecimal(parts[1]);
    },
  }),
  WORKPLANESHOW: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 0
        || (parts.length === 1 && ['ON', 'OFF', 'TOGGLE'].includes(parts[0].toUpperCase()));
    },
  }),
  PHASING: Object.freeze({
    parse: (argument: string) => argument.trim() !== '',
  }),
  CURTAINBYFACE: Object.freeze({ parse: (argument: string) => isCurtainByFaceArgument(argument) }),
  SHORTEN: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2
        && ['START', 'END'].includes(parts[0].toUpperCase())
        && isSignedDecimal(parts[1]);
    },
  }),
  MITER: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2
        && ['START', 'END'].includes(parts[0].toUpperCase())
        && isSignedDecimal(parts[1]);
    },
  }),
  CORNERCUT: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && isSteelEndToken(parts[0]) && isSignedDecimal(parts[1]);
    },
  }),
  COPE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3
        && isSteelEndToken(parts[0])
        && isSignedDecimal(parts[1])
        && isSignedDecimal(parts[2]);
    },
  }),
  CONNECTION: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 4
        && parts[0].length > 0
        && isSignedDecimal(parts[1])
        && isSignedDecimal(parts[2])
        && isSignedDecimal(parts[3]);
    },
  }),
  MODIFYCONNECTION: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3 && parts.every(isSignedDecimal);
    },
  }),
  STRUCTURALCONNECTION: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 1 && parts[0].length > 0;
    },
  }),
  STEELAUTOMATION: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  COPYMONITOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3 && parts.every(isSignedDecimal);
    },
  }),
  COORDINATIONREVIEW: Object.freeze({
    parse: (argument: string) => tokens(argument).length === 0,
  }),
  COLORSCHEME: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length < 4) return false;
      const split = parts.length - 3;
      const label = parts.slice(0, split).join(' ');
      return label.length > 0
        && isSignedDecimal(parts[split])
        && isSignedDecimal(parts[split + 1])
        && isColorToken(parts[split + 2]);
    },
  }),
  WORKSETS: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      // A trailing `ASSIGN` (case-insensitive) needs at least one name token
      // before it; without it the whole non-empty remainder is the name.
      if (parts[parts.length - 1].toUpperCase() === 'ASSIGN') return parts.length > 1;
      return true;
    },
  }),
  SYNC: Object.freeze({
    parse: (argument: string) => tokens(argument).length === 0,
  }),
  RELOADLATEST: Object.freeze({
    parse: (argument: string) => tokens(argument).length === 0,
  }),
  OPENINGPROFILE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 5
        && parts.slice(0, 4).every(isSignedDecimal)
        && ['CIRCLE', 'ELLIPSE', 'ARCH'].includes(parts[4].toUpperCase());
    },
  }),
  OPENINGFREE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 6 && parts.every(isSignedDecimal);
    },
  }),
  FAMILYTYPEEDIT: Object.freeze({ parse: isFamilyTypeEditArgument }),
  OPENINGPROFILESLAB: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 6
        && ['FLOOR', 'ROOF'].includes(parts[0].toUpperCase())
        && parts.slice(1, 5).every(isSignedDecimal)
        && ['CIRCLE', 'ELLIPSE'].includes(parts[5].toUpperCase());
    },
  }),
  SCHEDULE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 2
        && isSignedDecimal(parts[0])
        && isSignedDecimal(parts[1]);
    },
  }),
  LEGEND: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 2
        && isSignedDecimal(parts[0])
        && isSignedDecimal(parts[1]);
    },
  }),
  VIEWTEMPLATE: Object.freeze({
    parse: (argument: string) => {
      const text = argument.trim();
      if (text === '') return true;
      const parts = tokens(text);
      const action = parts[0].toUpperCase();
      if (action === 'LIST') return parts.length === 1;
      if (action === 'SAVE' || action === 'APPLY' || action === 'DELETE') return parts.length >= 2;
      return false;
    },
  }),
  DESIGNOPTIONS: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      // A trailing `ASSIGN` (case-insensitive) needs at least one name token
      // before it; without it the whole non-empty remainder is the name.
      if (parts[parts.length - 1].toUpperCase() === 'ASSIGN') return parts.length > 1;
      return true;
    },
  }),
  PROJECTBASEPOINT: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3 && parts.every(isSignedDecimal);
    },
  }),
  SURVEYPOINT: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3 && parts.every(isSignedDecimal);
    },
  }),
  SCOPEBOX: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 4 && parts.slice(0, 4).every(isSignedDecimal);
    },
  }),
  VIEWFILTER: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return true;
      const action = parts[0].toUpperCase();
      if (action === 'LIST' || action === 'CLEAR') return parts.length === 1;
      if (action === 'DELETE' || action === 'APPLY') return parts.length >= 2;
      if (action === 'ADD') {
        const params: number[] = [];
        for (let index = 1; index < parts.length; index += 1) {
          if (parts[index].toUpperCase() === 'PARAM') params.push(index);
        }
        if (params.length === 0) return parts.length >= 3;
        if (params.length > 1) return false;
        const paramIndex = params[0];
        return paramIndex >= 3 && parts.length - paramIndex - 1 >= 2;
      }
      return false;
    },
  }),
  ROOMSEPARATOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  AREABOUNDARY: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  PROPERTYLINE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  KEYNOTE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 3) return false;
      if (!isSignedDecimal(parts[0]) || !isSignedDecimal(parts[1])) return false;
      const key = parts[2];
      return key.length > 0 && !/[\u0000-\u001f\u007f-\u009f]/.test(key);
    },
  }),
  GLOBALPARAM: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return true;
      const action = parts[0].toUpperCase();
      if (action === 'LIST') return parts.length === 1;
      if (action === 'DELETE') return parts.length === 2;
      if (action === 'ADD' || action === 'SET') return parts.length >= 3;
      return false;
    },
  }),
  SECTIONBOX: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 6 && parts.every(isSignedDecimal);
    },
  }),
  SCOPECROP: Object.freeze({
    parse: (argument: string) => tokens(argument).length >= 1,
  }),
  ROOMTAG: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length >= 3 && isSignedDecimal(parts[0]) && isSignedDecimal(parts[1]);
    },
  }),
  KEYNOTELEADER: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 5) return false;
      if (!parts.slice(0, 4).every(isSignedDecimal)) return false;
      const key = parts[4];
      return key.length > 0 && !/[\u0000-\u001f\u007f-\u009f]/.test(key);
    },
  }),
  SPOTELEVATION: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  // Round-18 BIM: the keynote library rows, the type selector and the
  // spot-coordinate annotation. The bare `KEYNOTEKEY` is the LIST report, so
  // it does not require an argument.
  KEYNOTEKEY: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return true;
      if (parts.some(part => /[\u0000-\u001f\u007f-\u009f]/.test(part))) return false;
      const action = parts[0].toUpperCase();
      if (action === 'LIST') return parts.length === 1;
      if (action === 'DELETE') {
        if (parts.length !== 2) return false;
        const key = parts[1];
        return key.length > 0 && Array.from(key).length <= 64;
      }
      if (action === 'ADD') {
        if (parts.length < 3) return false;
        if (Array.from(parts[1]).length > 64) return false;
        const text = parts.slice(2).join(' ').trim();
        return text.length > 0 && Array.from(text).length <= 128;
      }
      return false;
    },
  }),
  SETTYPE: Object.freeze({
    requiresArgument: true,
    parse: isSetTypeArgument,
  }),
  SPOTCOORDINATE: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && parts.every(isSignedDecimal);
    },
  }),
  // Round-19 DETAIL: the session view detail level. One token, case-insensitive;
  // the host owns the session token and the display effect.
  DETAIL: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && ['COARSE', 'MEDIUM', 'FINE'].includes(parts[0].toUpperCase());
    },
  }),
  // Round-20 BIM: the static area-tag and space-tag annotations.
  AREATAG: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isTagPlacementArgument(argument),
  }),
  SPACETAG: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isTagPlacementArgument(argument),
  }),
  // Round-21 BIM: the in-place schedule refresh.
  SCHEDULEREFRESH: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isScheduleRefreshArgument(argument),
  }),
  // Round-22 BIM: the in-place legend refresh.
  LEGENDREFRESH: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isLegendRefreshArgument(argument),
  }),
  // Round-23 BIM: the family type row lifecycle.
  FAMILYTYPE: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isFamilyTypeArgument(argument),
  }),
  // Round-25 BIM: the document project information.
  PROJECTINFO: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isProjectInfoArgument(argument),
  }),
  // Round-26 BIM: the static assembly grouping marker.
  ASSEMBLY: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isAssemblyArgument(argument),
  }),
  // Round-27 BIM: the assembly delete and list management commands.
  ASSEMBLYDELETE: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isAssemblyDeleteArgument(argument),
  }),
  ASSEMBLYLIST: Object.freeze({
    parse: (argument: string) => isAssemblyListArgument(argument),
  }),
  // Round-28 BIM: rename one static assembly grouping marker in place.
  ASSEMBLYRENAME: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isAssemblyRenameArgument(argument),
  }),
  // Round-31 BIM: one exact vertical mullion solid.
  MULLION: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isMullionArgument(argument),
  }),
  // Round-36 BIM: one exact horizontal mullion solid.
  MULLIONH: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isMullionHArgument(argument),
  }),
  // Round-45 BIM: one exact curtain-wall grid of mullion solids.
  CURTAINGRID: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isCurtainGridArgument(argument),
  }),
  // Round-52 BIM: create one named view from a stored assembly marker.
  ASSEMBLYVIEW: Object.freeze({
    requiresArgument: true,
    parse: (argument: string) => isAssemblyViewArgument(argument),
  }),
});
