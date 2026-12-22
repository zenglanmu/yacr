// DesignCenter non-block Insert contract (`LAYER`, `LINETYPE`, `STYLE`).
//
// Pins the command construction and category/kind mapping, the grammar that
// keeps any kind token for the host, the panel + section wiring for selecting
// and inserting a definition, the disabled dimension-style action, and the
// bilingual catalog keys. Dimension styles stay unsupported and non-block
// Redefine is never offered.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  designCenterContentHasDefinition,
  designCenterDefinitionKind,
  designCenterInsertCommand,
  designCenterInsertDefinitionCommand,
  designCenterRedefineCommand,
} from '../src/tools/design-center.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

test('designCenterDefinitionKind maps layer/linetype/text-style categories and rejects the rest', () => {
  for (const value of ['LAYER', 'layer', ' layers ', 'Layer']) {
    assert.equal(designCenterDefinitionKind(value), 'LAYER', value);
  }
  for (const value of ['LINETYPE', 'linetype', 'Linetypes']) {
    assert.equal(designCenterDefinitionKind(value), 'LINETYPE', value);
  }
  for (const value of ['STYLE', 'style', 'TextStyle', 'TEXT_STYLE', 'textStyles', 'text style']) {
    assert.equal(designCenterDefinitionKind(value), 'STYLE', value);
  }
  for (const value of ['BLOCK', 'blocks', 'DIMSTYLE', 'dimStyles', 'dim style', '', '   ', 'MISSING']) {
    assert.equal(designCenterDefinitionKind(value), null, JSON.stringify(value));
  }
});

test('designCenterInsertDefinitionCommand quotes the path/name and normalises the kind', () => {
  assert.equal(
    designCenterInsertDefinitionCommand('/work/My Drawings/plan.dwg', 'layer', 'WALLS'),
    'ADCINSERT "/work/My Drawings/plan.dwg" LAYER "WALLS"',
  );
  assert.equal(
    designCenterInsertDefinitionCommand('/work/plan.dwg', 'LINETYPE', 'DASHED LINE'),
    'ADCINSERT "/work/plan.dwg" LINETYPE "DASHED LINE"',
  );
  assert.equal(
    designCenterInsertDefinitionCommand('/work/plan.dwg', 'textstyle', 'NOTE STYLE'),
    'ADCINSERT "/work/plan.dwg" STYLE "NOTE STYLE"',
  );
  // The block helper stays byte-for-byte compatible.
  assert.equal(
    designCenterInsertCommand('/work/plan.dwg', 'TITLE'),
    'ADCINSERT "/work/plan.dwg" BLOCK "TITLE"',
  );
  assert.equal(
    designCenterRedefineCommand('/work/plan.dwg', 'TITLE'),
    'ADCINSERT "/work/plan.dwg" BLOCK "TITLE" REDEFINE',
  );
  for (const [path, kind, name] of [
    ['/work/plan.dwg', 'DIMSTYLE', 'Standard'],
    ['/work/plan.dwg', 'BLOCK', 'TITLE'],
    ['/work/plan.dwg', '', 'WALLS'],
    ['/work/plan.dwg', 'LAYER', 'BAD"NAME'],
    ['/work/plan.dwg', 'LAYER', 'bad\nname'],
    ['/work/plan.dwg', 'LAYER', 'bad\u0000name'],
    ['', 'LAYER', 'WALLS'],
    ['   ', 'LAYER', 'WALLS'],
    ['/work/plan.dwg', 'LAYER', ''],
    ['/work/plan.dwg', 'LAYER', '  '],
  ]) {
    assert.equal(
      designCenterInsertDefinitionCommand(path, kind, name),
      null,
      `${JSON.stringify(path)} / ${kind} / ${JSON.stringify(name)}`,
    );
  }
});

