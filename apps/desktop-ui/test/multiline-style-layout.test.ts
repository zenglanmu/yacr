// Multiline Style manager / Create New / Modify layout model + source contracts.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { multilineStyleNewNameErrorKey } from '../src/cad/multiline-style.ts';
import {
  MULTILINE_STYLE_CAPS_ANGLE,
  MULTILINE_STYLE_CAPS_COLUMNS,
  MULTILINE_STYLE_CAPS_ROWS,
  MULTILINE_STYLE_CREATE_BUTTONS,
  MULTILINE_STYLE_DISPLAY_JOINTS,
  MULTILINE_STYLE_ELEMENT_BUTTONS,
  MULTILINE_STYLE_ELEMENT_COLUMNS,
  MULTILINE_STYLE_ELEMENT_FIELDS,
  MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS,
  MULTILINE_STYLE_FILL,
  MULTILINE_STYLE_MANAGER_ACTIONS,
  MULTILINE_STYLE_MANAGER_FOOTER,
  MULTILINE_STYLE_MODIFY_BUTTONS,
  MULTILINE_STYLE_MODIFY_SECTIONS,
  multilineStyleBySelected,
} from '../src/cad/multiline-style-layout.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('Multiline Style manager actions follow the reference order with real vs pending split', () => {
  assert.deepEqual(
    MULTILINE_STYLE_MANAGER_ACTIONS.map(action => action.id),
    ['setCurrent', 'new', 'modify', 'rename', 'delete', 'load', 'save'],
  );
  assert.deepEqual(
    MULTILINE_STYLE_MANAGER_ACTIONS.map(action => action.enabled),
    [true, true, true, false, false, false, false],
  );
  assert.equal(MULTILINE_STYLE_MANAGER_ACTIONS.find(a => a.id === 'rename')?.pendingKey, 'ml_style.pending.rename');
  assert.equal(MULTILINE_STYLE_MANAGER_ACTIONS.find(a => a.id === 'delete')?.pendingKey, 'ml_style.pending.delete');
  assert.equal(MULTILINE_STYLE_MANAGER_ACTIONS.find(a => a.id === 'load')?.pendingKey, 'ml_style.pending.load_save');
  assert.equal(MULTILINE_STYLE_MANAGER_ACTIONS.find(a => a.id === 'save')?.pendingKey, 'ml_style.pending.load_save');
});

test('Multiline Style footers and Modify sections use the reference order', () => {
  assert.deepEqual(MULTILINE_STYLE_MANAGER_FOOTER.map(button => button.id), ['ok', 'cancel', 'help']);
  assert.deepEqual(MULTILINE_STYLE_CREATE_BUTTONS.map(button => button.id), ['continue', 'cancel', 'help']);
  assert.deepEqual(MULTILINE_STYLE_MODIFY_BUTTONS.map(button => button.id), ['ok', 'cancel', 'help']);
  for (const list of [MULTILINE_STYLE_MANAGER_FOOTER, MULTILINE_STYLE_CREATE_BUTTONS, MULTILINE_STYLE_MODIFY_BUTTONS]) {
    const help = list.find(button => button.id === 'help');
    assert.equal(help?.enabled, false);
    assert.equal(help?.pendingKey, 'ml_style.help_pending');
  }
  assert.deepEqual(
    MULTILINE_STYLE_MODIFY_SECTIONS,
    ['description', 'caps', 'fill', 'displayJoints', 'elements'],
  );
});

