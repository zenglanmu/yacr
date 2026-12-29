// Block-attribute GUI contract: the bare selectors, the additive
// `cad_status.blockAttributes` projection, the pure manager/editor models, the
// two real typed writes (`ATTSYNC`, `EATTEDIT`), the chrome-surface wiring and
// the bilingual catalog.
//
// The Rust lane is the authority for every write and refusal; this suite pins
// the frontend surface and the exact command strings it sends.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { blockAttributesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  isBattmanArgument,
  isAttributeOrderArgument,
  isAttributeSyncArgument,
  isEnhancedAttributeEditArgument,
} from '../src/commands/argument-attribute-grammar.ts';
import {
  ATTRIBUTE_ALIGN_H_OPTIONS,
  ATTRIBUTE_ALIGN_V_OPTIONS,
  BLOCK_ATTRIBUTE_REFUSAL,
  BLOCK_ATTRIBUTE_MANAGER_COLUMNS,
  BLOCK_ATTRIBUTE_SETTINGS_FIELDS,
  ENHANCED_ATTRIBUTE_EDITOR_TABS,
  attributeOrderCommand,
  attributeOrderMoveCommand,
  attributeSyncCommand,
  attributeValueEditable,
  battmanApplyCommand,
  battmanApplySettingsCommand,
  blockAttributeBlockLabel,
  blockAttributeBlockOptions,
  blockAttributeApplyExistingSetting,
  blockAttributeModes,
  blockAttributeModel,
  blockAttributeSelectedBlockId,
  duplicateAttributeTags,
  enhancedAttributeDraftFor,
  enhancedAttributeEditCommand,
  enhancedAttributeRowCommand,
  enhancedAttributeRows,
  isBattmanDialogCommand,
  isEnhancedAttributeEditorDialogCommand,
} from '../src/cad/block-attribute-dialog.ts';
import type { CadBlockAttributeFlags, CadBlockAttributes } from '../src/cad/cad-status.ts';
import {
  chromeSurfaceSnapshot,
  closeBlockAttributeManager,
  closeEnhancedAttributeEditor,
  openBlockAttributeManager,
  openEnhancedAttributeEditor,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { NO_FLAGS, PRODUCT, REPORT, baseStatus, definition, en, zh } from "./bare-battman.ts";

test('BATTORDER Move Up/Down sends the complete reordered definition list', () => {
  const rows = [
    { tag: 'A', flags: { constant: false } },
    { tag: 'B', flags: { constant: false } },
    { tag: 'C', flags: { constant: false } },
  ];
  assert.deepEqual(attributeOrderMoveCommand('door', rows, 1, 'up'), {
    kind: 'command',
    command: 'BATTORDER door B,A,C',
  });
  assert.deepEqual(attributeOrderMoveCommand('door', rows, 1, 'down'), {
    kind: 'command',
    command: 'BATTORDER door A,C,B',
  });
  assert.deepEqual(attributeOrderMoveCommand('My Block', rows, 0, 'down'), {
    kind: 'command',
    command: 'BATTORDER "My Block" B,A,C',
  });
  // A tag with whitespace keeps the whole comma list one quoted token.
  assert.deepEqual(
    attributeOrderMoveCommand('door', [{ tag: 'A B', flags: { constant: false } }, { tag: 'C', flags: { constant: false } }], 1, 'up'),
    { kind: 'command', command: 'BATTORDER door "C,A B"' },
  );
  assert.deepEqual(attributeOrderCommand('door', ['B', 'A']), {
    kind: 'command',
    command: 'BATTORDER door B,A',
  });
  // Constant rows are fixed: selecting one, or the neighbour that would shift
  // it, is refused by name instead of sending an order the host refuses.
  const withConstant = [
    { tag: 'A', flags: { constant: false } },
    { tag: 'K', flags: { constant: true } },
    { tag: 'B', flags: { constant: false } },
  ];
  assert.deepEqual(attributeOrderMoveCommand('door', withConstant, 1, 'up'), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantAttribute,
  });
  assert.deepEqual(attributeOrderMoveCommand('door', withConstant, 0, 'down'), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantAttribute,
  });
  // Boundary and unselected moves are refused, never sent as a no-op line.
  assert.deepEqual(attributeOrderMoveCommand('door', rows, 0, 'up'), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noMove,
  });
  assert.deepEqual(attributeOrderMoveCommand('door', rows, 2, 'down'), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noMove,
  });
  assert.deepEqual(attributeOrderMoveCommand('door', rows, null, 'up'), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noSelection,
  });
  assert.deepEqual(attributeOrderMoveCommand('', rows, 0, 'down'), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName,
  });
  // A comma or double quote in a tag cannot survive the BATTORDER grammar.
  for (const tag of ['A,B', 'A"B', 'A\nB']) {
    assert.deepEqual(
      attributeOrderMoveCommand('door', [{ tag, flags: { constant: false } }, { tag: 'C', flags: { constant: false } }], 0, 'down'),
      { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable },
      tag,
    );
  }
  // Every generated line passes the frontend grammar mirror and admission.
  for (const command of ['BATTORDER door B,A,C', 'BATTORDER "My Block" B,A,C', 'BATTORDER door "C,A B"']) {
    assert.equal(
      isAttributeOrderArgument(command.slice('BATTORDER '.length)),
      true,
      command,
    );
    assert.equal(admitCommandText(command, { status: baseStatus }).kind, 'admitted', command);
  }
});