test('the ADCINSERT grammar keeps definition kinds and accepts trailing REDEFINE for host refusal', () => {
  const parse = ARGUMENT_COMMANDS.ADCINSERT.parse;
  assert.ok(parse('/work/plan.dwg LAYER WALLS'));
  assert.ok(parse('/work/plan.dwg LINETYPE "DASHED LINE"'));
  assert.ok(parse('/work/plan.dwg STYLE NOTES'));
  assert.ok(parse('/work/plan.dwg TEXTSTYLE NOTES'));
  assert.ok(parse('/work/plan.dwg STYLE NOTES REDEFINE'), 'host refuses non-block REDEFINE');
  assert.equal(parse('/work/plan.dwg DIMSTYLE Standard'), true, 'kind semantics stay on the host');
  assert.equal(parse('/work/plan.dwg LAYER'), false);
  assert.equal(parse('/work/plan.dwg LAYER WALLS EXTRA'), false);
  assert.equal(parse('/work/plan.dwg LAYER ""'), false);
  assert.equal(parse('/work/plan.dwg LAYER "bad\nname"'), false);
});

test('designCenterContentHasDefinition follows the selected category and exact name', () => {
  const content = {
    readOnly: true,
    path: '/work/plan.dwg',
    format: 'dwg',
    blocks: [{ name: 'TITLE', memberCount: 1 }],
    layers: [{ name: 'WALLS' }],
    linetypes: [{ name: 'DASHED' }],
    textStyles: [{ name: 'NOTES' }],
    dimStyles: [{ name: 'Standard' }],
    counts: { blocks: 1, layers: 1, linetypes: 1, textStyles: 1, dimStyles: 1 },
    truncated: false,
  } as unknown as Parameters<typeof designCenterContentHasDefinition>[0];
  assert.equal(designCenterContentHasDefinition(content, { kind: 'LAYER', name: 'WALLS' }), true);
  assert.equal(designCenterContentHasDefinition(content, { kind: 'LINETYPE', name: 'DASHED' }), true);
  assert.equal(designCenterContentHasDefinition(content, { kind: 'STYLE', name: 'NOTES' }), true);
  assert.equal(designCenterContentHasDefinition(content, { kind: 'LAYER', name: 'NOTES' }), false);
  assert.equal(designCenterContentHasDefinition(content, { kind: 'LAYER', name: 'MISSING' }), false);
});

