// The Components panel's command helpers.
//
// The panel wires the block actions to the ordinary typed selectors:
// `INSERT <name>` starts the insertion capture with the block name supplied up
// front (one click then places it), `BLOCK <name>` starts the definition
// capture from the current selection, and `REPLACECOMPONENT <name>` retargets
// the selected component instance(s) to that block definition (keeping their
// transform and attributes). The command layer owns every semantic refusal
// (unknown block, empty selection, non-component selection, duplicate name, …).

/** Trim a user/block name to the one-line form the typed grammar accepts. */
function commandName(name: unknown): string | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (trimmed === '' || trimmed.includes('\n') || trimmed.includes('\r')) return null;
  return trimmed;
}

/** `INSERT <block>` for a listed block definition, or `null` when unnamed. */
export function componentInsertCommand(name: unknown): string | null {
  const trimmed = commandName(name);
  return trimmed === null ? null : `INSERT ${trimmed}`;
}

/** `BLOCK <name>` for the "create from selection" action, or `null` when blank. */
export function componentDefineCommand(name: unknown): string | null {
  const trimmed = commandName(name);
  return trimmed === null ? null : `BLOCK ${trimmed}`;
}

/**
 * `REPLACECOMPONENT <name>` for the "Replace selected" action, or `null` when
 * the name cannot be sent.
 *
 * The host replaces the selected component instance(s) with the named block
 * definition and keeps their transform and attributes. This is **not** the
 * full-drawing replace-every-reference-by-block-name command, has no external
 * file picker and no block gallery; empty selection, non-component selection
 * and unknown block names stay the host's named refusals. The name uses the
 * same one-line trim rule as `INSERT`/`BLOCK`.
 */
export function componentReplaceCommand(name: unknown): string | null {
  const trimmed = commandName(name);
  return trimmed === null ? null : `REPLACECOMPONENT ${trimmed}`;
}

/**
 * `MAKEUNIQUE` for the "make unique" action.
 *
 * The command reads the current selection: it clones the one selected INSERT's
 * block definition and retargets only that instance. Multi-selection and nested
 * (block-member) editing are not modelled, so the panel always dispatches the
 * bare selector and lets the command layer refuse by name.
 */
export function componentMakeUniqueCommand(): string {
  return 'MAKEUNIQUE';
}