test('the settings shell keeps display rows pending and wires the real Apply switch', async () => {
  const ids = BLOCK_ATTRIBUTE_SETTINGS_FIELDS.map(field => field.id);
  assert.deepEqual(ids, [
    'tag', 'prompt', 'default', 'modes', 'annotative', 'style', 'justification', 'height',
    'rotation', 'widthFactor', 'obliqueAngle', 'boundaryWidth', 'layer', 'linetype', 'color',
    'lineweight', 'plotStyle',
  ]);
  assert.equal(BLOCK_ATTRIBUTE_SETTINGS_FIELDS[0].locked, true, 'Tag is always shown');
  const settings = await readModule('components/BlockAttributeSettingsDialog.tsx');
  // The per-column display fields stay disabled placeholders.
  assert.ok(settings.includes('<fieldset className="block-attribute-settings__group" disabled>'));
  assert.ok(settings.includes('data-pending="true"'));
  // Apply changes to existing references is a real typed session write.
  assert.ok(settings.includes('battmanApplySettingsCommand(next)'));
  assert.ok(settings.includes('blockAttributeApplyExistingSetting(model)'));
  assert.ok(settings.includes('await shell.submitCommand(command)'));
  assert.ok(settings.includes('data-testid="block-attribute-settings-apply-existing"'));
  assert.ok(settings.includes('block_attribute.settings.apply_existing_session_note'));
  assert.equal(/[\u3400-\u9fff]/.test(settings), false, 'no hardcoded CJK');
});

test('BATTMAN APPLY and the session Apply switch are exactly the host grammar', () => {
  assert.deepEqual(battmanApplyCommand('door'), {
    kind: 'command', command: 'BATTMAN APPLY door',
  });
  assert.deepEqual(battmanApplyCommand('My Block'), {
    kind: 'command', command: 'BATTMAN APPLY "My Block"',
  });
  assert.deepEqual(battmanApplyCommand(null), {
    kind: 'refused', reasonKey: 'block_attribute.refusal.no_block_name',
  });
  assert.deepEqual(battmanApplyCommand('a"b'), {
    kind: 'refused', reasonKey: 'block_attribute.refusal.unrepresentable',
  });
  assert.equal(battmanApplySettingsCommand(true), 'BATTMAN SETTINGS APPLY ON');
  assert.equal(battmanApplySettingsCommand(false), 'BATTMAN SETTINGS APPLY OFF');
  for (const text of ['APPLY door', 'APPLY "My Block"', 'SETTINGS APPLY ON', 'settings apply off']) {
    assert.equal(isBattmanArgument(text), true, text);
    assert.equal(admitCommandText(`BATTMAN ${text}`, { status: baseStatus }).kind, 'admitted', text);
  }
  for (const text of [
    'APPLY', 'APPLY door EXTRA', 'APPLY ""',
    'SETTINGS', 'SETTINGS APPLY', 'SETTINGS APPLY MAYBE', 'SETTINGS NOPE ON',
  ]) {
    assert.equal(isBattmanArgument(text), false, text);
    assert.equal(admitCommandText(`BATTMAN ${text}`, { status: baseStatus }).kind, 'unsupported', text);
  }
});

