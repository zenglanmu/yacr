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

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;

const NO_FLAGS: CadBlockAttributeFlags = Object.freeze({
  invisible: false,
  constant: false,
  verify: false,
  preset: false,
  lockedPosition: false,
  annotative: false,
});

function definition(
  tag: string,
  prompt: string,
  defaultValue: string,
  order: number,
  overrides: Partial<CadBlockAttributeFlags> = {},
) {
  return { tag, prompt, defaultValue, order, flags: { ...NO_FLAGS, ...overrides } };
}

const REPORT: CadBlockAttributes = {
  blocks: [{
    name: 'door',
    blockId: '1',
    referenceCount: 2,
    currentSpaceReferenceCount: 1,
    attributes: [
      definition('DOOR1', 'Enter value of door', '', 0, { lockedPosition: true }),
      definition('DOOR2', 'Enter value of door 2', 'X', 1, { invisible: true, constant: true }),
    ],
  }, {
    name: null,
    blockId: '9',
    referenceCount: 0,
    currentSpaceReferenceCount: 0,
    attributes: [definition('TAG', 'Prompt', 'D', 0)],
  }],
  selectedInsert: {
    entityId: '40',
    block: 'door',
    blockId: '1',
    attributes: [
      { tag: 'DOOR1', prompt: 'Enter value of door', value: 'DOOR2', flags: NO_FLAGS },
      { tag: 'DOOR1', prompt: 'Enter value of door', value: 'DOOR3', flags: NO_FLAGS },
      { tag: 'CONST', prompt: null, value: 'fixed', flags: { ...NO_FLAGS, constant: true } },
    ],
  },
  applyChangesToExistingReferences: true,
};

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare BATTMAN and EATTEDIT open their dialogs; argument forms stay router lines', () => {
  for (const text of ['BATTMAN', 'battman', ' Battman ']) {
    assert.equal(isBattmanDialogCommand(text), true, JSON.stringify(text));
    assert.deepEqual(localSelectorFor(text, 'desktop'), { kind: 'blockAttributeManager' });
  }
  for (const text of ['EATTEDIT', 'eattedit']) {
    assert.equal(isEnhancedAttributeEditorDialogCommand(text), true, JSON.stringify(text));
    assert.deepEqual(localSelectorFor(text, 'mobile'), { kind: 'enhancedAttributeEditor' });
  }
  // Every argument form and every neighbouring word keeps reaching the host.
  for (const text of [
    'EATTEDIT door DOOR1=B', 'BATTMAN door', 'ATTDEF door TAG DEFAULT',
    'ATTSYNC door', 'ATTEDIT door TAG B', '-ATTEDIT door TAG B', 'EATTEDIT door',
  ]) {
    assert.equal(isBattmanDialogCommand(text), false, text);
    assert.equal(isEnhancedAttributeEditorDialogCommand(text), false, text);
    assert.equal(localSelectorFor(text, 'desktop'), null, text);
  }
});

test('the projection is parsed strictly and stays optional for an older host', () => {
  const status = parseCadStatus({ ...baseStatus, blockAttributes: REPORT });
  assert.equal(blockAttributesOf(status)?.blocks.length, 2);
  assert.equal(blockAttributesOf(parseCadStatus({ ...baseStatus })), null);
  // `selectedInsert` omitted is a real answer (nothing selected), not an error.
  const noSelection = parseCadStatus({
    ...baseStatus,
    blockAttributes: { blocks: REPORT.blocks },
  });
  assert.equal(blockAttributesOf(noSelection)?.selectedInsert, undefined);
  for (const bad of [
    { blocks: 'no' },
    { blocks: [{ ...REPORT.blocks[0], referenceCount: -1 }] },
    { blocks: [{ ...REPORT.blocks[0], name: 7 }] },
    { blocks: [{ ...REPORT.blocks[0], attributes: [{ ...REPORT.blocks[0].attributes[0], order: 1.5 }] }] },
    { blocks: [{ ...REPORT.blocks[0], attributes: [{ ...REPORT.blocks[0].attributes[0], flags: { ...NO_FLAGS, verify: 'yes' } }] }] },
    { blocks: [], selectedInsert: { ...REPORT.selectedInsert, entityId: '' } },
    { blocks: [], selectedInsert: { ...REPORT.selectedInsert, attributes: [{ ...REPORT.selectedInsert!.attributes[0], prompt: 7 }] } },
    { blocks: [], applyChangesToExistingReferences: 'yes' },
    { blocks: [], applyChangesToExistingReferences: 1 },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, blockAttributes: bad }), /CAD_STATUS_INVALID/);
  }
  // An older host that omits the switch is an honest unknown, not `false`.
  const noSwitch = parseCadStatus({
    ...baseStatus,
    blockAttributes: { blocks: REPORT.blocks },
  });
  assert.equal(blockAttributeApplyExistingSetting(blockAttributeModel(noSwitch)), null);
  assert.equal(
    blockAttributeApplyExistingSetting(blockAttributeModel({
      ...baseStatus,
      blockAttributes: REPORT,
    })),
    true,
  );
  const offSwitch = parseCadStatus({
    ...baseStatus,
    blockAttributes: { blocks: REPORT.blocks, applyChangesToExistingReferences: false },
  });
  assert.equal(blockAttributeApplyExistingSetting(blockAttributeModel(offSwitch)), false);
});

