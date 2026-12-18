// Multiline Style dialog layout model (pure data, no React/DOM).
//
// The reference dialog is a style manager, a Create New form and a New/Modify
// form with Description, Caps, Fill, Display joints and Elements groups. The
// host session store only keeps `name` + `spacing` per style (at most 16,
// session-only), so the manager list/current/Set Current/New/Modify actions are
// real while Description, Caps, Fill, Display joints, the Elements table and
// Rename/Delete/Load/Save are disabled `pending` placeholders. The single real
// `spacing` field is mapped into the Elements group with an explicit note.
import type { CadMultilineStyleStatus } from './cad-status.ts';

export interface MultilineStyleAction {
  readonly id: 'setCurrent' | 'new' | 'modify' | 'rename' | 'delete' | 'load' | 'save';
  readonly labelKey: string;
  readonly icon?: 'check' | 'plus' | 'pencil' | 'trash' | 'open' | 'save';
  readonly enabled: boolean;
  readonly pendingKey?: string;
}

/** Manager right-column actions in official order. */
export const MULTILINE_STYLE_MANAGER_ACTIONS: readonly MultilineStyleAction[] = Object.freeze([
  Object.freeze({ id: 'setCurrent', labelKey: 'ml_style.set_current', icon: 'check', enabled: true }),
  Object.freeze({ id: 'new', labelKey: 'ml_style.new', icon: 'plus', enabled: true }),
  Object.freeze({ id: 'modify', labelKey: 'ml_style.modify', icon: 'pencil', enabled: true }),
  Object.freeze({
    id: 'rename',
    labelKey: 'ml_style.rename',
    enabled: false,
    pendingKey: 'ml_style.pending.rename',
  }),
  Object.freeze({
    id: 'delete',
    labelKey: 'ml_style.delete',
    enabled: false,
    pendingKey: 'ml_style.pending.delete',
  }),
  Object.freeze({
    id: 'load',
    labelKey: 'ml_style.load',
    icon: 'open',
    enabled: false,
    pendingKey: 'ml_style.pending.load_save',
  }),
  Object.freeze({
    id: 'save',
    labelKey: 'ml_style.save',
    icon: 'save',
    enabled: false,
    pendingKey: 'ml_style.pending.load_save',
  }),
]);

export interface MultilineStyleButtonSpec {
  readonly id: string;
  readonly labelKey: string;
  readonly enabled: boolean;
  readonly pendingKey?: string;
}

/** Manager footer in official order (`OK`, `Cancel`, `Help`). */
export const MULTILINE_STYLE_MANAGER_FOOTER: readonly MultilineStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'ok', labelKey: 'ml_style.ok', enabled: true }),
  Object.freeze({ id: 'cancel', labelKey: 'ml_style.cancel', enabled: true }),
  Object.freeze({
    id: 'help',
    labelKey: 'ml_style.help',
    enabled: false,
    pendingKey: 'ml_style.help_pending',
  }),
]);

/** Create New footer in official order (`Continue`, `Cancel`, `Help`). */
export const MULTILINE_STYLE_CREATE_BUTTONS: readonly MultilineStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'continue', labelKey: 'ml_style.continue', enabled: true }),
  Object.freeze({ id: 'cancel', labelKey: 'ml_style.cancel', enabled: true }),
  Object.freeze({
    id: 'help',
    labelKey: 'ml_style.help',
    enabled: false,
    pendingKey: 'ml_style.help_pending',
  }),
]);

/** Modify footer in official order (`OK`, `Cancel`, `Help`). */
export const MULTILINE_STYLE_MODIFY_BUTTONS: readonly MultilineStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'ok', labelKey: 'ml_style.ok', enabled: true }),
  Object.freeze({ id: 'cancel', labelKey: 'ml_style.cancel', enabled: true }),
  Object.freeze({
    id: 'help',
    labelKey: 'ml_style.help',
    enabled: false,
    pendingKey: 'ml_style.help_pending',
  }),
]);

/** Caps: `Start` / `End` columns over Line, Outer arc and Inner arcs rows plus Angle values. */
export const MULTILINE_STYLE_CAPS_COLUMNS = Object.freeze([
  Object.freeze({ id: 'start', labelKey: 'ml_style.caps.start' }),
  Object.freeze({ id: 'end', labelKey: 'ml_style.caps.end' }),
]);

export const MULTILINE_STYLE_CAPS_ROWS = Object.freeze([
  Object.freeze({ id: 'line', labelKey: 'ml_style.caps.line' }),
  Object.freeze({ id: 'outerArc', labelKey: 'ml_style.caps.outer_arc' }),
  Object.freeze({ id: 'innerArcs', labelKey: 'ml_style.caps.inner_arcs' }),
]);

