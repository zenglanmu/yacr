// Entity Info panel: the pure row projection (official Tag/Instance/Definition/
// Type mapping, mixed/blank states, other real rows, preview colour, tab
// keyboard order), the source structure that renders it, the measured
// stylesheet metrics and the bilingual copy. Node tests have no DOM, so the
// component assertions are structural scans of the source text.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  ENTITY_INFO_FIELD_SPECS,
  ENTITY_INFO_TABS,
  entityInfoAttributes,
  entityInfoFieldTitleKey,
  entityInfoFields,
  entityInfoPreview,
  entityInfoSummary,
  entityInfoTabForKey,
  entityInfoTabLabelKey,
  parseEntityColor,
} from '../src/domains/concept/entity-info.ts';
import { createTranslator } from '../src/i18n.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'en');

const row = (key, value, extra = {}) => ({
  key,
  value,
  group: 'entity',
  mixed: value === null,
  editable: false,
  kind: 'text',
  options: [],
  ...extra,
});

test('the official fields map real host rows onto Tag, Instance, Definition and Type', () => {
  assert.deepEqual(
    ENTITY_INFO_FIELD_SPECS.map(spec => [spec.id, spec.rowKey, spec.labelKey]),
    [
      ['tag', 'layer', 'concept.entity_info.field_tag'],
      ['instance', 'instance', 'concept.entity_info.field_instance'],
      ['definition', 'block', 'concept.entity_info.field_definition'],
      ['type', 'type', 'concept.entity_info.field_type'],
    ],
  );
  const fields = entityInfoFields([
    row('layer', 'WALLS'),
    row('instance', 'Chair 1'),
    row('block', 'Chair'),
    row('type', 'AcDbBlockReference'),
  ]);
  assert.deepEqual(
    fields.map(field => [field.id, field.state, field.value]),
    [
      ['tag', 'value', 'WALLS'],
      ['instance', 'value', 'Chair 1'],
      ['definition', 'value', 'Chair'],
      ['type', 'value', 'AcDbBlockReference'],
    ],
  );
});

test('missing, blank and mixed fields stay empty with a neutral title key', () => {
  const fields = entityInfoFields([
    row('type', null, { mixed: true }),
    row('layer', '   '),
    row('handle', '1F'),
  ]);
  const byId = Object.fromEntries(fields.map(field => [field.id, field]));
  assert.deepEqual(byId.tag, { id: 'tag', rowKey: 'layer', labelKey: 'concept.entity_info.field_tag', value: null, state: 'absent' });
  assert.deepEqual(byId.instance, { id: 'instance', rowKey: 'instance', labelKey: 'concept.entity_info.field_instance', value: null, state: 'absent' });
  assert.deepEqual(byId.definition, { id: 'definition', rowKey: 'block', labelKey: 'concept.entity_info.field_definition', value: null, state: 'absent' });
  assert.deepEqual(byId.type, { id: 'type', rowKey: 'type', labelKey: 'concept.entity_info.field_type', value: null, state: 'mixed' });
  assert.equal(entityInfoFieldTitleKey('absent'), 'concept.entity_info.unavailable');
  assert.equal(entityInfoFieldTitleKey('mixed'), 'concept.entity_info.mixed');
  assert.equal(entityInfoFieldTitleKey('value'), null);
  // No field is invented when the row set is completely empty.
  assert.ok(entityInfoFields([]).every(field => field.state === 'absent' && field.value === null));
});

test('the other-attributes list keeps real rows and labels them through the catalog', () => {
  const attributes = entityInfoAttributes(t, [
    row('layer', 'WALLS'),
    row('id', '7'),
    row('color', 'aci:1'),
    row('unknown_key', 'xyz'),
    row('Pset_WallCommon.IsExternal', 'true', { label: 'Pset_WallCommon.IsExternal' }),
    row('draw_order', '3'),
  ]);
  assert.deepEqual(attributes.map(attribute => attribute.key), [
    'id', 'color', 'unknown_key', 'Pset_WallCommon.IsExternal', 'draw_order',
  ]);
  assert.equal(attributes[0].label, en['properties.row.id']);
  assert.equal(attributes[1].label, en['properties.row.color']);
  // An unknown machine key stays raw, never a guessed label.
  assert.equal(attributes[2].label, 'unknown_key');
  // Dynamic source names are shown verbatim.
  assert.equal(attributes[3].label, 'Pset_WallCommon.IsExternal');
  assert.equal(attributes[4].label, en['properties.row.draw_order']);
  // Mixed and blank values collapse to the empty marker, never a blank box.
  const empty = entityInfoAttributes(t, [
    row('id', '   '),
    row('ext', null, { label: 'Pset_X.P', mixed: true }),
  ]);
  assert.equal(empty[0].value, null);
  assert.equal(empty[0].mixed, false);
  assert.equal(empty[1].value, null);
  assert.equal(empty[1].mixed, true);
});

