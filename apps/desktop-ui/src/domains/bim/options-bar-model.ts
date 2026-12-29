// The BIM options bar's pure model.
//
// The options bar is a conditional strip: it never invents an option. Its
// inputs are the host's real `cad_status.selection` rows and active tool:
//
//   * a selection names its context (`Modify | <real type/category>`) from the
//     `bim_category`, `bim_type` or `type` property row the host actually
//     projected (a known `type` key is localized through the existing Quick
//     Properties catalog; an unknown key is shown verbatim);
//   * an active tool (`cad_status.tool.key`) shows its real catalog label and a
//     real `CANCEL` action;
//   * neither => no title, no tool, no buttons (the component renders the empty
//     strip at its fixed height).
//
// The strip's only session choice is where it docks. `optionsBarContextMenu`
// builds the shared ContextMenu's one checkable row from the current placement;
// `optionsBarPinnedBottom` is the same fact the check mark reads, so the row's
// `aria-checked` state cannot drift from the painted position.
import { selectionCount } from '../../cad/selection-wire.ts';
import { quickPropertiesTypeLabelKey } from '../../properties/quick-properties-custom.ts';
import { toolLabelKey } from '../../commands/commands.ts';
import type { ContextMenuModel } from '../../commands/context-menu.ts';
import type { OptionsBarSpec } from '../ui/slots.ts';

/** Where the options bar is docked for this session. */
export type OptionsBarPlacement = 'belowRibbon' | 'bottom';

/** The one ContextMenu row id / catalog key for the dock toggle. */
export const OPTIONS_BAR_PIN_MENU_ID = 'bim.optionsbar.pin-bottom';
export const OPTIONS_BAR_PIN_KEY = 'bim.optionsbar.pin_bottom';

/** The BIM profile's options-bar contribution. */
export const BIM_OPTIONS_BAR: OptionsBarSpec = Object.freeze({
  id: 'bim.optionsbar',
  kind: 'bimContext',
  ariaLabelKey: 'bim.optionsbar.label',
});

/** The selection shape the title reads (`cad_status.selection`). */
export interface OptionsBarSelection {
  readonly count?: unknown;
  readonly empty?: unknown;
  readonly rows?: unknown;
}

/** The context title rendered as `Modify | <target>`. */
export interface OptionsBarTitle {
  readonly prefixKey: string;
  /** Catalog key of the target when it is a known machine key. */
  readonly labelKey: string | null;
  /** Host data shown verbatim when no catalog label exists. */
  readonly labelText: string | null;
}

/** The active tool's real catalog name key. */
export interface OptionsBarTool {
  readonly nameKey: string;
}

/** Everything the options bar paints for one status snapshot. */
export interface OptionsBarContent {
  readonly title: OptionsBarTitle | null;
  readonly tool: OptionsBarTool | null;
  /** Whether a selection exists (the Properties action has a subject). */
  readonly properties: boolean;
  /** Whether a tool is active (CANCEL can end it). */
  readonly cancel: boolean;
}

/** The live inputs the strip's content depends on. */
export interface OptionsBarInput {
  readonly selection?: OptionsBarSelection | null;
  readonly tool?: unknown;
}

function rowValue(rows: readonly unknown[], key: string): string | null {
  for (const entry of rows) {
    if (typeof entry !== 'object' || entry === null) continue;
    const row = entry as {
      readonly key?: unknown;
      readonly value?: unknown;
      readonly mixed?: unknown;
    };
    if (row.key !== key) continue;
    if (row.mixed === true) return null;
    if (typeof row.value !== 'string') return null;
    return row.value.trim() === '' ? null : row.value;
  }
  return null;
}

function textTitle(text: string): OptionsBarTitle {
  return { prefixKey: 'bim.optionsbar.modify', labelKey: null, labelText: text };
}

function keyTitle(labelKey: string): OptionsBarTitle {
  return { prefixKey: 'bim.optionsbar.modify', labelKey, labelText: null };
}

/**
 * The contextual title for the current selection, or `null` when nothing is
 * selected (the strip is then empty unless a tool is active).
 *
 * The source's own `bim_category` wins (Revit's `Modify | Wall`), then the
 * resolved `bim_type` name, then the raw entity `type` key. A known `type` key
 * reuses the existing Quick Properties catalog label; an unknown key is shown
 * verbatim instead of guessed into a BIM category. A multi-selection whose
 * rows are all mixed names the real state (`Multiple Selection`).
 */
export function optionsBarTitle(
  selection: OptionsBarSelection | null | undefined,
): OptionsBarTitle | null {
  if (!selection || typeof selection !== 'object') return null;
  if (selection.empty === true) return null;
  const count = selectionCount(selection);
  if (count <= 0) return null;
  const rows = Array.isArray(selection.rows) ? selection.rows : [];
  const category = rowValue(rows, 'bim_category');
  if (category !== null) return textTitle(category);
  const bimType = rowValue(rows, 'bim_type');
  if (bimType !== null) return textTitle(bimType);
  const typeKey = rowValue(rows, 'type');
  if (typeKey !== null) {
    const labelKey = quickPropertiesTypeLabelKey(typeKey);
    return labelKey === null ? textTitle(typeKey) : keyTitle(labelKey);
  }
  if (count > 1) return keyTitle('bim.optionsbar.multiple');
  return { prefixKey: 'bim.optionsbar.modify', labelKey: null, labelText: null };
}

/** The active tool's real catalog name key, or `null` when none is active. */
export function optionsBarTool(tool: unknown): OptionsBarTool | null {
  if (typeof tool !== 'object' || tool === null) return null;
  const key = (tool as { readonly key?: unknown }).key;
  if (typeof key !== 'string' || key.trim() === '') return null;
  const nameKey = toolLabelKey(key);
  return nameKey === null ? null : { nameKey };
}

/** Project the live host facts into the strip's content. */
export function optionsBarContent(input: OptionsBarInput): OptionsBarContent {
  const title = optionsBarTitle(input.selection);
  const tool = optionsBarTool(input.tool);
  return {
    title,
    tool,
    properties: title !== null,
    cancel: tool !== null,
  };
}

/** Whether the checkable row is currently checked (the bar is docked at the bottom). */
export function optionsBarPinnedBottom(placement: OptionsBarPlacement): boolean {
  return placement === 'bottom';
}

/** The placement the dock toggle moves to. */
export function nextOptionsBarPlacement(placement: OptionsBarPlacement): OptionsBarPlacement {
  return optionsBarPinnedBottom(placement) ? 'belowRibbon' : 'bottom';
}

/**
 * The shared ContextMenu model for a right-click on the strip.
 *
 * One checkable row in one section: the same row set/checked pair is what the
 * overlay renders as `role="menuitemcheckbox"` with `aria-checked`, and the
 * same `OPTIONS_BAR_PIN_MENU_ID` the component dispatches on.
 */
export function optionsBarContextMenu(placement: OptionsBarPlacement): ContextMenuModel {
  return {
    sections: [{
      id: 'bim.optionsbar.menu',
      items: [{
        id: OPTIONS_BAR_PIN_MENU_ID,
        key: OPTIONS_BAR_PIN_KEY,
        command: null,
        enabled: true,
        checked: optionsBarPinnedBottom(placement),
      }],
    }],
  };
}