test('Caps, Fill, Display joints and the Elements table are pending reference controls', () => {
  assert.deepEqual(MULTILINE_STYLE_CAPS_COLUMNS.map(column => column.id), ['start', 'end']);
  assert.deepEqual(MULTILINE_STYLE_CAPS_ROWS.map(row => row.id), ['line', 'outerArc', 'innerArcs']);
  assert.equal(MULTILINE_STYLE_CAPS_ANGLE.startReference, '90.00');
  assert.equal(MULTILINE_STYLE_CAPS_ANGLE.endReference, '90.00');
  assert.equal(MULTILINE_STYLE_CAPS_ANGLE.pendingKey, 'ml_style.pending.caps');
  assert.equal(MULTILINE_STYLE_FILL.referenceKey, 'ml_style.ref.none');
  assert.equal(MULTILINE_STYLE_FILL.pendingKey, 'ml_style.pending.fill');
  assert.equal(MULTILINE_STYLE_DISPLAY_JOINTS.pendingKey, 'ml_style.pending.fill');
  assert.deepEqual(
    MULTILINE_STYLE_ELEMENT_COLUMNS.map(column => column.id),
    ['offset', 'color', 'linetype'],
  );
  assert.deepEqual(
    MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS.map(row => row.offset),
    ['0.5', '-0.5'],
  );
  assert.equal(MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS[0].colorKey, 'ml_style.ref.bylayer');
  assert.equal(MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS[0].linetypeKey, 'ml_style.ref.bylayer_title');
  assert.deepEqual(MULTILINE_STYLE_ELEMENT_BUTTONS.map(button => button.id), ['add', 'deleteRow']);
  assert.ok(MULTILINE_STYLE_ELEMENT_BUTTONS.every(button => button.enabled === false));
  assert.equal(MULTILINE_STYLE_ELEMENT_BUTTONS[0].pendingKey, 'ml_style.pending.elements');

  const real = MULTILINE_STYLE_ELEMENT_FIELDS.filter(field => field.kind === 'real');
  assert.deepEqual(real.map(field => field.id), ['spacing']);
  assert.equal(real[0].control, 'input');
  assert.equal(real[0].noteKey, 'ml_style.note.spacing_map');
  const pending = MULTILINE_STYLE_ELEMENT_FIELDS.filter(field => field.kind === 'pending');
  assert.deepEqual(pending.map(field => field.id), ['offset', 'color', 'linetype']);
  assert.ok(pending.every(field => field.pendingKey === 'ml_style.pending.elements'));
});

test('Create New refuses an existing name while Modify keeps update semantics', () => {
  assert.equal(multilineStyleNewNameErrorKey('', ['STANDARD']), 'ml_style.error.name_required');
  assert.equal(multilineStyleNewNameErrorKey('Two Words', ['STANDARD']), 'ml_style.error.name_whitespace');
  assert.equal(multilineStyleNewNameErrorKey('standard', ['STANDARD']), 'ml_style.error.name_exists');
  assert.equal(multilineStyleNewNameErrorKey('Wall', ['STANDARD']), null);
  const full = Array.from({ length: 16 }, (_, index) => `S${index}`);
  assert.equal(multilineStyleNewNameErrorKey('New', full), 'ml_style.error.capacity');
  assert.equal(multilineStyleNewNameErrorKey('s3', full), 'ml_style.error.name_exists');
  assert.equal(
    multilineStyleBySelected([{ name: 'STANDARD', spacing: 1, current: true }], 'STANDARD')?.spacing,
    1,
  );
  assert.equal(multilineStyleBySelected([{ name: 'STANDARD', spacing: 1, current: true }], 'Wall'), null);
  assert.equal(multilineStyleBySelected([], 'STANDARD'), null);
  assert.equal(multilineStyleBySelected([{ name: 'STANDARD', spacing: 1, current: true }], null), null);
});

