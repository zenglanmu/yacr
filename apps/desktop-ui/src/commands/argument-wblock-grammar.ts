// `WBLOCK <block-name> <path.dxf|path.dwg>` / `WBLOCK * <path>` /
// `WBLOCK SELECT <path>` (and the `-WBLOCK …` spellings): the typed export.
// This module is the local syntax mirror only; the host
// (`cad-ui-core::session::wblock` + `cad-app::app_wblock`) stays the authority
// for the block lookup, the selection validation, the export and every named
// refusal.
//
// Shape mirrored from the host parser: the first whitespace-delimited token is
// `*` (whole drawing), `SELECT` (current selection, ASCII case-insensitive) or
// the block name (no spaces; no AutoCAD-illegal punctuation). The whole trimmed
// remainder is the destination path (it may contain spaces), free of control
// characters, not a directory and ending in `.dxf` or `.dwg` (case-insensitive)
// in every mode. A line outside this shape is refused locally as
// `command.unsupported`; a line inside it is forwarded so the host names its
// semantic refusal (`wblock.unknown_block`, `wblock.selection_empty`,
// `wblock.selection_space`, `wblock.export_failed`, `wblock.write_failed`, …).
import type { ArgumentSpec } from './argument-spec.ts';

const ILLEGAL_BLOCK_NAME_CHARS = /[<>\/\\":;?*|=`']/;
const CONTROL_CHARACTERS = /[\u0000-\u001f\u007f-\u009f]/;

/** Whether the tail is one typed WBLOCK argument (mode/block + path). */
export function isWBlockArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || CONTROL_CHARACTERS.test(trimmed)) return false;
  const split = trimmed.search(/[ \t]/);
  if (split <= 0) return false;
  const block = trimmed.slice(0, split);
  const path = trimmed.slice(split).trim();
  const selectionMode = block.toLowerCase() === 'select';
  if (path === '') return false;
  if (block !== '*' && !selectionMode && ILLEGAL_BLOCK_NAME_CHARS.test(block)) return false;
  if (path.endsWith('/') || path.endsWith('\\')) return false;
  return /\.(dxf|dwg)$/i.test(path);
}

/** The `WBLOCK` / `-WBLOCK` rows spread into `ARGUMENT_COMMANDS`. */
export const WBLOCK_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  WBLOCK: Object.freeze({ parse: isWBlockArgument }),
  '-WBLOCK': Object.freeze({ parse: isWBlockArgument }),
});
