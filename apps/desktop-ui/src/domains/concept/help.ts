// Local help catalog for the concept profile.
//
// Every row is derived from the real command-bearing toolbar and menu items and
// the live shortcut tables. The catalog adds no tool of its own: an item with
// no command (an action, a view row, a disabled row) and any command
// the concept domain does not admit never become an entry. Labels and hints
// reuse the existing catalog keys; the shortcut category is a live view over
// the current default and override bindings.
import type { RibbonItem, RibbonPanel } from '../../ribbon/ribbon-model.ts';
import type { IconName } from '../../icons.tsx';
import { commandAllowedInDomain } from '../../commands/command-domains.ts';
import { CONCEPT_MENUS } from './menus.ts';
import {
  CONCEPT_COMMAND_TOOL_KEYS,
  CONCEPT_TOOLBAR,
  conceptToolKeyForCommand,
} from './toolbar.ts';
import { CONCEPT_TOOL_HINTS } from './status-hints.ts';
import {
  activeShortcutForCommandIn,
  shortcutKeyLabel,
} from './shortcut-overrides.ts';
import type { ConceptShortcutOverrides } from './shortcut-overrides.ts';

export type ConceptHelpToolCategoryId = 'draw' | 'edit' | 'view' | 'file';
export type ConceptHelpCategoryId = 'all' | ConceptHelpToolCategoryId | 'shortcuts';

export interface ConceptHelpCategory {
  readonly id: ConceptHelpCategoryId;
  readonly labelKey: string;
}

export interface ConceptHelpEntry {
  /** The canonical command token the tool runs. */
  readonly command: string;
  /** Catalog key for the tool's own name. */
  readonly labelKey: string;
  /** Catalog key for the tool's hint, or `null` when it has no hint. */
  readonly hintKey: string | null;
  /** Glyph name shared with the toolbar/menu row. */
  readonly icon: IconName;
  /** The topic this tool is grouped under. */
  readonly category: ConceptHelpToolCategoryId;
}

/** The sidebar order: all tools, the four topics, then the shortcut view. */
export const CONCEPT_HELP_CATEGORIES: readonly ConceptHelpCategory[] = Object.freeze([
  { id: 'all', labelKey: 'concept.help.category.all' },
  { id: 'draw', labelKey: 'concept.help.category.draw' },
  { id: 'edit', labelKey: 'concept.help.category.edit' },
  { id: 'view', labelKey: 'concept.help.category.view' },
  { id: 'file', labelKey: 'concept.help.category.file' },
  { id: 'shortcuts', labelKey: 'concept.help.category.shortcuts' },
]);

interface HelpDraft {
  readonly labelKey: string;
  readonly icon: IconName;
  hintKey: string | null;
  readonly tabs: Set<string>;
  readonly toolbarGroups: Set<string>;
}

interface HelpSource {
  readonly tab?: string;
  readonly toolbarGroup?: string;
}

function normalizeCommand(input: unknown): string | null {
  if (typeof input !== 'string') return null;
  const token = input.trim().toUpperCase();
  return token.length === 0 ? null : token;
}

function visitItem(item: RibbonItem, source: HelpSource, drafts: Map<string, HelpDraft>): void {
  const command = item.pendingKey === undefined
    && 'command' in item
    && typeof item.command === 'string'
    ? normalizeCommand(item.command)
    : null;
  if (command !== null && commandAllowedInDomain(command, 'concept')) {
    const existing = drafts.get(command);
    if (existing === undefined) {
      drafts.set(command, {
        labelKey: item.labelKey,
        icon: item.icon as IconName,
        hintKey: item.hintKey ?? null,
        tabs: new Set<string>(source.tab === undefined ? [] : [source.tab]),
        toolbarGroups: new Set<string>(
          source.toolbarGroup === undefined ? [] : [source.toolbarGroup],
        ),
      });
    } else {
      if (existing.hintKey === null && item.hintKey !== undefined) existing.hintKey = item.hintKey;
      if (source.tab !== undefined) existing.tabs.add(source.tab);
      if (source.toolbarGroup !== undefined) existing.toolbarGroups.add(source.toolbarGroup);
    }
  }
  for (const variant of item.variants ?? []) visitItem(variant, source, drafts);
}

