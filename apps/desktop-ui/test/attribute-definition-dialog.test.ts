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
  ATTDEF_ALIGN_BELOW_PENDING_KEY,
  ATTDEF_HELP_PENDING_KEY,
  ATTDEF_REFUSAL,
  ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY,
  ATTRIBUTE_DEFINITION_AXES,
  ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS,
  ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS,
  ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS,
  ATTRIBUTE_DEFINITION_MODES,
  attributeDefinitionBlockOptions,
  attributeDefinitionCommand,
  attributeDefinitionDraftFor,
  attributeDefinitionJustificationSelection,
  attributeDefinitionJustificationValue,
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
  // The host-supported options are sent on the same typed line: LOCK /
  // ANNOTATIVE are mode flags, WIDTH / OBLIQUE / WRAP are text options (`WRAP`
  // is the reference `Boundary width`; the dialog keeps WIDTH / OBLIQUE at
  // their defaults because the official form does not show them).
  assert.equal(
    commandOf({ lockPosition: true, annotative: true }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 LOCK ANNOTATIVE',
  );
  assert.equal(
    commandOf({ widthFactor: '0.8', oblique: '15' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WIDTH 0.8 OBLIQUE 15',
  );
  // Boundary width only applies to a multi-line attribute: a value left in the
  // disabled field is ignored while Multiple lines is off.
  assert.equal(
    commandOf({ wrapWidth: '12' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0',
  );
  assert.equal(
    commandOf({ lockPosition: true, widthFactor: '2', oblique: '-5', wrapWidth: '3.5', annotative: true }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WIDTH 2 OBLIQUE -5 LOCK ANNOTATIVE',
  );
  assert.equal(
    commandOf({
      multipleLines: true,
      lockPosition: true,
      widthFactor: '2',
      oblique: '-5',
      wrapWidth: '3.5',
      annotative: true,
    }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WIDTH 2 OBLIQUE -5 WRAP 3.5 LOCK ANNOTATIVE MULTILINE ON',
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
    [{ multipleLines: true, wrapWidth: 'thin' }, ATTDEF_REFUSAL.badNumber],
    [{ multipleLines: true, wrapWidth: '0' }, ATTDEF_REFUSAL.badWidth],
    [{ multipleLines: true, wrapWidth: '-1' }, ATTDEF_REFUSAL.badWidth],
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

test('Justification is one combined choice and Boundary width follows Multiple lines', () => {
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS.length, 3);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS.length, 4);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.length, 12);
  const values = ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.map(option => option.value);
  assert.equal(new Set(values).size, 12, 'every combined choice has a unique value');
  for (const h of ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS) {
    for (const v of ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS) {
      const value = attributeDefinitionJustificationValue(h.value, v.value);
      assert.ok(values.includes(value), value);
      assert.deepEqual(
        attributeDefinitionJustificationSelection(value),
        { hAlign: h.value, vAlign: v.value },
        value,
      );
      assert.equal(typeof en[`attdef.justify.${h.value}_${v.value}`], 'string', value);
      assert.equal(typeof zh[`attdef.justify.${h.value}_${v.value}`], 'string', value);
    }
  }
  assert.equal(attributeDefinitionJustificationSelection('left'), null);
  assert.equal(attributeDefinitionJustificationSelection('middle/left'), null);
  // The combined label keys are catalog rows, not typos.
  for (const option of ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS) {
    assert.equal(typeof en[option.labelKey], 'string', option.labelKey);
    assert.equal(typeof zh[option.labelKey], 'string', option.labelKey);
  }

  // Boundary width is only validated and sent while Multiple lines is on; a
  // stale value in the disabled field cannot change or block a single-line
  // attribute.
  assert.equal(
    commandOf({ multipleLines: false, wrapWidth: '12' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0',
  );
  assert.equal(
    commandOf({ multipleLines: true, wrapWidth: '12' }),
    'ATTDEF door DOOR1 A-101 POSITION 1 2 HEIGHT 2.5 ROTATION 0 WRAP 12 MULTILINE ON',
  );
  assert.equal(attributeDefinitionCommand(draft({ multipleLines: false, wrapWidth: 'thin' })).kind, 'command');
  assert.deepEqual(
    attributeDefinitionCommand(draft({ multipleLines: true, wrapWidth: 'thin' })),
    { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badNumber },
  );
  assert.deepEqual(
    attributeDefinitionCommand(draft({ multipleLines: true, wrapWidth: '0' })),
    { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badWidth },
  );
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

test('the dialog mounts the two-column layout, writes through the one funnel', async () => {
  const dialog = await readModule('components/AttributeDefinitionDialog.tsx');
  const css = await readModule('components/attribute-definition-dialog.css');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  // Two columns: Mode over Insertion Point on the left, Attribute over Text
  // Settings on the right, in that document order.
  const groupOrder = [...dialog.matchAll(/data-group="([a-z_]+)"/g)].map(match => match[1]);
  assert.deepEqual(groupOrder, ['mode', 'insertion_point', 'attribute', 'text_settings']);
  assert.ok(dialog.includes('attdef-dialog__columns'));
  const left = dialog.indexOf('data-column="left"');
  const right = dialog.indexOf('data-column="right"');
  assert.ok(left > 0 && right > left, 'the left column comes before the right column');
  assert.ok(left < dialog.indexOf('data-group="mode"'));
  assert.ok(dialog.indexOf('data-group="mode"') < dialog.indexOf('data-group="insertion_point"'));
  assert.ok(dialog.indexOf('data-group="insertion_point"') < right);
  assert.ok(right < dialog.indexOf('data-group="attribute"'));
  assert.ok(dialog.indexOf('data-group="attribute"') < dialog.indexOf('data-group="text_settings"'));
  // The stylesheet lays the two columns out side by side.
  assert.match(css, /\.attdef-dialog__columns\s*\{[^}]*display:\s*grid/s);
  assert.match(css, /\.attdef-dialog__columns\s*\{[^}]*grid-template-columns:\s*158px minmax\(0,\s*1fr\)/s);
  // The dialog width matches the compact form; the right column uses a shorter
  // label gutter for Attribute rows and a wider one for Text Settings rows, with
  // a trailing icon-button column where the form has one.
  assert.match(css, /\.attdef-dialog\s*\{[^}]*width:\s*min\(458px,\s*calc\(100vw - 32px\)\)/s);
  assert.match(css, /\.attdef-dialog__row\s*\{[^}]*grid-template-columns:\s*var\(--attdef-label-col\)\s+minmax\(0,\s*1fr\)/s);
  assert.match(css, /\.attdef-dialog__row--button\s*\{[^}]*grid-template-columns:\s*var\(--attdef-label-col\)\s+minmax\(0,\s*1fr\)\s+18px/s);
  assert.match(css, /\.attdef-dialog__group\[data-group="text_settings"\]\s+\.attdef-dialog__row\s*\{[^}]*--attdef-label-col:\s*112px/s);
  assert.match(css, /\.attdef-dialog__label::after\s*\{\s*content:\s*':';?\s*\}/s);
  // The command-preview / pending-note block styles are gone with their JSX.
  assert.equal(css.includes('attdef-dialog__preview'), false);
  assert.equal(css.includes('attdef-dialog__pending'), false);

  // Real controls: the attribute fields, text settings and block choice.
  for (const id of ['attdef-block', 'attdef-tag', 'attdef-prompt', 'attdef-default',
    'attdef-height', 'attdef-rotation', 'attdef-boundary-width',
    'attdef-justification', 'attdef-text-style']) {
    assert.ok(dialog.includes(`id="${id}"`), `missing ${id}`);
  }
  // Width factor / Oblique are not in the reference form and the two old
  // justification selects were merged into one.
  for (const id of ['attdef-width-factor', 'attdef-oblique', 'attdef-justify-h', 'attdef-justify-v']) {
    assert.equal(dialog.includes(`id="${id}"`), false, `unexpected ${id}`);
  }
  for (const key of ['attdef.field.width_factor', 'attdef.field.oblique',
    'attdef.field.justify_h', 'attdef.field.justify_v']) {
    assert.equal(dialog.includes(key), false, `unexpected ${key}`);
  }
  // Justification is one select over the combined host alignment pairs.
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.map('));
  assert.ok(dialog.includes('attributeDefinitionJustificationValue(draft.hAlign, draft.vAlign)'));
  assert.ok(dialog.includes('onChange={event => setJustification(event.target.value)}'));
  assert.ok(dialog.includes('const next = attributeDefinitionJustificationSelection(value);'));
  assert.equal(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS'), false);
  assert.equal(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS'), false);
  // The label is "Text height" and Boundary width follows Multiple lines.
  assert.equal(en['attdef.field.height'], 'Text height');
  assert.equal(zh['attdef.field.height'], '文字高度');
  assert.ok(dialog.includes('disabled={shellBusy || !draft.multipleLines}'));
  assert.ok(dialog.includes("t('attdef.hint.boundary_width')"));

  // Six real modes, no pending-mode list; Annotative is a real switch.
  assert.deepEqual(ATTRIBUTE_DEFINITION_MODES.map(mode => mode.id),
    ['invisible', 'constant', 'verify', 'preset', 'lockPosition', 'multipleLines']);
  assert.equal(ATTRIBUTE_DEFINITION_MODES.some(mode => mode.id === 'lockPosition'), true);
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_MODES.map('));
  assert.ok(dialog.includes("onChange={event => set('annotative', event.target.checked)}"));
  assert.ok(dialog.includes('id={field.id}'), 'the insertion-point fields keep their modelled ids');
  assert.deepEqual(ATTRIBUTE_DEFINITION_AXES.map(field => field.id), ['attdef-x', 'attdef-y', 'attdef-z']);
  assert.deepEqual(ATTRIBUTE_DEFINITION_AXES.map(field => field.axis), ['x', 'y', 'z']);
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_AXES.map('));
  assert.ok(dialog.includes('attributeDefinitionBlockOptions(status)'));
  assert.ok(dialog.includes('attributeDefinitionCommand(draft)'));
  assert.ok(dialog.includes('shell.canCommand(plan.command)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes('setError(t(plan.reasonKey))'));
  assert.ok(dialog.includes("t('attdef.error.failed', { reason: reasonText(reason) })"));
  assert.ok(dialog.includes("import './attribute-definition-dialog.css'"));
  assert.ok(dialog.includes("onChange={event => set('textStyle', event.target.value)}"));
  // Default, Text height and Rotation stay real editable inputs; only the
  // trailing icon buttons are disabled placeholders.
  assert.ok(dialog.includes("onChange={event => set('defaultValue', event.target.value)}"));
  assert.ok(dialog.includes("onChange={event => set('height', event.target.value)}"));
  assert.ok(dialog.includes("onChange={event => set('rotation', event.target.value)}"));

  // Official icon buttons: Insert Field beside Default and the pick buttons
  // beside Text height, Rotation and Boundary width. Each is a disabled
  // placeholder with a short neutral tooltip and no handler — no fake pick or
  // field insertion.
  for (const [testId, labelKey] of [
    ['attdef-insert-field', 'attdef.action.insert_field'],
    ['attdef-pick-height', 'attdef.action.pick_height'],
    ['attdef-pick-rotation', 'attdef.action.pick_rotation'],
    ['attdef-pick-width', 'attdef.action.pick_width'],
  ] as const) {
    const at = dialog.indexOf(`data-testid="${testId}"`);
    assert.ok(at > 0, `missing ${testId}`);
    const open = dialog.lastIndexOf('<IconButton', at);
    const end = dialog.indexOf('/>', at);
    assert.ok(open >= 0 && end > at, `${testId} is an IconButton`);
    const tag = dialog.slice(open, end);
    assert.ok(tag.includes(`label={t('${labelKey}')}`), `${testId} keeps its accessible label`);
    assert.ok(tag.includes("title={t('attdef.unavailable')}"), `${testId} uses the short neutral tooltip`);
    assert.ok(tag.includes('disabled'), `${testId} is disabled`);
    assert.equal(tag.includes('onClick'), false, `${testId} has no handler`);
    assert.equal(typeof en[labelKey], 'string', `en missing ${labelKey}`);
    assert.equal(typeof zh[labelKey], 'string', `zh missing ${labelKey}`);
  }

  // Disabled placeholders: Specify on-screen, Align below previous, Help.
  assert.ok(dialog.includes("t(ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY)"));
  assert.ok(dialog.includes("t(ATTDEF_ALIGN_BELOW_PENDING_KEY)"));
  assert.ok(dialog.includes("t(ATTDEF_HELP_PENDING_KEY)"));
  assert.ok(dialog.includes("t('attdef.field.specify_on_screen')"));
  assert.ok(dialog.includes("t('attdef.field.align_below')"));
  assert.ok(dialog.includes('data-pending="true"'));
  for (const key of ['attdef.pending.specify_on_screen', 'attdef.pending.align_below', 'attdef.pending.help']) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }

  // Developer-note / command-preview / old pending copy is gone.
  for (const text of ['attdef.preview.label', 'attdef.note.host_verdict', 'attdef.pending.insertion',
    'attdef.pending.hint', 'attdef.pick_point', 'attdef-preview']) {
    assert.equal(dialog.includes(text), false, `stale ${text}`);
  }
  for (const key of ['attdef.preview.label', 'attdef.note.host_verdict', 'attdef.pending.insertion',
    'attdef.pending.hint', 'attdef.pick_point',
    'attdef.field.width_factor', 'attdef.field.oblique', 'attdef.field.justify_h',
    'attdef.field.justify_v', 'attdef.justification.fixed']) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  for (const key of ['attdef.pending.text_settings', 'attdef.pending.justification',
    'attdef.pending.text_style', 'attdef.pending.mode', 'attdef.pending.multiple_lines']) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  // The dialog claims no creation of its own: the host verdict is on the line.
  assert.equal(dialog.includes('attdef.success'), false);
  // No developer tone in the dialog copy or the stylesheet comment.
  for (const forbidden of [/not modelled/i, /in this build/i, /this build/i, /未建模/, /本构建/, /本版本/, /本宿主/]) {
    assert.equal(forbidden.test(dialog), false, `dev tone in dialog: ${forbidden}`);
  }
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
  for (const option of ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS) referenced.add(option.labelKey);
  for (const key of [
    'attdef.field.specify_on_screen',
    'attdef.field.align_below',
    'attdef.hint.boundary_width',
    ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY,
    ATTDEF_ALIGN_BELOW_PENDING_KEY,
    ATTDEF_HELP_PENDING_KEY,
  ]) referenced.add(key);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS.length, 3);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS.length, 4);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.length, 12);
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

  // Developer tone and implementation vocabulary never reach the visible copy.
  const DEV = /not model|this build|host|未建模|本构建|本版本|本宿主|参考实现/i;
  for (const key of keys) {
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `product name in ${key}`);
    assert.equal(CJK.test(en[key]), false, `CJK in the English row ${key}`);
    assert.equal(DEV.test(en[key]) || DEV.test(zh[key]), false, `dev tone in ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
  }
  // Disabled placeholders use one short neutral phrase and never explain the
  // implementation or the transport.
  for (const key of [
    'attdef.unavailable',
    'attdef.pending.specify_on_screen',
    'attdef.pending.align_below',
    'attdef.pending.help',
  ]) {
    assert.equal(en[key], 'Unavailable', key);
    assert.equal(zh[key], '当前不可用', key);
  }
  for (const key of ['attdef.ok_hint', 'attdef.error.not_admitted', 'attdef.refusal.unrepresentable']) {
    assert.equal(/command line|命令行|sent|发送/i.test(`${en[key]} ${zh[key]}`), false, `transport talk in ${key}`);
  }
  assert.equal(en['attdef.ok_hint'], 'Create the attribute definition.');
  assert.equal(zh['attdef.ok_hint'], '创建属性定义。');
  assert.equal(en['attdef.action.insert_field'], 'Insert Field');
  assert.equal(zh['attdef.action.insert_field'], '插入字段');
  for (const key of ['attdef.action.pick_height', 'attdef.action.pick_rotation', 'attdef.action.pick_width']) {
    assert.ok(en[key].trim().length > 0, `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh missing ${key}`);
  }
  // The failure sentence carries its reason in both locales.
  assert.equal(en['attdef.error.failed'].includes('{reason}'), true);
  assert.equal(zh['attdef.error.failed'].includes('{reason}'), true);
});