export const MULTILINE_STYLE_CAPS_ANGLE = Object.freeze({
  labelKey: 'ml_style.caps.angle',
  startReference: '90.00',
  endReference: '90.00',
  pendingKey: 'ml_style.pending.caps',
});

/** Fill group: Fill color reference (pending). */
export const MULTILINE_STYLE_FILL = Object.freeze({
  titleKey: 'ml_style.fill',
  colorLabelKey: 'ml_style.fill_color',
  referenceKey: 'ml_style.ref.none',
  pendingKey: 'ml_style.pending.fill',
});

/** Standalone Display joints checkbox (pending). */
export const MULTILINE_STYLE_DISPLAY_JOINTS = Object.freeze({
  labelKey: 'ml_style.display_joints',
  pendingKey: 'ml_style.pending.fill',
});

/** Elements table: Offset / Color / Linetype columns. */
export const MULTILINE_STYLE_ELEMENT_COLUMNS = Object.freeze([
  Object.freeze({ id: 'offset', labelKey: 'ml_style.element_offset' }),
  Object.freeze({ id: 'color', labelKey: 'ml_style.element_color' }),
  Object.freeze({ id: 'linetype', labelKey: 'ml_style.element_linetype' }),
]);

export interface MultilineElementReferenceRow {
  readonly id: string;
  readonly offset: string;
  readonly colorKey: string;
  readonly linetypeKey: string;
}

/** Disabled reference rows for the unmodelled Elements table. */
export const MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS: readonly MultilineElementReferenceRow[] = Object.freeze([
  Object.freeze({
    id: 'upper',
    offset: '0.5',
    colorKey: 'ml_style.ref.bylayer',
    linetypeKey: 'ml_style.ref.bylayer_title',
  }),
  Object.freeze({
    id: 'lower',
    offset: '-0.5',
    colorKey: 'ml_style.ref.bylayer',
    linetypeKey: 'ml_style.ref.bylayer_title',
  }),
]);

/** Elements `Add` / `Delete` buttons (pending). */
export const MULTILINE_STYLE_ELEMENT_BUTTONS: readonly MultilineStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'add', labelKey: 'ml_style.add', enabled: false, pendingKey: 'ml_style.pending.elements' }),
  Object.freeze({
    id: 'deleteRow',
    labelKey: 'ml_style.delete_row',
    enabled: false,
    pendingKey: 'ml_style.pending.elements',
  }),
]);

export interface MultilineStyleElementField {
  readonly id: string;
  readonly kind: 'real' | 'pending';
  readonly control: 'input' | 'select' | 'button';
  readonly labelKey: string;
  readonly pendingKey?: string;
  readonly noteKey?: string;
  readonly referenceKey?: string;
  readonly referenceValue?: string;
}

/** Below the Elements table: the real Spacing field plus pending Offset/Color/Linetype. */
export const MULTILINE_STYLE_ELEMENT_FIELDS: readonly MultilineStyleElementField[] = Object.freeze([
  Object.freeze({
    id: 'spacing',
    kind: 'real',
    control: 'input',
    labelKey: 'ml_style.spacing',
    noteKey: 'ml_style.note.spacing_map',
  }),
  Object.freeze({
    id: 'offset',
    kind: 'pending',
    control: 'input',
    labelKey: 'ml_style.offset',
    pendingKey: 'ml_style.pending.elements',
    referenceValue: '0.500',
  }),
  Object.freeze({
    id: 'color',
    kind: 'pending',
    control: 'select',
    labelKey: 'ml_style.color',
    pendingKey: 'ml_style.pending.elements',
    referenceKey: 'ml_style.ref.bylayer_title',
  }),
  Object.freeze({
    id: 'linetype',
    kind: 'pending',
    control: 'button',
    labelKey: 'ml_style.linetype',
    pendingKey: 'ml_style.pending.elements',
    referenceKey: 'ml_style.ref.bylayer_title',
  }),
]);

/** Ordered Modify-form sections (official: Description, Caps, Fill, Display joints, Elements). */
export const MULTILINE_STYLE_MODIFY_SECTIONS = Object.freeze([
  'description',
  'caps',
  'fill',
  'displayJoints',
  'elements',
] as const);

/** Selected style row by name, or `null`. */
export function multilineStyleBySelected(
  rows: readonly CadMultilineStyleStatus[],
  name: string | null,
): CadMultilineStyleStatus | null {
  return name === null ? null : rows.find(row => row.name === name) ?? null;
}