test('the manager model reads the real rows, labels and modes', () => {
  const model = blockAttributeModel({ ...baseStatus, blockAttributes: REPORT });
  assert.equal(model.hasDocument, true);
  assert.equal(model.blocks.length, 2);
  const options = blockAttributeBlockOptions(model);
  assert.equal(options[0].label, 'door');
  assert.equal(options[0].definitionCount, 2);
  assert.equal(options[0].referenceCount, 2);
  assert.equal(options[0].currentSpaceReferenceCount, 1);
  // An unnamed block keeps the host's own identity instead of a fake name.
  assert.equal(options[1].label, 'block#9');
  assert.equal(options[1].name, null);
  assert.equal(blockAttributeBlockLabel({ name: null, blockId: '9' }), 'block#9');
  assert.equal(blockAttributeModes(NO_FLAGS), '');
  assert.equal(blockAttributeModes(REPORT.blocks[0].attributes[0].flags), 'L');
  assert.equal(
    blockAttributeModes({
      invisible: true, constant: true, verify: true, preset: true, lockedPosition: true, annotative: true,
    }),
    'ICVPL',
    'the reference order is I,C,V,P,L and annotative has no invented letter',
  );
  assert.deepEqual(BLOCK_ATTRIBUTE_MANAGER_COLUMNS.map(column => column.labelKey), [
    'block_attribute.manager.column.tag',
    'block_attribute.manager.column.prompt',
    'block_attribute.manager.column.default',
    'block_attribute.manager.column.modes',
  ]);
  // No document and no report are distinct honest answers.
  assert.equal(blockAttributeModel(null).hasDocument, false);
  assert.equal(blockAttributeModel({ documentLabel: null }).report, null);
  assert.deepEqual(blockAttributeModel(null).blocks, []);
  // Select block reads the one selected INSERT's real block id only when that
  // block is in the manager's real list.
  assert.equal(blockAttributeSelectedBlockId(model), '1');
  assert.equal(blockAttributeSelectedBlockId(blockAttributeModel({ ...baseStatus })), null);
  const unknownBlock = blockAttributeModel({
    ...baseStatus,
    blockAttributes: {
      blocks: REPORT.blocks,
      selectedInsert: { ...REPORT.selectedInsert!, blockId: 'missing' },
    },
  });
  assert.equal(blockAttributeSelectedBlockId(unknownBlock), null);
});

test('the editor rows mark duplicate tags and keep constant rows read-only', () => {
  const model = blockAttributeModel({ ...baseStatus, blockAttributes: REPORT });
  const rows = enhancedAttributeRows(model);
  assert.equal(rows.length, 3);
  assert.equal(rows[0].duplicateTag, true);
  assert.equal(rows[1].duplicateTag, true);
  assert.equal(rows[2].duplicateTag, false, 'a unique tag is not emphasized');
  assert.equal(attributeValueEditable(rows[0].row), true);
  assert.equal(attributeValueEditable(rows[2].row), false, 'a constant value is fixed');
  assert.deepEqual([...duplicateAttributeTags([{ tag: 'a' }, { tag: 'A' }, { tag: 'b' }])], ['a']);
  assert.deepEqual(ENHANCED_ATTRIBUTE_EDITOR_TABS.map(tab => tab.id), ['attribute', 'textOptions', 'properties']);
});