test('the Multiline Style dialog source renders manager, New/Modify and pending placeholders', async () => {
  const dialog = await readModule('components/MultilineStyleDialog.tsx');
  const modify = await readModule('components/MultilineStyleModifyDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('multilineStyleRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('import \'./ml-style.css\''));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('data-testid="multiline-style"'));
  assert.ok(dialog.includes('data-mode={mode}'));
  assert.ok(dialog.includes('event.key !== \'Escape\''));
  assert.ok(dialog.includes('restoreFocusRef'));
  assert.ok(dialog.includes('MULTILINE_STYLE_MANAGER_ACTIONS.map'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes("t('ml_style.current_style')"));
  assert.ok(dialog.includes("t('ml_style.preview_of')"));
  assert.ok(dialog.includes("t('ml_style.description')"));
  assert.ok(dialog.includes("t('ml_style.new_style_name')"));
  assert.ok(dialog.includes("t('ml_style.start_with')"));
  assert.ok(dialog.includes('form="ml-style-create-form"'));
  assert.ok(dialog.includes('form="ml-style-modify-form"'));
  assert.ok(dialog.includes("t('ml_style.new_title'"));
  assert.ok(dialog.includes("mode === 'modify' || mode === 'new'"));
  assert.ok(dialog.includes('multilineStyleNewNameErrorKey(newName'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(modify), false, 'no hardcoded CJK');

  assert.ok(modify.includes('MULTILINE_STYLE_CAPS_ROWS.map'));
  assert.ok(modify.includes('MULTILINE_STYLE_CAPS_COLUMNS.map'));
  assert.ok(modify.includes('MULTILINE_STYLE_ELEMENT_COLUMNS.map'));
  assert.ok(modify.includes('MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS.map'));
  assert.ok(modify.includes('MULTILINE_STYLE_ELEMENT_FIELDS.map'));
  assert.ok(modify.includes('MULTILINE_STYLE_ELEMENT_BUTTONS.map'));
  assert.ok(modify.includes('data-pending="true"'));
  assert.ok(modify.includes('id="ml-style-spacing"'));
  assert.ok(modify.includes('aria-label={t(\'ml_style.caps\')}'));
});

test('all Multiline Style layout keys exist in both catalogs without a product name', () => {
  const keys = new Set([
    'ml_style.current_style',
    'ml_style.description',
    'ml_style.description_pending',
    'ml_style.preview_of',
    'ml_style.preview_summary',
    'ml_style.preview_note',
    'ml_style.new_style_name',
    'ml_style.start_with',
    'ml_style.create_title',
    'ml_style.create_note',
    'ml_style.modify_title',
    'ml_style.new_title',
    'ml_style.caps',
    'ml_style.caps.angle_start',
    'ml_style.caps.angle_end',
    'ml_style.fill_color',
    'ml_style.offset',
    'ml_style.color',
    'ml_style.linetype',
    'ml_style.linetype_button',
    'ml_style.elements',
    'ml_style.error.name_exists',
    'ml_style.note.spacing_map',
  ]);
  for (const action of MULTILINE_STYLE_MANAGER_ACTIONS) {
    keys.add(action.labelKey);
    if (action.pendingKey) keys.add(action.pendingKey);
  }
  for (const list of [MULTILINE_STYLE_MANAGER_FOOTER, MULTILINE_STYLE_CREATE_BUTTONS, MULTILINE_STYLE_MODIFY_BUTTONS]) {
    for (const button of list) {
      keys.add(button.labelKey);
      if (button.pendingKey) keys.add(button.pendingKey);
    }
  }
  for (const column of [...MULTILINE_STYLE_CAPS_COLUMNS, ...MULTILINE_STYLE_ELEMENT_COLUMNS]) keys.add(column.labelKey);
  for (const row of MULTILINE_STYLE_CAPS_ROWS) keys.add(row.labelKey);
  keys.add(MULTILINE_STYLE_CAPS_ANGLE.labelKey);
  keys.add(MULTILINE_STYLE_CAPS_ANGLE.pendingKey);
  keys.add(MULTILINE_STYLE_FILL.titleKey);
  keys.add(MULTILINE_STYLE_FILL.colorLabelKey);
  keys.add(MULTILINE_STYLE_FILL.referenceKey);
  keys.add(MULTILINE_STYLE_FILL.pendingKey);
  keys.add(MULTILINE_STYLE_DISPLAY_JOINTS.labelKey);
  keys.add(MULTILINE_STYLE_DISPLAY_JOINTS.pendingKey);
  for (const row of MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS) {
    keys.add(row.colorKey);
    keys.add(row.linetypeKey);
  }
  for (const field of MULTILINE_STYLE_ELEMENT_FIELDS) {
    keys.add(field.labelKey);
    if (field.pendingKey) keys.add(field.pendingKey);
    if (field.noteKey) keys.add(field.noteKey);
    if (field.referenceKey) keys.add(field.referenceKey);
  }
  for (const catalog of [zh, en]) {
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('ml_style.')) continue;
      assert.doesNotMatch(value, /AutoCAD|2024|官方/i, key);
    }
  }
});
