// `BEDIT <block-name>` / `-BEDIT <block-name>`, `BCLOSE SAVE|DISCARD` and
// `BSAVEAS <new-name>`: the local syntax mirror of the bounded block-definition
// editor. The host remains the semantic authority (block-name resolution against
// the drawing, every `bedit.*`/`bclose.*`/`bsaveas.*` refusal); these predicates
// only admit the typed line before IPC.
//
// `BEDIT`/`-BEDIT` take one trimmed, single-line block name whose case is
// preserved (`CASE_PRESERVING_ARGUMENTS` in `commands.ts`); `BSAVEAS` takes one
// new block name in the same grammar (the host owns duplicates and the
// `bsaveas.*` refusals); `BCLOSE` takes `SAVE` or `DISCARD` case-insensitively.
// A bare `BEDIT` is admitted by name (the host answers `bedit.needs_block`); a
// bare `BCLOSE` is admitted by name (the host answers `bclose.needs_option`); a
// bare `BSAVEAS` is admitted by name (the host answers `bsaveas.needs_name`). A
// line outside this shape is refused locally as `command.unsupported`.
import type { ArgumentSpec } from './argument-spec.ts';

/** `BEDIT <block-name>` / `-BEDIT <block-name>`: one trimmed, non-empty, single-line name. */
export function isBEditNameArgument(argument: string): boolean {
  const name = argument.trim();
  return name !== '' && !name.includes('\r') && !name.includes('\n');
}

/** `BSAVEAS <new-name>`: one trimmed, non-empty, single-line new block name. */
export function isBSaveAsNameArgument(argument: string): boolean {
  return isBEditNameArgument(argument);
}

/** `BCLOSE SAVE|DISCARD`: the two case-insensitive options. */
export function isBCloseArgument(argument: string): boolean {
  const text = argument.trim().toUpperCase();
  return text === 'SAVE' || text === 'DISCARD';
}

/** The `BEDIT` / `-BEDIT` / `BCLOSE` / `BSAVEAS` rows spread into `ARGUMENT_COMMANDS`. */
export const BLOCK_EDIT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  BEDIT: Object.freeze({ parse: isBEditNameArgument }),
  '-BEDIT': Object.freeze({ parse: isBEditNameArgument }),
  BCLOSE: Object.freeze({ parse: isBCloseArgument }),
  BSAVEAS: Object.freeze({ parse: isBSaveAsNameArgument }),
});