test('the summary subject is the agreed type value or null', () => {
  assert.deepEqual(
    entityInfoSummary({ count: 2, empty: false, rows: [row('type', 'AcDbLine')], mixedKeys: [] }),
    { subject: 'AcDbLine', count: 2 },
  );
  assert.deepEqual(
    entityInfoSummary({ count: 2, empty: false, rows: [row('type', null, { mixed: true })], mixedKeys: ['type'] }),
    { subject: null, count: 2 },
  );
  assert.deepEqual(
    entityInfoSummary({ count: 1, empty: false, rows: [row('id', '7')], mixedKeys: [] }),
    { subject: null, count: 1 },
  );
});

test('the Info and Controls tabs expose labels and roving keyboard order', () => {
  assert.deepEqual([...ENTITY_INFO_TABS], ['info', 'controls']);
  assert.equal(entityInfoTabLabelKey('info'), 'concept.entity_info.tab_info');
  assert.equal(entityInfoTabLabelKey('controls'), 'concept.entity_info.tab_controls');
  assert.equal(entityInfoTabForKey('info', 'ArrowRight'), 'controls');
  assert.equal(entityInfoTabForKey('controls', 'ArrowRight'), 'info');
  assert.equal(entityInfoTabForKey('info', 'ArrowLeft'), 'controls');
  assert.equal(entityInfoTabForKey('controls', 'ArrowLeft'), 'info');
  assert.equal(entityInfoTabForKey('controls', 'Home'), 'info');
  assert.equal(entityInfoTabForKey('info', 'End'), 'controls');
  assert.equal(entityInfoTabForKey('info', 'ArrowDown'), 'controls');
  assert.equal(entityInfoTabForKey('controls', 'ArrowUp'), 'info');
  assert.equal(entityInfoTabForKey('info', 'Enter'), null);
  assert.equal(entityInfoTabForKey('info', 'a'), null);
});

test('the preview shows a swatch only for an explicit colour value', () => {
  assert.equal(parseEntityColor('#FF00AA'), '#ff00aa');
  assert.equal(parseEntityColor(' #ff00aa '), '#ff00aa');
  assert.equal(parseEntityColor('aci:1'), '#ff0000');
  assert.equal(parseEntityColor('aci:8'), '#808080');
  assert.equal(parseEntityColor('aci:7'), null);
  assert.equal(parseEntityColor('aci:999'), null);
  assert.equal(parseEntityColor('ByLayer'), null);
  assert.equal(parseEntityColor('ByBlock'), null);
  assert.equal(parseEntityColor(null), null);
  assert.deepEqual(entityInfoPreview([row('color', 'aci:1')]), { kind: 'color', color: '#ff0000' });
  assert.deepEqual(entityInfoPreview([row('color', 'ByLayer')]), { kind: 'neutral', color: null });
  assert.deepEqual(entityInfoPreview([row('color', null, { mixed: true })]), { kind: 'neutral', color: null });
  assert.deepEqual(entityInfoPreview([]), { kind: 'neutral', color: null });
});