test('the editor Text Options and Properties command is real and diff-only', () => {
  const row = {
    tag: 'DOOR1',
    prompt: 'Enter value of door',
    value: 'DOOR2',
    flags: { ...NO_FLAGS },
    text: {
      height: 2.5,
      rotation: 0,
      style: 'Standard',
      widthFactor: 1,
      hAlign: 'left' as const,
      vAlign: 'baseline' as const,
      wrapWidth: null,
      oblique: 0,
      backwards: false,
      upsideDown: false,
    },
    properties: { layer: '0', color: 'ByLayer', linetype: 'ByLayer', lineweight: 'ByLayer' },
  };
  const clean = enhancedAttributeDraftFor(row);
  assert.deepEqual(enhancedAttributeRowCommand('door', 'DOOR1', row, clean), {
    kind: 'refused', reasonKey: 'block_attribute.refusal.no_change',
  });
  const edited = {
    ...clean,
    height: '3.5',
    rotation: '45',
    widthFactor: '0.8',
    oblique: '15',
    wrapWidth: '10',
    textStyle: 'Header',
    hAlign: 'center' as const,
    vAlign: 'middle' as const,
    annotative: true,
    backwards: true,
    upsideDown: true,
    layer: 'DETAIL',
    color: '#ff0000',
    linetype: 'DASHED',
    lineweight: '0.35',
  };
  const plan = enhancedAttributeRowCommand('door', 'DOOR1', row, edited);
  assert.equal(plan.kind, 'command');
  const command = plan.kind === 'command' ? plan.command : '';
  assert.equal(
    command,
    'EATTEDIT door DOOR1=DOOR2 HEIGHT 3.5 ROTATION 45 WIDTH 0.8 OBLIQUE 15 WRAP 10 '
      + 'STYLE Header JUSTIFY CENTER MIDDLE ANNOTATIVE ON BACKWARDS ON UPSIDEDOWN ON '
      + 'LAYER DETAIL COLOR #ff0000 '
      + 'LINETYPE DASHED LINEWEIGHT 0.35',
  );
  assert.equal(isEnhancedAttributeEditArgument(command.slice('EATTEDIT '.length)), true);
  // Clearing the wrap boundary sends the documented zero; changing only the
  // value still produces the historical value-only line.
  const noWrap = enhancedAttributeRowCommand('door', 'DOOR1', {
    ...row,
    text: { ...row.text, wrapWidth: 10 },
  }, { ...clean, wrapWidth: '' });
  assert.deepEqual(noWrap, { kind: 'command', command: 'EATTEDIT door DOOR1=DOOR2 WRAP 0' });
  assert.equal(ATTRIBUTE_ALIGN_H_OPTIONS.length, 3);
  assert.equal(ATTRIBUTE_ALIGN_V_OPTIONS.length, 4);
  // Invalid draft values refuse before IPC; an older host without the text/
  // properties row keeps those fields out of the line.
  assert.deepEqual(
    enhancedAttributeRowCommand('door', 'DOOR1', row, { ...clean, height: '0' }),
    { kind: 'refused', reasonKey: 'block_attribute.refusal.bad_height' },
  );
  assert.deepEqual(
    enhancedAttributeRowCommand('door', 'DOOR1', row, { ...clean, textStyle: '' }),
    { kind: 'refused', reasonKey: 'block_attribute.refusal.no_style' },
  );
  const oldHostRow = { tag: 'DOOR1', prompt: null, value: 'DOOR2', flags: { ...NO_FLAGS } };
  assert.deepEqual(
    enhancedAttributeRowCommand('door', 'DOOR1', oldHostRow, {
      ...clean,
      value: 'DOOR3',
      height: '99',
      layer: 'OTHER',
    }),
    { kind: 'command', command: 'EATTEDIT door DOOR1=DOOR3' },
  );
  // The generation flags are real diff-only writes; turning a stored flag off
  // sends the explicit OFF token, and the local grammar admits the line.
  const biasedRow = {
    ...row,
    text: { ...row.text, backwards: true, upsideDown: true },
  };
  const unbiased = enhancedAttributeDraftFor(biasedRow);
  assert.equal(unbiased.backwards, true);
  assert.equal(unbiased.upsideDown, true);
  const cleared = enhancedAttributeRowCommand('door', 'DOOR1', biasedRow, {
    ...unbiased, backwards: false, upsideDown: false,
  });
  assert.deepEqual(cleared, {
    kind: 'command', command: 'EATTEDIT door DOOR1=DOOR2 BACKWARDS OFF UPSIDEDOWN OFF',
  });
  if (cleared.kind === 'command') {
    assert.equal(isEnhancedAttributeEditArgument(cleared.command.slice('EATTEDIT '.length)), true);
  }
  const turnedOn = enhancedAttributeRowCommand('door', 'DOOR1', row, {
    ...clean, backwards: true, upsideDown: true,
  });
  assert.deepEqual(turnedOn, {
    kind: 'command', command: 'EATTEDIT door DOOR1=DOOR2 BACKWARDS ON UPSIDEDOWN ON',
  });
  // Both spelling variants are admitted by the local grammar.
  assert.equal(isEnhancedAttributeEditArgument('door DOOR1=DOOR2 UPSIDE_DOWN ON'), true);
  assert.equal(isEnhancedAttributeEditArgument('door DOOR1=DOOR2 BACKWARDS maybe'), false);
});

