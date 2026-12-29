// Block-attribute GUI model (pure data, no React/DOM).
//
// The Block Attribute Manager, the Block Attribute Settings shell and the
// Enhanced Attribute Editor all read the same additive status block
// (`cad_status.blockAttributes`, see `crates/cad-ui-core`), so the projections
// live here once:
//
//   * the manager's block dropdown and its `Tag`/`Prompt`/`Default`/`Modes`
//     rows are the real definitions the host reports;
//   * the editor's `Tag`/`Prompt`/`Value` rows are the selected `INSERT`'s
//     stored values, with the prompt/definition flags resolved by the host;
//   * the typed writes this build really has are assembled here —
//     `ATTSYNC <block>`, `BATTORDER <block> <tag>,<tag>,...` (the manager's
//     Move Up/Move Down), `BATTMAN EDIT ...` / `BATTMAN REMOVE ...` (the
//     manager's Edit.../Remove), `BATTMAN APPLY <block>` (the manager's
//     Apply), `BATTMAN SETTINGS APPLY ON|OFF` (the session switch) and
//     `EATTEDIT <block> <TAG>=<value>` — with
//     quoting the host's own tokenizer accepts and an explicit refusal when a
//     name/value cannot be represented at all (a `"` would be stripped by the
//     tokenizer).
//
// Nothing here invents a row, a flag or a text option: everything the host does
// not model stays a disabled placeholder in the components.
import { blockAttributesOf } from './cad-status.ts';
import type {
  CadAttributeAlignH,
  CadAttributeAlignV,
  CadBlockAttributeBlockStatus,
  CadBlockAttributeDefinitionStatus,
  CadBlockAttributeFlags,
  CadBlockAttributes,
  CadInsertAttributeValueStatus,
  CadSelectedInsertAttributesStatus,
  CadStatus,
} from './cad-status.ts';
import { BATTMAN_COMMAND, BLOCK_ATTRIBUTE_MODE_LETTERS, BLOCK_ATTRIBUTE_REFUSAL, EATTEDIT_COMMAND, attributeOrderCommand, attributeOrderMoveCommand, attributeSyncCommand, blockAttributeBlock, blockAttributeBlockLabel, blockAttributeBlockOptions, blockAttributeDefinitions, blockAttributeModel, blockAttributeModes, duplicateAttributeTags, enhancedAttributeDraftFor, enhancedAttributeEditCommand, enhancedAttributeValueForCommand, enhancedAttributeValueForInput, enhancedToken, isBattmanDialogCommand, isEnhancedAttributeEditorDialogCommand, orderTagList, parseDraftNumber, quoteToken } from "./battman-command.ts";
import type { AttributeCommandPlan, BlockAttributeBlockOption, BlockAttributeModel, BlockAttributeMoveDirection, BlockAttributeOrderRow, EnhancedAttributeDraft } from "./battman-command.ts";
import { ATTRIBUTE_ALIGN_H_OPTIONS, ATTRIBUTE_ALIGN_V_OPTIONS, ATTRIBUTE_PROPERTY_FIELDS, ATTRIBUTE_TEXT_OPTION_FIELDS, BLOCK_ATTRIBUTE_EDIT_MODES, ENHANCED_ATTRIBUTE_EDITOR_TABS, attributeValueEditable, battmanApplyCommand, battmanApplySettingsCommand, battmanEditCommand, battmanRemoveCommand, blockAttributeApplyExistingSetting, blockAttributeEditDraftFor, blockAttributeSelectedBlockId, editFlags, editToken, enhancedAttributeEditableRows, enhancedAttributeRowCommand, enhancedAttributeRows } from "./enhanced-row.ts";
import type { BlockAttributeEditDraft, BlockAttributeEditModeField, BlockAttributeSettingsField, EnhancedAttributeEditorTab, EnhancedAttributeEditorTabId, EnhancedAttributeRow, PendingAttributeField } from "./enhanced-row.ts";

/**
 * The Settings dialog's "Display in list" rows in the reference order.
 *
 * The checked state is the reference default only — this build models no
 * per-column display state, so every control is rendered disabled with the
 * pending note instead of pretending to filter the manager's table.
 */