test('the panel wires non-block selection and Insert through the one command funnel', async () => {
  const panel = await readModule('components/DesignCenterPanel.tsx');
  const definitions = await readModule('components/DesignCenterDefinitionSections.tsx');
  const model = await readModule('tools/design-center.ts');

  // Real command construction and selection state.
  assert.ok(model.includes('ADCINSERT "${cleanPath}" ${cleanKind} "${cleanName}"'));
  assert.ok(panel.includes('designCenterInsertDefinitionCommand'));
  assert.ok(panel.includes('designCenterContentHasDefinition(answer, previous)'));
  assert.ok(panel.includes('selectedDefinition'));
  assert.ok(panel.includes('setSelectedDefinition({ kind, name })'));
  assert.ok(panel.includes('hasInsertSelection'));
  assert.ok(panel.includes('insertDefinition('));
  assert.ok(panel.includes('submitInsertLine(sourcePath, line, \'definition\')'));
  assert.ok(panel.includes('DesignCenterDefinitionSections'));
  assert.ok(panel.includes('onSelect={selectDefinition}'));
  assert.ok(panel.includes('onInsert={(kind, name) => {'));
  assert.ok(panel.includes("insertTarget === 'definition'"));
  assert.ok(panel.includes('design_center.insert.inserting_definition'));
  assert.ok(panel.includes('design_center.insert.failed_definition'));
  assert.ok(panel.includes('design_center.insert.select_item'));
  assert.ok(panel.includes('design_center.insert.select_block'));
  assert.ok(panel.includes('design_center.insert.failed'));
  assert.ok(panel.includes('data-testid="design-center-insert-error"'));
  assert.ok(panel.includes('<pre className="design-center__reason">{insertError}</pre>'));
  assert.ok(panel.includes('setInsertError(current)'), 'host refusal words shown unchanged');
  assert.ok(panel.includes('shell.submitCommand(line)'), 'one command funnel');
  assert.ok(panel.includes('inspectContent(sourcePath, true)'), 'success refreshes content');
  assert.equal(panel.includes('cad_command'), false);
  assert.equal(panel.includes('AutoCAD'), false);
  assert.equal(panel.includes('2024'), false);
  assert.equal(CJK.test(panel), false, 'no hardcoded CJK in the panel');

  // Selectable rows + row Insert for the three supported non-block categories.
  assert.ok(definitions.includes('designCenterInsertDefinitionCommand(content.path, kind, name)'));
  assert.ok(definitions.includes('onSelect(kind, name)'));
  assert.ok(definitions.includes('aria-pressed={isSelected}'));
  assert.ok(definitions.includes('insertButton(LAYER_KIND, layer.name)'));
  assert.ok(definitions.includes('insertButton(LINETYPE_KIND, linetype.name)'));
  assert.ok(definitions.includes('insertButton(STYLE_KIND, style.name)'));
  assert.ok(definitions.includes('nameButton(LAYER_KIND, layer.name)'));
  assert.ok(definitions.includes('nameButton(LINETYPE_KIND, linetype.name)'));
  assert.ok(definitions.includes('nameButton(STYLE_KIND, style.name)'));
  assert.ok(definitions.includes('disabled={!canInsert}'));
  assert.ok(definitions.includes('data-action="insert"'));
  assert.ok(definitions.includes('busy || !canCommand(line)'));
  assert.ok(definitions.includes('design_center.insert.disabled'));
  assert.ok(definitions.includes('design_center.insert.definition_action'));
  assert.ok(definitions.includes('design_center.insert.invalid_definition_name'));

  // Dimension styles stay disabled with a short neutral reason and no row Insert.
  assert.ok(definitions.includes('data-unsupported="true"'));
  assert.ok(definitions.includes('design_center.insert.unsupported_category'));
  assert.equal(
    definitions.includes('insertButton(LAYER_KIND, style.name)'),
    false,
    'dim styles are not wired to an insert command',
  );

  // The section component never calls the host or fabricates success.
  assert.equal(definitions.includes('shell.submitCommand'), false);
  assert.equal(definitions.includes('invoke('), false);
  assert.equal(definitions.includes('redefineBlock'), false);
  assert.equal(/succeeded|已插入|inserted successfully/.test(definitions), false);
  assert.equal(definitions.includes('AutoCAD'), false);
  assert.equal(definitions.includes('2024'), false);
  assert.equal(CJK.test(definitions), false, 'no hardcoded CJK in the sections');
  assert.equal(
    /not modelled|not modeled|this build|reference implementation|未建模|本构建|本版本/.test(panel + definitions),
    false,
    'no development-in-progress copy in the UI',
  );
});

test('the non-block insert catalog keys exist in both languages with matching placeholders and no product copy', () => {
  const keys = [
    'design_center.insert.definition_action',
    'design_center.insert.disabled',
    'design_center.insert.failed_definition',
    'design_center.insert.inserting_definition',
    'design_center.insert.invalid_definition_name',
    'design_center.insert.none',
    'design_center.insert.select_item',
    'design_center.insert.unsupported_category',
  ];
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    for (const [locale, text] of [['zh-CN', zh[key]], ['en', en[key]]]) {
      assert.equal(/AutoCAD/i.test(text), false, `${locale} ${key} must not name the reference product`);
      assert.equal(/2024/.test(text), false, `${locale} ${key} must not name a release year`);
      assert.equal(
        /not modelled|not modeled|this build|reference implementation|未建模|本构建|本版本/.test(text),
        false,
        `${locale} ${key} stays user-facing`,
      );
    }
  }
});
