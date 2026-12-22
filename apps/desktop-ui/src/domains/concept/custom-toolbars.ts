// Custom toolbar definitions for the concept profile.
//
// Chrome-local session state: custom toolbars live beside the built-in
// visibility preferences but never enter the document, the host or any IPC
// call. The Toolbars window edits this store, and the top chrome renders each
// visible custom toolbar through the same shared toolbar items and button
// helpers as the built-in surfaces.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { CONCEPT_TOOLBAR } from './toolbar.ts';

export interface CustomToolbar {
  readonly id: string;
  readonly name: string;
  readonly tools: readonly string[];
}

export interface CustomToolbarsSnapshot {
  readonly toolbars: readonly CustomToolbar[];
  readonly hidden: readonly string[];
}

export interface CustomToolbarTool {
  readonly id: string;
  readonly item: RibbonItem;
}

export type CustomToolbarError =
  | 'name_required'
  | 'name_invalid'
  | 'name_duplicate'
  | 'tool_unknown'
  | 'tool_duplicate'
  | 'not_found';

export type CustomToolbarCreateResult =
  | { readonly ok: true; readonly id: string }
  | { readonly ok: false; readonly error: CustomToolbarError };

export type CustomToolbarUpdateResult =
  | { readonly ok: true }
  | { readonly ok: false; readonly error: CustomToolbarError };

const MAX_NAME_LENGTH = 64;

function isRealItem(item: RibbonItem): boolean {
  if (typeof item.pendingKey === 'string') return false;
  return typeof item.command === 'string'
    || typeof item.standardView === 'string'
    || typeof item.viewPreset === 'string'
    || typeof item.action === 'string';
}

function collectTools(): CustomToolbarTool[] {
  const seen = new Set<string>();
  const tools: CustomToolbarTool[] = [];
  for (const group of CONCEPT_TOOLBAR) {
    for (const item of group.items) {
      if (!isRealItem(item) || seen.has(item.id)) continue;
      seen.add(item.id);
      tools.push(Object.freeze({ id: item.id, item }));
    }
  }
  return tools;
}

/** Every tool a custom toolbar may hold, in the built-in column order. */
export const CONCEPT_CUSTOM_TOOLBAR_TOOLS: readonly CustomToolbarTool[] = Object.freeze(collectTools());

const TOOL_BY_ID = new Map<string, RibbonItem>(
  CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => [tool.id, tool.item] as const),
);

/** The shared toolbar item behind an id, or `null` for an unknown id. */
export function customToolbarToolItem(id: string): RibbonItem | null {
  return TOOL_BY_ID.get(id) ?? null;
}

/** Whether `id` names a real tool a custom toolbar may hold. */
export function isCustomToolbarToolId(id: string): boolean {
  return TOOL_BY_ID.has(id);
}

const EMPTY_STATE: CustomToolbarsSnapshot = Object.freeze({
  toolbars: Object.freeze([]),
  hidden: Object.freeze([]),
});

let state: CustomToolbarsSnapshot = EMPTY_STATE;
let nextSeq = 1;
const LISTENERS = new Set<() => void>();

function publish(next: CustomToolbarsSnapshot): void {
  state = next;
  for (const listener of [...LISTENERS]) listener();
}

/** The current custom toolbar snapshot; the object stays the same until a change. */
export function customToolbarsSnapshot(): CustomToolbarsSnapshot {
  return state;
}