export const BLOCK_ATTRIBUTE_SETTINGS_FIELDS: readonly BlockAttributeSettingsField[] =
  Object.freeze([
    { id: 'tag', labelKey: 'block_attribute.field.tag', checked: true, locked: true },
    { id: 'prompt', labelKey: 'block_attribute.field.prompt', checked: true, locked: false },
    { id: 'default', labelKey: 'block_attribute.field.default', checked: true, locked: false },
    { id: 'modes', labelKey: 'block_attribute.field.modes', checked: true, locked: false },
    { id: 'annotative', labelKey: 'block_attribute.field.annotative', checked: true, locked: false },
    { id: 'style', labelKey: 'block_attribute.field.style', checked: false, locked: false },
    { id: 'justification', labelKey: 'block_attribute.field.justification', checked: false, locked: false },
    { id: 'height', labelKey: 'block_attribute.field.height', checked: false, locked: false },
    { id: 'rotation', labelKey: 'block_attribute.field.rotation', checked: false, locked: false },
    { id: 'widthFactor', labelKey: 'block_attribute.field.width_factor', checked: false, locked: false },
    { id: 'obliqueAngle', labelKey: 'block_attribute.field.oblique_angle', checked: false, locked: false },
    { id: 'boundaryWidth', labelKey: 'block_attribute.field.boundary_width', checked: false, locked: false },
    { id: 'layer', labelKey: 'block_attribute.field.layer', checked: false, locked: false },
    { id: 'linetype', labelKey: 'block_attribute.field.linetype', checked: false, locked: false },
    { id: 'color', labelKey: 'block_attribute.field.color', checked: false, locked: false },
    { id: 'lineweight', labelKey: 'block_attribute.field.lineweight', checked: false, locked: false },
    { id: 'plotStyle', labelKey: 'block_attribute.field.plot_style', checked: false, locked: false },
  ]);

/** The manager table columns, in the reference order. */
export interface AttributeManagerColumn {
  readonly id: 'tag' | 'prompt' | 'default' | 'modes';
  readonly labelKey: string;
}

export const BLOCK_ATTRIBUTE_MANAGER_COLUMNS: readonly AttributeManagerColumn[] = Object.freeze([
  { id: 'tag', labelKey: 'block_attribute.manager.column.tag' },
  { id: 'prompt', labelKey: 'block_attribute.manager.column.prompt' },
  { id: 'default', labelKey: 'block_attribute.manager.column.default' },
  { id: 'modes', labelKey: 'block_attribute.manager.column.modes' },
]);
export { BATTMAN_COMMAND, BLOCK_ATTRIBUTE_MODE_LETTERS, BLOCK_ATTRIBUTE_REFUSAL, EATTEDIT_COMMAND, attributeOrderCommand, attributeOrderMoveCommand, attributeSyncCommand, blockAttributeBlock, blockAttributeBlockLabel, blockAttributeBlockOptions, blockAttributeDefinitions, blockAttributeModel, blockAttributeModes, duplicateAttributeTags, enhancedAttributeDraftFor, enhancedAttributeEditCommand, enhancedAttributeValueForCommand, enhancedAttributeValueForInput, isBattmanDialogCommand, isEnhancedAttributeEditorDialogCommand } from "./battman-command.ts";
export type { AttributeCommandPlan, BlockAttributeBlockOption, BlockAttributeModel, BlockAttributeMoveDirection, BlockAttributeOrderRow, EnhancedAttributeDraft } from "./battman-command.ts";
export { ATTRIBUTE_ALIGN_H_OPTIONS, ATTRIBUTE_ALIGN_V_OPTIONS, ATTRIBUTE_PROPERTY_FIELDS, ATTRIBUTE_TEXT_OPTION_FIELDS, BLOCK_ATTRIBUTE_EDIT_MODES, ENHANCED_ATTRIBUTE_EDITOR_TABS, attributeValueEditable, battmanApplyCommand, battmanApplySettingsCommand, battmanEditCommand, battmanRemoveCommand, blockAttributeApplyExistingSetting, blockAttributeEditDraftFor, blockAttributeSelectedBlockId, enhancedAttributeEditableRows, enhancedAttributeRowCommand, enhancedAttributeRows } from "./enhanced-row.ts";
export type { BlockAttributeEditDraft, BlockAttributeEditModeField, BlockAttributeSettingsField, EnhancedAttributeEditorTab, EnhancedAttributeEditorTabId, EnhancedAttributeRow, PendingAttributeField } from "./enhanced-row.ts";