test('the dialogs mount through the shared chrome surfaces and the one funnel', async () => {
  resetChromeSurfaces();
  openBlockAttributeManager();
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, true);
  openEnhancedAttributeEditor();
  assert.equal(chromeSurfaceSnapshot().enhancedAttributeEditor, true);
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, false, 'one chrome float at a time');
  closeEnhancedAttributeEditor();
  assert.equal(chromeSurfaceSnapshot().enhancedAttributeEditor, false, 'a close is idempotent');
  closeBlockAttributeManager();
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, false);
  resetChromeSurfaces();

  const manager = await readModule('components/BlockAttributeManagerDialog.tsx');
  assert.ok(manager.includes('createPortal('));
  assert.ok(manager.includes('blockAttributeBlockOptions(model)'));
  assert.ok(manager.includes('await shell.submitCommand(syncPlan.command)'));
  assert.ok(manager.includes('attributeOrderMoveCommand(active.name, definitions, effectiveIndex, direction)'));
  assert.ok(manager.includes('onClick={() => { void move(moveUpPlan); }}'));
  assert.ok(manager.includes('onClick={() => { void move(moveDownPlan); }}'));
  assert.ok(manager.includes('data-selected='));
  assert.ok(manager.includes('block_attribute.manager.row_select_hint'));
  // Edit.../Remove now submit the typed BATTMAN EDIT/REMOVE writes; Select
  // block and Apply read real state and Help stays a disabled placeholder.
  assert.ok(manager.includes("{t('block_attribute.manager.edit')}"));
  assert.ok(manager.includes("{t('block_attribute.manager.remove')}"));
  assert.ok(manager.includes('battmanApplyCommand(active.name)'));
  assert.ok(manager.includes('blockAttributeSelectedBlockId(model)'));
  assert.ok(manager.includes('blockAttributeApplyExistingSetting(model)'));
  assert.ok(manager.includes('onClick={() => { void apply(); }}'));
  assert.ok(manager.includes('onClick={selectBlock}'));
  assert.ok(manager.includes('<BlockAttributeSettingsDialog'));
  assert.ok(manager.includes("import './block-attribute-dialogs.css'"));
  assert.equal(/[\u3400-\u9fff]/.test(manager), false, 'no hardcoded CJK');

  const editor = await readModule('components/EnhancedAttributeEditorDialog.tsx');
  assert.ok(editor.includes('createPortal('));
  assert.ok(editor.includes('enhancedAttributeRows(model)'));
  assert.ok(editor.includes('enhancedAttributeRowCommand('));
  assert.ok(editor.includes('enhancedAttributeDraftFor('));
  assert.ok(editor.includes('await shell.submitCommand(plan.command)'));
  assert.ok(editor.includes('id="enhanced-attribute-editor-backwards"'));
  assert.ok(editor.includes('id="enhanced-attribute-editor-upside-down"'));
  assert.equal(editor.includes('pending.text_options'), false, 'no pending Text Options sentence remains');
  assert.ok(editor.includes('ATTRIBUTE_PROPERTY_FIELDS'));
  for (const id of ['enhanced-attribute-editor-height', 'enhanced-attribute-editor-style',
    'enhanced-attribute-editor-align-h', 'enhanced-attribute-editor-align-v',
    'enhanced-attribute-editor-layer', 'enhanced-attribute-editor-color',
    'enhanced-attribute-editor-linetype', 'enhanced-attribute-editor-lineweight']) {
    assert.ok(editor.includes(`id="${id}"`), `missing ${id}`);
  }
  assert.equal(/[\u3400-\u9fff]/.test(editor), false, 'no hardcoded CJK');

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly blockAttributeManager: boolean'));
  assert.ok(surfaces.includes('readonly enhancedAttributeEditor: boolean'));
  assert.ok(surfaces.includes('export function openBlockAttributeManager()'));
  assert.ok(surfaces.includes('export function closeEnhancedAttributeEditor()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('<BlockAttributeManagerDialog onClose={closeBlockAttributeManager} />'));
  assert.ok(chrome.includes('<EnhancedAttributeEditorDialog onClose={closeEnhancedAttributeEditor} />'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openBlockAttributeManager,'));
  assert.ok(app.includes('openEnhancedAttributeEditor,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'blockAttributeManager': openBlockAttributeManager(); break;"));
  assert.ok(selectors.includes("case 'enhancedAttributeEditor': openEnhancedAttributeEditor(); break;"));
});

test('every block-attribute key exists in both catalogs without the reference product name', () => {
  const keys = Object.keys(en).filter(key => key.startsWith('block_attribute.'));
  assert.ok(keys.length >= 60, `expected the block-attribute catalog rows, got ${keys.length}`);
  assert.deepEqual(
    keys.filter(key => !(key in zh)),
    [],
    'en/zh key sets stay identical',
  );
  for (const key of keys) {
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `product name in ${key}`);
    assert.equal(/[\u3400-\u9fff]/.test(en[key]), false, `CJK in the English row ${key}`);
  }
  assert.equal(en['block_attribute.manager.found_in_drawing'], 'Found in drawing: {count}');
  assert.equal(zh['block_attribute.manager.found_in_drawing'], '图形中找到：{count}');
  assert.equal(en['block_attribute.error.failed'].includes('{reason}'), true);
  assert.equal(zh['block_attribute.error.failed'].includes('{reason}'), true);
});