function visitPanels(panels: readonly RibbonPanel[], source: HelpSource, drafts: Map<string, HelpDraft>): void {
  for (const panel of panels) {
    for (const item of panel.items) visitItem(item, source, drafts);
  }
}

function classify(draft: HelpDraft): ConceptHelpToolCategoryId {
  if (
    draft.tabs.has('draw')
    || draft.toolbarGroups.has('concept.drawing')
    || draft.toolbarGroups.has('concept.construction')
  ) {
    return 'draw';
  }
  if (
    draft.tabs.has('view')
    || draft.tabs.has('camera')
    || draft.toolbarGroups.has('concept.camera')
    || draft.toolbarGroups.has('concept.views')
  ) {
    return 'view';
  }
  if (
    draft.tabs.has('edit')
    || draft.tabs.has('tools')
    || draft.tabs.has('window')
    || draft.toolbarGroups.has('concept.edit')
    || draft.toolbarGroups.has('concept.solid')
    || draft.toolbarGroups.has('concept.getting_started')
  ) {
    return 'edit';
  }
  return 'file';
}

function buildEntries(): readonly ConceptHelpEntry[] {
  const drafts = new Map<string, HelpDraft>();
  for (const panel of CONCEPT_TOOLBAR) {
    for (const item of panel.items) visitItem(item, { toolbarGroup: panel.id }, drafts);
  }
  // The toolbar loop above keeps the public reading order; the menu walk adds
  // the rows that only live in the menubar (File commands, groups, layers).
  for (const tab of CONCEPT_MENUS) {
    visitPanels(tab.panels, { tab: tab.id }, drafts);
  }
  const entries: ConceptHelpEntry[] = [];
  for (const [command, draft] of drafts) {
    const toolKey = conceptToolKeyForCommand(command);
    const hintKey = draft.hintKey
      ?? (toolKey === null ? null : CONCEPT_TOOL_HINTS[toolKey] ?? null);
    entries.push(Object.freeze({
      command,
      labelKey: draft.labelKey,
      hintKey,
      icon: draft.icon,
      category: classify(draft),
    }));
  }
  return Object.freeze(entries);
}

/** Every real concept command, in toolbar/menu presentation order. */
export const CONCEPT_HELP_ENTRIES: readonly ConceptHelpEntry[] = buildEntries();

const BY_COMMAND: ReadonlyMap<string, ConceptHelpEntry> = (() => {
  const index = new Map<string, ConceptHelpEntry>();
  for (const entry of CONCEPT_HELP_ENTRIES) index.set(entry.command, entry);
  return index;
})();

/** The help entry for a command token, or `null` when it has no real row. */
export function conceptHelpEntryForCommand(command: unknown): ConceptHelpEntry | null {
  const token = normalizeCommand(command);
  return token === null ? null : BY_COMMAND.get(token) ?? null;
}

/**
 * The real help row for an active tool key, or `null` when the tool starts no
 * catalog command. Keys mirror `CONCEPT_COMMAND_TOOL_KEYS`; a tool key with no
 * command row never yields a link.
 */
export function conceptHelpEntryForToolKey(toolKey: unknown): ConceptHelpEntry | null {
  if (typeof toolKey !== 'string') return null;
  const key = toolKey.trim().toLowerCase();
  if (key.length === 0) return null;
  for (const [command, mappedKey] of Object.entries(CONCEPT_COMMAND_TOOL_KEYS)) {
    if (mappedKey !== key) continue;
    const entry = conceptHelpEntryForCommand(command);
    if (entry !== null) return entry;
  }
  return null;
}

/** The display label of a command's current binding (custom, default, or none). */
export function conceptHelpEntryShortcut(
  command: unknown,
  overrides: ConceptShortcutOverrides,
): string | null {
  return shortcutKeyLabel(activeShortcutForCommandIn(overrides, command));
}

