// Split out of `attribute-definition-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { BASE, CJK, DOC, PRODUCT, commandOf, draft, en, zh };