/** Subscribe to custom toolbar changes; returns the unsubscribe function. */
export function subscribeCustomToolbars(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

function normalizedName(value: unknown):
  | { readonly ok: true; readonly name: string }
  | { readonly ok: false; readonly error: CustomToolbarError } {
  if (typeof value !== 'string') return { ok: false, error: 'name_required' };
  const name = value.trim();
  if (name.length === 0) return { ok: false, error: 'name_required' };
  if ([...name].length > MAX_NAME_LENGTH) return { ok: false, error: 'name_invalid' };
  if (/[\u0000-\u001f\u007f]/.test(name)) return { ok: false, error: 'name_invalid' };
  return { ok: true, name };
}

function nameTaken(name: string, exceptId: string | null): boolean {
  const key = name.toLowerCase();
  return state.toolbars.some(toolbar =>
    toolbar.id !== exceptId && toolbar.name.toLowerCase() === key);
}

function normalizedTools(value: unknown):
  | { readonly ok: true; readonly tools: readonly string[] }
  | { readonly ok: false; readonly error: CustomToolbarError } {
  if (!Array.isArray(value)) return { ok: false, error: 'tool_unknown' };
  const tools: string[] = [];
  const seen = new Set<string>();
  for (const raw of value) {
    if (typeof raw !== 'string' || !TOOL_BY_ID.has(raw)) return { ok: false, error: 'tool_unknown' };
    if (seen.has(raw)) return { ok: false, error: 'tool_duplicate' };
    seen.add(raw);
    tools.push(raw);
  }
  return { ok: true, tools: Object.freeze(tools) };
}

/**
 * Create a custom toolbar. The name is trimmed and must be non-empty, at most
 * 64 characters, free of control characters and unique among custom toolbars
 * (case-insensitively). Every tool id must be a real toolbar tool and appear
 * at most once; an empty tool list is allowed.
 */
export function createCustomToolbar(name: string, toolIds: readonly string[] = []): CustomToolbarCreateResult {
  const checkedName = normalizedName(name);
  if (!checkedName.ok) return checkedName;
  if (nameTaken(checkedName.name, null)) return { ok: false, error: 'name_duplicate' };
  const checkedTools = normalizedTools(toolIds);
  if (!checkedTools.ok) return checkedTools;
  const id = `custom.${nextSeq}`;
  nextSeq += 1;
  const toolbar: CustomToolbar = Object.freeze({
    id,
    name: checkedName.name,
    tools: checkedTools.tools,
  });
  publish(Object.freeze({
    hidden: state.hidden,
    toolbars: Object.freeze([...state.toolbars, toolbar]),
  }));
  return { ok: true, id };
}

/** Rename one custom toolbar. Unknown ids and invalid names are refused. */
export function renameCustomToolbar(id: string, name: string): CustomToolbarUpdateResult {
  const existing = state.toolbars.find(toolbar => toolbar.id === id);
  if (!existing) return { ok: false, error: 'not_found' };
  const checkedName = normalizedName(name);
  if (!checkedName.ok) return checkedName;
  if (nameTaken(checkedName.name, id)) return { ok: false, error: 'name_duplicate' };
  if (existing.name === checkedName.name) return { ok: true };
  const nextName = checkedName.name;
  publish(Object.freeze({
    hidden: state.hidden,
    toolbars: Object.freeze(state.toolbars.map(toolbar => toolbar.id === id
      ? Object.freeze({ id: toolbar.id, name: nextName, tools: toolbar.tools })
      : toolbar)),
  }));
  return { ok: true };
}

/** Delete one custom toolbar and its visibility entry. */
export function deleteCustomToolbar(id: string): boolean {
  if (!state.toolbars.some(toolbar => toolbar.id === id)) return false;
  publish(Object.freeze({
    hidden: Object.freeze(state.hidden.filter(entry => entry !== id)),
    toolbars: Object.freeze(state.toolbars.filter(toolbar => toolbar.id !== id)),
  }));
  return true;
}

/** Replace the tool list of one custom toolbar; order is preserved. */
export function setCustomToolbarTools(id: string, toolIds: readonly string[]): CustomToolbarUpdateResult {
  const existing = state.toolbars.find(toolbar => toolbar.id === id);
  if (!existing) return { ok: false, error: 'not_found' };
  const checkedTools = normalizedTools(toolIds);
  if (!checkedTools.ok) return checkedTools;
  const nextTools = checkedTools.tools;
  if (existing.tools.length === nextTools.length
    && existing.tools.every((tool, index) => tool === nextTools[index])) {
    return { ok: true };
  }
  publish(Object.freeze({
    hidden: state.hidden,
    toolbars: Object.freeze(state.toolbars.map(toolbar => toolbar.id === id
      ? Object.freeze({ id: toolbar.id, name: toolbar.name, tools: nextTools })
      : toolbar)),
  }));
  return { ok: true };
}

/** Remove one tool from a custom toolbar; a missing tool is a no-op. */
export function removeCustomToolbarTool(id: string, toolId: string): CustomToolbarUpdateResult {
  const existing = state.toolbars.find(toolbar => toolbar.id === id);
  if (!existing) return { ok: false, error: 'not_found' };
  if (!existing.tools.includes(toolId)) return { ok: true };
  return setCustomToolbarTools(id, existing.tools.filter(tool => tool !== toolId));
}

/** Whether the identified custom toolbar is currently shown. */
export function isCustomToolbarVisible(id: string): boolean {
  if (!state.toolbars.some(toolbar => toolbar.id === id)) return false;
  return !state.hidden.includes(id);
}

/** Show or hide one custom toolbar. Unknown ids and no-op writes do not notify. */
export function setCustomToolbarVisible(id: string, visible: boolean): void {
  if (!state.toolbars.some(toolbar => toolbar.id === id)) return;
  const hidden = new Set(state.hidden);
  if (visible) {
    if (!hidden.delete(id)) return;
  } else {
    if (hidden.has(id)) return;
    hidden.add(id);
  }
  const ordered = state.toolbars
    .filter(toolbar => hidden.has(toolbar.id))
    .map(toolbar => toolbar.id);
  publish(Object.freeze({
    toolbars: state.toolbars,
    hidden: Object.freeze(ordered),
  }));
}

/** Restore every custom toolbar to visible without deleting any of them. */
export function resetCustomToolbarVisibility(): void {
  if (state.hidden.length === 0) return;
  publish(Object.freeze({
    toolbars: state.toolbars,
    hidden: Object.freeze([]),
  }));
}

/** Remove every custom toolbar and its visibility state. */
export function resetCustomToolbars(): void {
  if (state.toolbars.length === 0 && state.hidden.length === 0) return;
  nextSeq = 1;
  publish(EMPTY_STATE);
}