/** Whether one entry matches a case-insensitive search over its real fields. */
export function conceptHelpEntryMatches(
  entry: ConceptHelpEntry,
  query: string,
  overrides: ConceptShortcutOverrides,
  localize: (key: string) => string,
): boolean {
  const needle = query.trim().toLowerCase();
  if (needle.length === 0) return true;
  const label = localize(entry.labelKey).toLowerCase();
  const hint = entry.hintKey === null ? '' : localize(entry.hintKey).toLowerCase();
  const shortcut = (conceptHelpEntryShortcut(entry.command, overrides) ?? '').toLowerCase();
  return label.includes(needle)
    || entry.command.toLowerCase().includes(needle)
    || hint.includes(needle)
    || shortcut.includes(needle);
}

/** Filter the catalog by category and search text. */
export function filterConceptHelpEntries(
  entries: readonly ConceptHelpEntry[],
  category: ConceptHelpCategoryId,
  query: string,
  overrides: ConceptShortcutOverrides,
  localize: (key: string) => string,
): readonly ConceptHelpEntry[] {
  return entries.filter(entry => {
    if (category === 'shortcuts') {
      if (conceptHelpEntryShortcut(entry.command, overrides) === null) return false;
    } else if (category !== 'all' && entry.category !== category) {
      return false;
    }
    return conceptHelpEntryMatches(entry, query, overrides, localize);
  });
}

/** The keys the Help Center entry list handles for focus movement, never activation. */
export const HELP_ENTRY_NAV_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled Help Center entry-list key. */
export type HelpEntryNavKey = (typeof HELP_ENTRY_NAV_KEYS)[number];

/** Whether a key moves focus in the Help Center entry list. */
export function isHelpEntryNavKey(key: string): key is HelpEntryNavKey {
  return (HELP_ENTRY_NAV_KEYS as readonly string[]).includes(key);
}

/** The outcome of one entry-list key: whether it was handled and where focus goes. */
export interface HelpEntryNavigation {
  readonly handled: boolean;
  /** The entry to focus, or `null` when focus stays on the current row. */
  readonly target: string | null;
}

/**
 * Move focus between the visible Help Center entries for one arrow/Home/End key.
 *
 * The list is one column of real entry buttons, so arrow keys move by one
 * visible row and clamp at the top/bottom edges instead of wrapping. `ids` is
 * the current filtered list (tools and the shortcut view share the same rows);
 * an empty list or a current entry that is no longer visible never targets a
 * nonexistent row. Enter/Space and other keys are not list-nav keys, so native
 * button activation and the surrounding controls stay untouched.
 */
export function helpEntryNavigation(
  ids: readonly string[],
  current: string | null,
  key: string,
): HelpEntryNavigation {
  if (!isHelpEntryNavKey(key)) return { handled: false, target: null };
  const count = ids.length;
  if (count === 0) return { handled: true, target: null };
  const index = current === null ? -1 : ids.indexOf(current);
  if (index < 0) return { handled: true, target: null };
  let next = index;
  if (key === 'ArrowUp') {
    if (index > 0) next = index - 1;
  } else if (key === 'ArrowDown') {
    if (index + 1 < count) next = index + 1;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : ids[next] };
}

export type ConceptHelpRunBlock = 'busy' | 'no_document' | 'unavailable' | null;

/**
 * Why the Run Tool button is unavailable, or `null` when it may dispatch.
 * The shell's admission (`canCommand`) is the authority; a command in flight
 * blocks a second click and a closed document reports the neutral no-document
 * sentence instead of a generic refusal.
 */
export function conceptHelpRunBlock(
  command: unknown,
  canCommand: boolean,
  busy: boolean,
  documentOpen: boolean,
): ConceptHelpRunBlock {
  if (typeof command !== 'string' || command.trim().length === 0) return 'unavailable';
  if (busy) return 'busy';
  if (!canCommand) return documentOpen ? 'unavailable' : 'no_document';
  return null;
}
