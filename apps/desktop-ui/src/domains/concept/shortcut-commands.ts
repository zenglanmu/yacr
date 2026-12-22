// The real command vocabulary the Shortcuts editor may bind.
//
// A bindable command must be an actual command token in the concept profile's
// own toolbar/menu surfaces and must pass the shared per-domain admission rule.
// That keeps the editor from offering an invented function or a command the
// concept domain would refuse, while still including shared-base commands the
// concept UI exposes (File/Edit/View tools, for example).
import type { RibbonItem, RibbonPanel } from '../../ribbon/ribbon-model.ts';
import { commandAllowedInDomain } from '../../commands/command-domains.ts';
import { CONCEPT_MENUS } from './menus.ts';
import { CONCEPT_TOOLBAR } from './toolbar.ts';
import { CONCEPT_DEFAULT_SHORTCUTS } from './shortcut-defaults.ts';

export interface ConceptShortcutCommandEntry {
  /** The canonical command token (uppercase). */
  readonly command: string;
  /** Catalog key for the function's name. */
  readonly labelKey: string;
}

/** Canonicalize a command token (trim + uppercase); `null` when empty. */
export function normalizeShortcutCommand(input: unknown): string | null {
  if (typeof input !== 'string') return null;
  const command = input.trim().toUpperCase();
  return command.length === 0 ? null : command;
}

function visitItem(
  item: RibbonItem,
  seen: Set<string>,
  entries: ConceptShortcutCommandEntry[],
): void {
  const raw = 'command' in item && typeof item.command === 'string' ? item.command : null;
  const command = normalizeShortcutCommand(raw);
  if (
    command !== null
    && !seen.has(command)
    && commandAllowedInDomain(command, 'concept')
  ) {
    seen.add(command);
    entries.push(Object.freeze({ command, labelKey: item.labelKey }));
  }
  for (const variant of item.variants ?? []) visitItem(variant, seen, entries);
}

/**
 * Real concept commands in toolbar/menu presentation order, each with the
 * label of its first real surface item. Duplicate command tokens (Erase and
 * Make Component appear in several menus) keep the first label only.
 */
export const CONCEPT_SHORTCUT_COMMANDS: readonly ConceptShortcutCommandEntry[] = (() => {
  const entries: ConceptShortcutCommandEntry[] = [];
  const seen = new Set<string>();
  const panels: readonly RibbonPanel[] = [
    ...CONCEPT_TOOLBAR,
    ...CONCEPT_MENUS.flatMap(tab => [...tab.panels]),
  ];
  for (const panel of panels) {
    for (const item of panel.items) visitItem(item, seen, entries);
  }
  return Object.freeze(entries);
})();

const BINDABLE_COMMANDS: ReadonlySet<string> = new Set([
  ...CONCEPT_SHORTCUT_COMMANDS.map(entry => entry.command),
  ...Object.values(CONCEPT_DEFAULT_SHORTCUTS),
]);

/** Whether a token is a real concept command the editor may bind. */
export function isBindableConceptCommand(input: unknown): boolean {
  const command = normalizeShortcutCommand(input);
  return command !== null && BINDABLE_COMMANDS.has(command);
}