test('the Entity Info panel renders the official structure and honest states', async () => {
  const source = await readModule('domains/concept/EntityInfoPanel.tsx');
  const hook = await readModule('domains/concept/useEntityInfoData.ts');
  const fields = await readModule('domains/concept/EntityInfoFields.tsx');
  const controls = await readModule('domains/concept/EntityInfoControls.tsx');
  const tray = await readModule('domains/ui/tray-bodies.tsx');
  // The shared Body dispatcher still reaches a thin EntityInfoBody wrapper.
  assert.match(tray, /import \{ EntityInfoPanel \} from '\.\.\/concept\/EntityInfoPanel\.tsx'/);
  assert.match(tray, /export function EntityInfoBody\(\) \{\s*return <EntityInfoPanel \/>;\s*\}/);
  assert.doesNotMatch(tray, /selection\.rows\.slice\(0, 10\)/);
  assert.doesNotMatch(tray, /propertyRowLabel\(/);
  // Summary, tablist/tab/tabpanel wiring, preview, fields, other list, open action.
  assert.match(source, /className="concept-entityinfo__summary"/);
  assert.match(source, /role="tablist"/);
  assert.match(source, /role="tab"/);
  assert.match(source, /role="tabpanel"/);
  assert.match(source, /aria-selected=\{selected\}/);
  assert.match(source, /aria-controls=\{`\$\{baseId\}-panel-\$\{entry\}`\}/);
  assert.match(source, /ENTITY_INFO_TABS\.map/);
  assert.match(source, /t\(entityInfoTabLabelKey\(entry\)\)/);
  assert.match(source, /onKeyDown=\{onTabKeyDown\}/);
  assert.match(hook, /entityInfoTabForKey\(tab, event\.key\)/);
  assert.match(source, /className="concept-entityinfo__preview"/);
  assert.match(source, /concept-entityinfo__swatch/);
  assert.match(hook, /const rows = selection\?\.rows \?\? \[\];/);
  assert.match(hook, /entityInfoPreview\(rows\)/);
  assert.match(hook, /entityInfoFields\(rows\)/);
  assert.match(hook, /entityInfoAttributes\(t, rows\)/);
  assert.match(controls, /className="concept-entityinfo__list"/);
  assert.match(hook, /const hasRows = rows\.length > 0;/);
  // The extracted display modules are mounted by the panel.
  assert.match(source, /<EntityInfoTagField\b/);
  assert.match(source, /<EntityInfoFieldValue\b/);
  assert.match(source, /<EntityInfoToggles\b/);
  assert.match(source, /<EntityInfoAttributes\b/);
  // Real document / selection / row-set states.
  assert.match(hook, /shell\.status\?\.documentLabel/);
  assert.match(source, /concept\.entity_info\.no_document/);
  assert.match(source, /!selection \|\| selection\.empty/);
  assert.match(source, /concept\.entity_info\.empty/);
  assert.match(source, /concept\.entity_info\.no_rows/);
  assert.match(source, /concept\.entity_info\.controls_empty/);
  // The Tag field is the real editor; the other official fields stay display-only
  // disabled inputs and the toggles stay disabled with a neutral title.
  assert.match(source, /field\.id === 'tag'/);
  assert.match(hook, /entityInfoTagField\(rows, layersState\)/);
  assert.match(fields, /readOnly[\s\S]*disabled[\s\S]*aria-disabled="true"[\s\S]*title=\{title\}/);
  assert.match(fields, /className="concept-entityinfo__toggle"[\s\S]*disabled[\s\S]*aria-disabled="true"/);
  assert.match(fields, /TOGGLE_ICONS\.map/);
  assert.match(fields, /t\('concept\.entity_info\.control_unavailable'\)/);
  // The Properties action stays available alongside the Tag edit; no new IPC is added.
  assert.match(source, /shell\.runAction\('properties'\)/);
  assert.doesNotMatch(source, /invoke\(/);
  assert.doesNotMatch(hook, /invoke\(/);
  assert.doesNotMatch(fields, /invoke\(/);
  assert.doesNotMatch(controls, /invoke\(/);
  // No hardcoded copy or reference-brand/development wording in the component.
  for (const [name, module] of [['panel', source], ['hook', hook], ['fields', fields], ['controls', controls]] as const) {
    assert.doesNotMatch(module, /[\u4e00-\u9fff]/, `${name}: no hardcoded copy`);
    assert.doesNotMatch(module, /SketchUp|Trimble|2026|2027|not implemented|pending|ADR|stub/i, name);
  }
});

test('the Entity Info stylesheet keeps the measured reference metrics and colours', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-entity-info.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-entity-info.css');
  const source = await readModule('domains/concept/EntityInfoPanel.tsx');
  assert.match(source, /import '\.\/concept-entity-info\.css'/);
  // Base rules use theme tokens so the body also works in the mechanical tray.
  const base = css.indexOf('.concept-entityinfo {');
  assert.notEqual(base, -1, 'missing base .concept-entityinfo rule');
  const baseRule = css.slice(base, css.indexOf('}', base));
  assert.ok(baseRule.includes(`gap: ${fixture.panel.gap}px;`));
  assert.ok(baseRule.includes(`font-size: ${fixture.panel.fontSize}px;`));
  const rule = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.notEqual(start, -1, `missing rule ${selector}`);
    return css.slice(start, css.indexOf('}', start));
  };
  const scope = '.concept-tray--default .concept-tray__body ';
  const panel = rule(`${scope}.concept-entityinfo`);
  assert.ok(panel.includes(`color: ${fixture.panel.textColor};`));
  assert.ok(panel.includes(`font-size: ${fixture.panel.fontSize}px;`));
  const summary = rule(`${scope}.concept-entityinfo__summary`);
  assert.ok(summary.includes(`border-bottom-color: ${fixture.panel.separator};`));
  assert.ok(summary.includes(`font-size: ${fixture.panel.summaryFontSize}px;`));
  assert.ok(summary.includes(`font-weight: ${fixture.panel.summaryWeight};`));
  assert.ok(summary.includes(`color: ${fixture.panel.textColor};`));
  const tabs = rule(`${scope}.concept-entityinfo__tabs`);
  assert.ok(tabs.includes(`border-bottom-color: ${fixture.tabs.divider};`));
  const tab = rule(`${scope}.concept-entityinfo__tab`);
  assert.ok(tab.includes(`min-height: ${fixture.tabs.minHeight}px;`));
  assert.ok(tab.includes(`color: ${fixture.tabs.inactiveColor};`));
  const activeTab = rule(`${scope}.concept-entityinfo__tab[aria-selected='true']`);
  assert.ok(activeTab.includes(`color: ${fixture.tabs.activeColor};`));
  const underline = rule(`${scope}.concept-entityinfo__tab[aria-selected='true']::after`);
  assert.ok(underline.includes(`height: ${fixture.tabs.underlineWidth}px;`));
  assert.ok(underline.includes(`background: ${fixture.tabs.underline};`));
  const preview = rule(`${scope}.concept-entityinfo__preview`);
  assert.ok(preview.includes(`flex-basis: ${fixture.preview.size}px;`));
  assert.ok(preview.includes(`width: ${fixture.preview.size}px;`));
  assert.ok(preview.includes(`min-height: ${fixture.preview.size}px;`));
  assert.ok(preview.includes(`border-color: ${fixture.preview.border};`));
  assert.ok(preview.includes(`background: ${fixture.preview.background};`));
  const label = rule(`${scope}.concept-entityinfo__label`);
  assert.ok(label.includes(`flex-basis: ${fixture.field.labelWidth}px;`));
  const field = rule(`${scope}.concept-entityinfo__field`);
  assert.ok(field.includes(`height: ${fixture.field.minHeight}px;`));
  assert.ok(field.includes(`min-height: ${fixture.field.minHeight}px;`));
  assert.ok(field.includes(`border-color: ${fixture.field.border};`));
  assert.ok(field.includes(`background: ${fixture.field.background};`));
  assert.ok(field.includes(`color: ${fixture.field.color};`));
  assert.ok(field.includes(`border-radius: ${fixture.field.radius}px;`));
  const emptyField = rule(`${scope}.concept-entityinfo__field.is-empty:disabled`);
  assert.ok(emptyField.includes(`background: ${fixture.field.emptyBackground};`));
  assert.ok(emptyField.includes(`color: ${fixture.field.emptyColor};`));
  const list = rule(`${scope}.concept-entityinfo__list`);
  assert.ok(list.includes(`max-height: ${fixture.list.maxHeight}px;`));
  const value = rule(`${scope}.concept-entityinfo__value`);
  assert.ok(value.includes(`border-color: ${fixture.list.valueBorder};`));
  assert.ok(value.includes(`background: ${fixture.list.valueBackground};`));
  assert.ok(value.includes(`color: ${fixture.list.valueColor};`));
  // The base row rule carries the same gap for the non-default tray.
  const baseRow = rule('.concept-entityinfo__row');
  assert.ok(baseRow.includes(`gap: ${fixture.field.gap}px;`));
  // No copied reference image and no brand or development wording in the sheet.
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble|2026|2027/i);
  assert.doesNotMatch(css, /[\u4e00-\u9fff]/);
});

test('the Entity Info copy is bilingual, brand-free and user-facing', () => {
  const keys = Object.keys(en).filter(key => key.startsWith('concept.entity_info.'));
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.entity_info.'));
  assert.deepEqual(keys.sort(), zhKeys.sort());
  const required = [
    'empty', 'count', 'open', 'tab_info', 'tab_controls', 'tabs_label',
    'subject_entity', 'subject_entities', 'summary', 'field_tag', 'field_instance',
    'field_definition', 'field_toggles', 'field_type', 'more_attributes', 'mixed',
    'unavailable', 'control_unavailable', 'controls_empty', 'no_rows', 'no_document', 'preview',
  ];
  for (const suffix of required) {
    const key = `concept.entity_info.${suffix}`;
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
  }
  const banned = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b|宿主|\bhost\b/i;
  for (const key of keys) {
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], banned, `en ${key}`);
  }
  const placeholder = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of ['concept.entity_info.summary', 'concept.entity_info.count']) {
    const enNames = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    const zhNames = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(enNames, zhNames, `placeholders differ for ${key}`);
  }
  assert.deepEqual(
    [...en['concept.entity_info.summary'].matchAll(placeholder)].map(match => match[1]).sort(),
    ['count', 'subject'],
  );
  assert.equal(en['concept.entity_info.tab_info'], 'Info');
  assert.equal(en['concept.entity_info.tab_controls'], 'Controls');
  assert.equal(en['concept.entity_info.field_tag'], 'Tag');
  assert.equal(en['concept.entity_info.field_instance'], 'Instance');
  assert.equal(en['concept.entity_info.field_definition'], 'Definition');
  assert.equal(en['concept.entity_info.field_type'], 'Type');
  assert.equal(zh['concept.entity_info.tab_info'], '信息');
  assert.equal(zh['concept.entity_info.tab_controls'], '控件');
});
