// Split out of `block-attribute-dialogs.test.ts` (piece 2) to keep both files within the 500-line gate.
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

test('selected INSERT dynamic parameters are validated when present and stay optional', () => {
  const parameter = {
    name: 'Radial',
    description: 'radius',
    typeCode: 1,
    units: 2,
    value: { kind: 'real', value: 20 },
    allowedValues: [{ kind: 'real', value: 5 }],
    readOnly: true,
    show: true,
    visible: true,
    parameterHandle: 9001,
    sourceUnresolved: false,
  };
  const withParameters = parseCadStatus({
    ...baseStatus,
    blockAttributes: {
      blocks: REPORT.blocks,
      selectedInsert: { ...REPORT.selectedInsert, dynamicParameters: [parameter] },
    },
  });
  assert.equal(
    blockAttributesOf(withParameters)?.selectedInsert?.dynamicParameters?.[0]?.name,
    'Radial',
  );
  // The key is omitted for an ordinary INSERT; present values must be rows.
  const omitted = parseCadStatus({
    ...baseStatus,
    blockAttributes: { blocks: REPORT.blocks, selectedInsert: REPORT.selectedInsert },
  });
  assert.equal(blockAttributesOf(omitted)?.selectedInsert?.dynamicParameters, undefined);
  for (const dynamicParameters of [
    'no',
    null,
    [{ ...parameter, readOnly: 'yes' }],
    [{ ...parameter, value: { kind: 'real', value: 'twenty' } }],
  ]) {
    assert.throws(
      () => parseCadStatus({
        ...baseStatus,
        blockAttributes: {
          blocks: REPORT.blocks,
          selectedInsert: { ...REPORT.selectedInsert, dynamicParameters },
        },
      }),
      /CAD_STATUS_INVALID/,
    );
  }
});
export { NO_FLAGS, PRODUCT, REPORT, baseStatus, definition, en, zh };