test('the strict status parser accepts the additive text/properties rows and rejects malformed ones', () => {
  const withText = {
    ...REPORT,
    selectedInsert: {
      ...REPORT.selectedInsert!,
      attributes: [
        {
          ...REPORT.selectedInsert!.attributes[0],
          text: {
            height: 2.5,
            rotation: 15,
            style: 'Standard',
            widthFactor: 1,
            hAlign: 'center',
            vAlign: 'middle',
            wrapWidth: 10,
            oblique: 5,
            backwards: false,
            upsideDown: true,
          },
          properties: {
            layer: '0',
            color: '#ff0000',
            linetype: 'DASHED',
            lineweight: '0.35',
          },
        },
        ...REPORT.selectedInsert!.attributes.slice(1),
      ],
    },
  };
  const parsed = parseCadStatus({ ...baseStatus, blockAttributes: withText });
  const row = blockAttributesOf(parsed)?.selectedInsert?.attributes[0];
  assert.equal(row?.text?.hAlign, 'center');
  assert.equal(row?.properties?.lineweight, '0.35');
  for (const bad of [
    { ...withText, selectedInsert: { ...withText.selectedInsert, attributes: [{ ...withText.selectedInsert.attributes[0], text: { ...withText.selectedInsert.attributes[0].text, height: 0 } }] } },
    { ...withText, selectedInsert: { ...withText.selectedInsert, attributes: [{ ...withText.selectedInsert.attributes[0], text: { ...withText.selectedInsert.attributes[0].text, hAlign: 'justify' } }] } },
    { ...withText, selectedInsert: { ...withText.selectedInsert, attributes: [{ ...withText.selectedInsert.attributes[0], text: { ...withText.selectedInsert.attributes[0].text, backwards: 'yes' } }] } },
    { ...withText, selectedInsert: { ...withText.selectedInsert, attributes: [{ ...withText.selectedInsert.attributes[0], text: { ...withText.selectedInsert.attributes[0].text, upsideDown: 1 } }] } },
    { ...withText, selectedInsert: { ...withText.selectedInsert, attributes: [{ ...withText.selectedInsert.attributes[0], properties: { ...withText.selectedInsert.attributes[0].properties, color: 7 } }] } },
    { ...withText, selectedInsert: { ...withText.selectedInsert, attributes: [{ ...withText.selectedInsert.attributes[0], text: 'bad' }] } },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, blockAttributes: bad }), /CAD_STATUS_INVALID/);
  }
});

test('ATTSYNC and EATTEDIT commands are exactly the host grammar', () => {
  assert.deepEqual(attributeSyncCommand('door'), { kind: 'command', command: 'ATTSYNC door' });
  assert.deepEqual(attributeSyncCommand('My Block'), { kind: 'command', command: 'ATTSYNC "My Block"' });
  assert.deepEqual(attributeSyncCommand(null), {
    kind: 'refused', reasonKey: 'block_attribute.refusal.no_block_name',
  });
  assert.deepEqual(attributeSyncCommand('a"b'), {
    kind: 'refused', reasonKey: 'block_attribute.refusal.unrepresentable',
  });

  const simple = enhancedAttributeEditCommand('door', 'DOOR1', 'DOOR2');
  assert.deepEqual(simple, { kind: 'command', command: 'EATTEDIT door DOOR1=DOOR2' });
  const spaced = enhancedAttributeEditCommand('My Block', 'DOOR1', 'B 1');
  assert.deepEqual(spaced, { kind: 'command', command: 'EATTEDIT "My Block" "DOOR1=B 1"' });
  assert.deepEqual(
    enhancedAttributeEditCommand('door', 'DOOR1', ''),
    { kind: 'command', command: 'EATTEDIT door DOOR1=' },
    'clearing a value is a real assignment',
  );
  for (const [block, tag, value, reasonKey] of [
    ['', 'T', 'v', 'block_attribute.refusal.no_block_name'],
    [null, 'T', 'v', 'block_attribute.refusal.no_block_name'],
    ['B', '  ', 'v', 'block_attribute.refusal.no_tag'],
    ['B', 'T=1', 'v', 'block_attribute.refusal.unrepresentable'],
    ['B', 'T', 'say "hi"', 'block_attribute.refusal.unrepresentable'],
    ['B"1', 'T', 'v', 'block_attribute.refusal.unrepresentable'],
  ] as const) {
    assert.deepEqual(
      enhancedAttributeEditCommand(block, tag, value),
      { kind: 'refused', reasonKey },
      `${block} / ${tag} / ${value}`,
    );
  }

  // The generated lines parse with the frontend mirror of the host grammars.
  assert.equal(isAttributeSyncArgument('door'), true);
  for (const plan of [simple, spaced]) {
    assert.equal(plan.kind, 'command');
    if (plan.kind !== 'command') continue;
    assert.equal(
      isEnhancedAttributeEditArgument(plan.command.slice('EATTEDIT '.length)),
      true,
      plan.command,
    );
  }
  // And the EATTEDIT line is admitted through the one funnel's admission.
  const admitted = admitCommandText('EATTEDIT door DOOR1=DOOR2', { status: baseStatus });
  assert.equal(admitted.kind, 'admitted');
});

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
