// Attribute Definition dialog contract (bare `ATTDEF`).
//
// The Rust lane is the authority for the write: `ATTDEF` needs a stored block
// name, a unique tag, a positive height and finite placement, and the command
// layer re-validates all of it. This suite pins the frontend surface instead:
// the bare-token routing (argument forms never intercepted), the real block
// choices, the typed line's exact spelling and quoting, the explicit refusals,
// the chrome-surface wiring and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { isAttributeDefinitionArgument } from '../src/commands/argument-attribute-grammar.ts';
import {
  ATTDEF_REFUSAL,
  ATTRIBUTE_DEFINITION_AXES,
  ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS,
  ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS,
  ATTRIBUTE_DEFINITION_MODES,
  ATTRIBUTE_DEFINITION_PENDING_FIELDS,
  ATTRIBUTE_DEFINITION_PENDING_MODES,
  ATTRIBUTE_DEFINITION_PENDING_TEXT_SETTINGS,
  attributeDefinitionBlockOptions,
  attributeDefinitionCommand,
  attributeDefinitionDraftFor,
  attributeDefinitionTextStyles,
  isAttributeDefinitionDialogCommand,
} from '../src/cad/attribute-definition.ts';
import type { AttributeDefinitionDraft } from '../src/cad/attribute-definition.ts';
import {
  chromeSurfaceSnapshot,
  closeAttributeDefinition,
  openAttributeDefinition,
  openBlockAttributeManager,
  openEnhancedAttributeEditor,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;
const CJK = /[\u3400-\u9fff]/;
const DOC = { documentLabel: 'plan.dwg', loading: false };

const BASE: AttributeDefinitionDraft = {
  block: 'door',
  tag: 'DOOR1',
  prompt: '',
  defaultValue: 'A-101',
  height: '2.5',
  rotation: '0',
  widthFactor: '1',
  oblique: '0',
  wrapWidth: '',
  textStyle: '',
  hAlign: 'left',
  vAlign: 'baseline',
  x: '1',
  y: '2',
  z: '0',
  invisible: false,
  constant: false,
  verify: false,
  preset: false,
  lockPosition: false,
  annotative: false,
  multipleLines: false,
};

function draft(overrides: Partial<AttributeDefinitionDraft>): AttributeDefinitionDraft {
  return { ...BASE, ...overrides };
}

function commandOf(overrides: Partial<AttributeDefinitionDraft>): string {
  const plan = attributeDefinitionCommand(draft(overrides));
  assert.equal(plan.kind, 'command', JSON.stringify(plan));
  return plan.kind === 'command' ? plan.command : '';
}

test('bare ATTDEF opens the dialog; every argument form stays a router line', () => {
  for (const text of ['ATTDEF', 'attdef', ' Attdef ', '  ATTDEF  ']) {
    assert.equal(isAttributeDefinitionDialogCommand(text), true, JSON.stringify(text));
    assert.deepEqual(localSelectorFor(text, 'desktop'), { kind: 'attributeDefinition' });
    assert.deepEqual(localSelectorFor(text, 'mobile'), { kind: 'attributeDefinition' });
  }
  // The typed write, its dashed spelling and the neighbouring words keep
  // reaching the host: a partial line is the host's refusal, never a dialog.
  for (const text of [
    'ATTDEF door TAG DEFAULT',
    '-ATTDEF door TAG DEFAULT',
    'ATTREDEF door TAG D CONSTANT',
    'ATTDEF TITLE',
    'ATTSYNC door',
    'ATTEDIT door TAG B',
  ]) {
    assert.equal(isAttributeDefinitionDialogCommand(text), false, text);
    assert.equal(localSelectorFor(text, 'desktop'), null, text);
  }
  // A malformed definition line is still the admission layer's refusal.
  assert.equal(admitCommandText('ATTDEF TITLE', { status: DOC }).kind, 'unsupported');
});

test('the block choices are the named definitions the host can resolve', () => {
  const options = attributeDefinitionBlockOptions({
    blocks: [
      { name: 'door', memberCount: 3, basePoint: null },
      { name: null, memberCount: 1, basePoint: null },
      { name: '   ', memberCount: 0, basePoint: null },
      { name: 'door', memberCount: 9, basePoint: null },
      { name: '  frame  ', memberCount: 2, basePoint: null },
    ],
  });
  assert.deepEqual(options, [
    { name: 'door', memberCount: 3 },
    { name: 'frame', memberCount: 2 },
  ]);
  // No drawing and no report are both honest empty answers, never a fake block.
  assert.deepEqual(attributeDefinitionBlockOptions(null), []);
  assert.deepEqual(attributeDefinitionBlockOptions({ blocks: [] }), []);
});

test('the draft is seeded from real host values only', () => {
  const status = {
    documentLabel: 'plan.dwg',
    blocks: [
      { name: 'door', memberCount: 1, basePoint: null },
      { name: 'window', memberCount: 2, basePoint: null },
    ],
    blockAttributes: {
      blocks: [],
      selectedInsert: { entityId: '40', block: 'window', blockId: '2', attributes: [] },
    },
    currentProperties: { textHeight: 2.5, textStyle: 'Standard' },
  };
  const seeded = attributeDefinitionDraftFor(status);
  assert.equal(seeded.block, 'window', 'the selected INSERT block wins when it is a real choice');
  assert.equal(seeded.height, '2.5', 'the height is the host TEXTSIZE, not an invented default');
  assert.equal(seeded.rotation, '0');
  assert.equal(seeded.widthFactor, '1');
  assert.equal(seeded.oblique, '0');
  assert.equal(seeded.wrapWidth, '');
  assert.equal(seeded.textStyle, 'Standard', 'the session text style is the real seed');
  assert.equal(seeded.hAlign, 'left');
  assert.equal(seeded.vAlign, 'baseline');
  assert.equal(seeded.x, '0');
  assert.equal(seeded.y, '0');
  assert.equal(seeded.z, '0');
  assert.equal(seeded.tag, '');
  assert.equal(seeded.prompt, '');
  assert.equal(seeded.defaultValue, '');
  for (const mode of ATTRIBUTE_DEFINITION_MODES) assert.equal(seeded[mode.id], false, mode.id);
  assert.equal(seeded.lockPosition, false);
  assert.equal(seeded.annotative, false);

  // Without a reported text height the field starts empty (the refusal, not a
  // fabricated 1.0, is what `OK` shows until the user types one).
  const noHeight = attributeDefinitionDraftFor({ blocks: status.blocks });
  assert.equal(noHeight.block, 'door');
  assert.equal(noHeight.height, '');
  // A selected INSERT whose block is not a choice falls back to the first row.
  const stale = attributeDefinitionDraftFor({
    blocks: status.blocks,
    blockAttributes: { blocks: [], selectedInsert: { entityId: '1', block: 'gone', blockId: '7', attributes: [] } },
  });
  assert.equal(stale.block, 'door');
  assert.equal(attributeDefinitionDraftFor(null).block, '');
});

test('the typed ATTDEF line is exactly the host grammar', () => {
  assert.equal(commandOf({}), 'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0');
  assert.equal(
    commandOf({ prompt: 'Enter value of door', z: '3', invisible: true, constant: true, verify: true, preset: true }),
    'ATTDEF door DOOR1 A-101 PROMPT "Enter value of door" POSITION 1 2 3 HEIGHT 2.5 ROTATION 0'
      + ' INVISIBLE CONSTANT VERIFY PRESET',
  );
  // Quoting: whitespace wraps, an empty default stays one positional token, and
  // the flags keep the dialog's order.
  assert.equal(
    commandOf({ block: 'My Block', tag: 'A B', defaultValue: '', x: '0', y: '0', height: '1' }),
    'ATTDEF "My Block" "A B" "" POSITION 0 0 HEIGHT 1 ROTATION 0',
  );
  assert.equal(
    commandOf({ defaultValue: 'A 101', verify: true }),
    'ATTDEF door DOOR1 "A 101" POSITION 1 2 HEIGHT 2.5 ROTATION 0 VERIFY',
  );
  assert.equal(
    commandOf({ defaultValue: 'A 101', preset: true, invisible: true }),
    'ATTDEF door DOOR1 "A 101" POSITION 1 2 HEIGHT 2.5 ROTATION 0 INVISIBLE PRESET',
  );
  // The host-supported options the dialog now exposes are sent on the same
  // typed line: LOCK / ANNOTATIVE are mode flags, WIDTH / OBLIQUE / WRAP are
  // the text options (`WRAP` is the reference `Boundary width`).
  assert.equal(
    commandOf({ lockPosition: true, annotative: true }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 LOCK ANNOTATIVE',
  );
  assert.equal(
    commandOf({ widthFactor: '0.8', oblique: '15', wrapWidth: '12' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WIDTH 0.8 OBLIQUE 15 WRAP 12',
  );
  assert.equal(
    commandOf({ lockPosition: true, widthFactor: '2', oblique: '-5', wrapWidth: '3.5', annotative: true }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WIDTH 2 OBLIQUE -5 WRAP 3.5 LOCK ANNOTATIVE',
  );
  // Minor 74: the real Multiple lines switch sends `MULTILINE ON`.
  assert.equal(
    commandOf({ multipleLines: true, wrapWidth: '12' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WRAP 12 MULTILINE ON',
  );
  // The default width factor / oblique / empty boundary stay implicit.
  assert.equal(
    commandOf({ widthFactor: '1', oblique: '0', wrapWidth: '' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0',
  );
  // Numbers are values: the spelling normalises to what the payload carries.
  assert.equal(commandOf({ height: '2.50', rotation: '45.0' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 45');
  // A tag and prompt keep their typed case and their stored spelling.
  assert.equal(
    commandOf({ tag: 'Room', prompt: 'Ground floor' }),
    'ATTDEF door Room A-101 PROMPT "Ground floor" POSITION 1 2 HEIGHT 2.5 ROTATION 0',
  );
  // STYLE and JUSTIFY are real: the default left/baseline and empty style stay
  // implicit, while explicit choices are spelled on the typed line.
  assert.equal(
    commandOf({ textStyle: 'Header', hAlign: 'center', vAlign: 'middle' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 STYLE Header '
      + 'JUSTIFY CENTER MIDDLE',
  );
  assert.equal(
    commandOf({ textStyle: 'My Style', hAlign: 'right', vAlign: 'top' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 STYLE "My Style" '
      + 'JUSTIFY RIGHT TOP',
  );
});

test('an unrepresentable draft is refused by name, before IPC', () => {
  const cases: readonly (readonly [Partial<AttributeDefinitionDraft>, string])[] = [
    [{ block: '' }, ATTDEF_REFUSAL.noBlock],
    [{ block: '   ' }, ATTDEF_REFUSAL.noBlock],
    [{ block: 'a"b' }, ATTDEF_REFUSAL.unrepresentable],
    [{ tag: '' }, ATTDEF_REFUSAL.noTag],
    [{ tag: '  ' }, ATTDEF_REFUSAL.noTag],
    [{ tag: 'a"b' }, ATTDEF_REFUSAL.unrepresentable],
    [{ tag: 'a\nb' }, ATTDEF_REFUSAL.unrepresentable],
    [{ defaultValue: 'say "hi"' }, ATTDEF_REFUSAL.unrepresentable],
    [{ prompt: 'line\nbreak' }, ATTDEF_REFUSAL.unrepresentable],
    [{ height: '' }, ATTDEF_REFUSAL.badHeight],
    [{ height: '0' }, ATTDEF_REFUSAL.badHeight],
    [{ height: '-1' }, ATTDEF_REFUSAL.badHeight],
    [{ height: 'tall' }, ATTDEF_REFUSAL.badHeight],
    [{ height: 'Infinity' }, ATTDEF_REFUSAL.badHeight],
    [{ rotation: '' }, ATTDEF_REFUSAL.badNumber],
    [{ rotation: 'NaN' }, ATTDEF_REFUSAL.badNumber],
    [{ oblique: '' }, ATTDEF_REFUSAL.badNumber],
    [{ oblique: 'Infinity' }, ATTDEF_REFUSAL.badNumber],
    [{ widthFactor: '' }, ATTDEF_REFUSAL.badNumber],
    [{ widthFactor: 'wide' }, ATTDEF_REFUSAL.badNumber],
    [{ widthFactor: '0' }, ATTDEF_REFUSAL.badWidth],
    [{ widthFactor: '-2' }, ATTDEF_REFUSAL.badWidth],
    [{ wrapWidth: 'thin' }, ATTDEF_REFUSAL.badNumber],
    [{ wrapWidth: '0' }, ATTDEF_REFUSAL.badWidth],
    [{ wrapWidth: '-1' }, ATTDEF_REFUSAL.badWidth],
    [{ x: 'left' }, ATTDEF_REFUSAL.badNumber],
    [{ y: '' }, ATTDEF_REFUSAL.badNumber],
    [{ z: 'Infinity' }, ATTDEF_REFUSAL.badNumber],
  ];
  for (const [overrides, reasonKey] of cases) {
    assert.deepEqual(
      attributeDefinitionCommand(draft(overrides)),
      { kind: 'refused', reasonKey },
      JSON.stringify(overrides),
    );
  }
  for (const reasonKey of Object.values(ATTDEF_REFUSAL)) {
    assert.equal(typeof zh[reasonKey], 'string', reasonKey);
    assert.equal(typeof en[reasonKey], 'string', reasonKey);
  }
});

test('every generated line parses with the host mirror and is admitted', () => {
  const lines = [
    commandOf({}),
    commandOf({ prompt: 'P', z: '4', preset: true }),
    commandOf({ block: 'My Block', tag: 'A B', defaultValue: '' }),
    commandOf({ defaultValue: 'A 101', invisible: true }),
    commandOf({ lockPosition: true, annotative: true, widthFactor: '0.8', oblique: '15', wrapWidth: '12' }),
    commandOf({ textStyle: 'Header', hAlign: 'center', vAlign: 'middle' }),
  ];
  for (const line of lines) {
    assert.equal(isAttributeDefinitionArgument(line.slice('ATTDEF '.length)), true, line);
    const admission = admitCommandText(line, { status: DOC });
    assert.equal(admission.kind, 'admitted', `${line}: ${JSON.stringify(admission)}`);
  }
  // The generation flags are optional definition switches on the same line.
  assert.equal(isAttributeDefinitionArgument('TITLE ROOM A BACKWARDS UPSIDE_DOWN'), true);
  assert.equal(isAttributeDefinitionArgument('TITLE ROOM A UPSIDEDOWN'), true);
  assert.equal(isAttributeDefinitionArgument('TITLE ROOM A MULTILINE ON WRAP 10'), true);
  assert.equal(isAttributeDefinitionArgument('TITLE ROOM A MULTI'), true);
  assert.equal(isAttributeDefinitionArgument('TITLE ROOM A MULTILINE MAYBE'), false);
  assert.equal(
    admitCommandText('ATTDEF TITLE ROOM A BACKWARDS UPSIDE_DOWN', { status: DOC }).kind,
    'admitted',
  );
});

test('the dialog mounts the official layout, writes through the one funnel', async () => {
  const dialog = await readModule('components/AttributeDefinitionDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  // The four reference groups, in the reference order.
  const groupOrder = [...dialog.matchAll(/data-group="([a-z_]+)"/g)].map(match => match[1]);
  assert.deepEqual(groupOrder, ['mode', 'attribute', 'text_settings', 'insertion_point']);
  // Real controls: the block choice, the three attribute fields, height,
  // rotation, the three coordinates and the four mode flags.
  for (const id of ['attdef-block', 'attdef-tag', 'attdef-prompt', 'attdef-default',
    'attdef-height', 'attdef-rotation', 'attdef-width-factor', 'attdef-oblique',
    'attdef-boundary-width', 'attdef-justify-h', 'attdef-justify-v', 'attdef-text-style']) {
    assert.ok(dialog.includes(`id="${id}"`), `missing ${id}`);
  }
  // Real switches: Lock position is a mode checkbox and Annotative is a real
  // text-setting checkbox, both bound to the draft.
  assert.equal(ATTRIBUTE_DEFINITION_MODES.some(mode => mode.id === 'lockPosition'), true);
  assert.ok(dialog.includes("onChange={event => set('annotative', event.target.checked)}"));
  assert.ok(dialog.includes('id={field.id}'), 'the insertion-point fields keep their modelled ids');
  assert.deepEqual(ATTRIBUTE_DEFINITION_AXES.map(field => field.id), ['attdef-x', 'attdef-y', 'attdef-z']);
  assert.deepEqual(ATTRIBUTE_DEFINITION_AXES.map(field => field.axis), ['x', 'y', 'z']);
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_MODES.map('));
  assert.equal(ATTRIBUTE_DEFINITION_PENDING_MODES.length, 0, 'Multiple lines is a real mode now');
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_AXES.map('));
  assert.ok(dialog.includes('attributeDefinitionBlockOptions(status)'));
  assert.ok(dialog.includes('attributeDefinitionCommand(draft)'));
  assert.ok(dialog.includes('shell.canCommand(plan.command)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes("import './attribute-definition-dialog.css'"));
  // Pending: visibly disabled, titled with its own sentence, never submitting.
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('disabled data-pending="true"'));
  // Each group with an unmodelled control also says so in visible copy.
  for (const key of ['attdef.pending.insertion']) {
    assert.ok(dialog.includes(`t('${key}')`), `missing the visible pending sentence ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }
  // The Text Settings group has no unmodelled control left (Justification and
  // Text style are real), so neither the dialog nor the catalog keeps the
  // obsolete "unmodelled controls stay disabled" sentence or the old
  // per-control placeholders.
  assert.equal(dialog.includes('attdef.pending.text_settings'), false, 'no stale Text Settings pending note');
  for (const key of ['attdef.pending.text_settings', 'attdef.pending.justification', 'attdef.pending.text_style']) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  for (const key of ['attdef.pending.mode', 'attdef.pending.multiple_lines']) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  assert.ok(dialog.includes('ATTDEF_PICK_POINT_PENDING_KEY'));
  assert.ok(dialog.includes('ATTDEF_HELP_PENDING_KEY'));
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS.map('));
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS.map('));
  assert.ok(dialog.includes("onChange={event => set('textStyle', event.target.value)}"));
  // The dialog claims no creation of its own: the host verdict is on the line.
  assert.equal(dialog.includes('attdef.success'), false);
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(PRODUCT.test(dialog), false, 'no reference product name');
});

test('the dialog is wired through the chrome surfaces and the one funnel', async () => {
  resetChromeSurfaces();
  openAttributeDefinition();
  assert.equal(chromeSurfaceSnapshot().attributeDefinition, true);
  openBlockAttributeManager();
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, true);
  assert.equal(chromeSurfaceSnapshot().attributeDefinition, false, 'one chrome float at a time');
  openEnhancedAttributeEditor();
  assert.equal(chromeSurfaceSnapshot().enhancedAttributeEditor, true);
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, false);
  closeAttributeDefinition();
  assert.equal(chromeSurfaceSnapshot().attributeDefinition, false);
  resetChromeSurfaces();

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly attributeDefinition: boolean'));
  assert.ok(surfaces.includes('export function openAttributeDefinition()'));
  assert.ok(surfaces.includes('export function closeAttributeDefinition()'));
  assert.ok(surfaces.includes('if (!state.attributeDefinition) return;'), 'the close is idempotent');

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('import { AttributeDefinitionDialog }'));
  assert.ok(chrome.includes('<AttributeDefinitionDialog onClose={closeAttributeDefinition} />'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openAttributeDefinition,'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('isAttributeDefinitionDialogCommand(text)'));
  assert.ok(selectors.includes("case 'attributeDefinition': openAttributeDefinition(); break;"));
  assert.ok(selectors.includes('readonly openAttributeDefinition: () => void;'));
});

test('every dialog key exists in both catalogs without the reference product name', () => {
  const keys = Object.keys(en).filter(key => key.startsWith('attdef.'));
  assert.ok(keys.length >= 45, `expected the attribute-definition rows, got ${keys.length}`);
  assert.deepEqual(keys.filter(key => !(key in zh)), [], 'en/zh key sets stay identical');

  // Every key the model's tables name is a real catalog row, not a typo.
  const referenced = new Set<string>();
  for (const mode of ATTRIBUTE_DEFINITION_MODES) referenced.add(mode.labelKey);
  for (const axis of ATTRIBUTE_DEFINITION_AXES) referenced.add(axis.labelKey);
  for (const field of ATTRIBUTE_DEFINITION_PENDING_MODES) {
    referenced.add(field.labelKey);
    referenced.add(field.pendingKey);
  }
  for (const field of ATTRIBUTE_DEFINITION_PENDING_TEXT_SETTINGS) {
    referenced.add(field.labelKey);
    referenced.add(field.pendingKey);
  }
  assert.equal(ATTRIBUTE_DEFINITION_PENDING_MODES.length, 0, 'Multiple lines is a real mode');
  assert.equal(ATTRIBUTE_DEFINITION_PENDING_TEXT_SETTINGS.length, 0, 'Justification and Text style are real');
  assert.equal(ATTRIBUTE_DEFINITION_PENDING_FIELDS.length, 0, 'no unmodelled mode stays enumerated');
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS.length, 3);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS.length, 4);
  assert.deepEqual(
    attributeDefinitionTextStyles({
      currentProperties: { textStyle: 'Standard', textStyleOptions: ['Standard', 'Header'] },
      textStyles: [{ name: 'Header', resourceKeys: [] }],
    }),
    ['Standard', 'Header'],
  );
  for (const key of referenced) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }

  for (const key of keys) {
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `product name in ${key}`);
    assert.equal(CJK.test(en[key]), false, `CJK in the English row ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
  }
  // The failure sentence carries its reason in both locales.
  assert.equal(en['attdef.error.failed'].includes('{reason}'), true);
  assert.equal(zh['attdef.error.failed'].includes('{reason}'), true);
});
