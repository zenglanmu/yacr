// Entity Info data hook split (round 194).
//
// The panel keeps the module-owned layers store factory, the `useId` base id,
// the empty-state branches, the JSX and the Properties action. The six state
// slots, four refs, six effects, layer-store subscription, tag/attribute write
// queues, settlement, identity reset, derived rows and tab roving keyboard live
// in `useEntityInfoData.ts`. This suite pins the hook exports, the panel import
// and single call, the exact import sets, the no-cycle rule, state and effect
// ownership, effect registration and dependency order, the write/focus
// ordering, the rendered DOM wiring, the line budget and the catalog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, CONTROLLER_KEYS, CONTROLS, FIELDS, HOOK, PANEL, between, count, hookReturn, importSet, physicalLines, withoutComments } from "./named-module-imported-called.ts";

test('the derived rows move to the hook and the panel keeps the rendered wiring', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);

  const derived = between(
    hook,
    '  const rows = selection?.rows ?? [];',
    '  const scheduleTagWrite = async',
    'derived rows',
  );
  const derivedOrder = [
    'const rows = selection?.rows ?? [];',
    'const fields = entityInfoFields(rows);',
    'const attributes = entityInfoAttributes(t, rows);',
    'const preview = entityInfoPreview(rows);',
    'const summary = selection === null || selection === undefined',
    'const subject = summary.subject',
    "t(summary.count > 1 ? 'concept.entity_info.subject_entities' : 'concept.entity_info.subject_entity');",
    "const summaryText = t('concept.entity_info.summary', {",
    'count: t(\'concept.entity_info.count\', { count: summary.count }),',
    'const hasRows = rows.length > 0;',
    'const tag = entityInfoTagField(rows, layersState);',
  ];
  let previous = -1;
  for (const needle of derivedOrder) {
    const at = derived.indexOf(needle);
    assert.ok(at > previous, `derived order: ${needle}`);
    previous = at;
  }

  // The panel keeps the summary, tabs, preview, fields, attributes, empty
  // branches and Properties action as a direct render of the hook state.
  for (const needle of [
    '  ENTITY_INFO_TABS,\n  entityInfoTabLabelKey,',
    'className="concept-entityinfo__summary">{summaryText}',
    'role="tablist"',
    'ENTITY_INFO_TABS.map',
    't(entityInfoTabLabelKey(entry))',
    'preview.kind === \'color\'',
    'preview.color ?? undefined',
    'fields.map(field => (',
    "field.id === 'tag'",
    '<EntityInfoTagField',
    '<EntityInfoFieldValue key={field.id} field={field} />',
    '<EntityInfoToggles />',
    'attributes.length > 0 ? (',
    '<EntityInfoAttributes',
    'if (documentLabel === null) {',
    "if (!selection || selection.empty) {",
    'concept.entity_info.no_document',
    'concept.entity_info.empty',
    'concept.entity_info.no_rows',
    'concept.entity_info.controls_empty',
    "shell.runAction('properties')",
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.ok(!panel.includes('const fields ='), 'the panel does not derive fields');
  assert.ok(!panel.includes('const attributes ='), 'the panel does not derive attributes');
  assert.ok(!panel.includes('const preview ='), 'the panel does not derive the preview');
  assert.ok(!panel.includes('const summaryText ='), 'the panel does not derive the summary');
  assert.ok(!panel.includes('const tag ='), 'the panel does not resolve the tag');
  assert.ok(!panel.includes('const scheduleTagWrite ='), 'the panel does not queue the tag');
  assert.ok(!panel.includes('const submitAttribute ='), 'the panel does not queue attributes');
  assert.ok(!panel.includes('const onTabKeyDown ='), 'the panel does not own the tab keyboard');

  // Every literal copy key stays in the shared catalog pair and the hook adds
  // no new user-facing wording outside the Entity Info namespace.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [panel, hook]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  for (const key of keys) {
    assert.ok(key.startsWith('concept.entity_info.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  assert.ok(keys.has('concept.entity_info.summary'), 'the hook keeps the summary key');
  assert.ok(keys.has('concept.entity_info.count'), 'the hook keeps the count key');
  assert.ok(hook.includes("'concept.entity_info.subject_entity'"), 'the hook keeps the single subject key');
  assert.ok(hook.includes("'concept.entity_info.subject_entities'"), 'the hook keeps the multi subject key');
  for (const key of [
    'concept.entity_info.subject_entity',
    'concept.entity_info.subject_entities',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const fields = await readModule(FIELDS);
  const controls = await readModule(CONTROLS);

  const panelLines = physicalLines(panel);
  const hookLines = physicalLines(hook);
  assert.ok(panelLines >= 160 && panelLines <= 340, `EntityInfoPanel.tsx is ${panelLines} lines`);
  assert.ok(hookLines >= 300 && hookLines <= 500, `useEntityInfoData.ts is ${hookLines} lines`);
  assert.ok(panelLines < 1000, 'panel under the code-file ceiling');
  assert.ok(hookLines < 1000, 'hook under the code-file ceiling');
  assert.ok(physicalLines(fields) <= 1000, 'fields under the code-file ceiling');
  assert.ok(physicalLines(controls) <= 1000, 'controls under the code-file ceiling');

  for (const [name, source] of [
    ['EntityInfoPanel.tsx', panel],
    ['useEntityInfoData.ts', hook],
    ['EntityInfoFields.tsx', fields],
    ['EntityInfoControls.tsx', controls],
  ] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // No new stylesheet, storage key, command or IPC in the hook.
  assert.ok(!hook.includes('.css'), 'the hook adds no stylesheet');
  for (const forbidden of ['localStorage', 'sessionStorage', 'cad_set_', 'cad_command', 'invoke']) {
    assert.ok(!withoutComments(hook).includes(forbidden), `hook adds no ${forbidden}`);
  }
});
