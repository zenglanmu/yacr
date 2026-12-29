// Split out of `concept-entity-info-data-hook.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';


const PANEL = 'domains/concept/EntityInfoPanel.tsx';
const HOOK = 'domains/concept/useEntityInfoData.ts';
const FIELDS = 'domains/concept/EntityInfoFields.tsx';
const CONTROLS = 'domains/concept/EntityInfoControls.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

const CONTROLLER_KEYS = [
  'tab',
  'setTab',
  'tabRefs',
  'documentLabel',
  'selection',
  'fields',
  'attributes',
  'preview',
  'summaryText',
  'hasRows',
  'tag',
  'tagWrite',
  'tagFailure',
  'attrWrite',
  'attrFailure',
  'drafts',
  'scheduleTagWrite',
  'submitAttribute',
  'changeDraft',
  'commitAttributeOnBlur',
  'resetDraft',
  'onTabKeyDown',
] as const;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function count(source: string, pattern: RegExp): number {
  return (source.match(pattern) ?? []).length;
}

function withoutComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function between(source: string, start: string, end: string, label: string): string {
  const from = source.indexOf(start);
  const to = source.indexOf(end, from + start.length);
  assert.ok(from >= 0 && to > from, label);
  return source.slice(from, to);
}

function hookReturn(hook: string): string {
  const start = hook.indexOf('  return {\n');
  assert.ok(start >= 0, 'the data hook returns its controller');
  return hook.slice(start);
}

test('the data hook is a named module imported and called once by the panel', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);

  assert.match(hook, /export function useEntityInfoData\(/);
  assert.ok(hook.includes('export interface EntityInfoDataOptions {'));
  assert.ok(hook.includes('export interface EntityInfoDataController {'));
  assert.ok(hook.includes('readonly t: Translator;'));
  assert.ok(hook.includes('readonly shell: ShellValue;'));
  assert.ok(hook.includes('readonly store: LayersStore;'));

  // The public entries and the tray-body chain stay unchanged.
  assert.match(panel, /export function EntityInfoPanel\(\)/);
  assert.match(panel, /export function entityInfoLayersStore\(\): LayersStore/);
  const tray = await readModule('domains/ui/tray-bodies.tsx');
  assert.match(tray, /import \{ EntityInfoPanel \} from '\.\.\/concept\/EntityInfoPanel\.tsx';/);
  assert.match(tray, /<EntityInfoPanel \/>/);

  assert.ok(panel.includes("import { useEntityInfoData } from './useEntityInfoData.ts';"));
  assert.equal(panel.split('useEntityInfoData(').length - 1, 1, 'the panel calls the hook once');
  assert.ok(!panel.includes('export function useEntityInfoData('), 'hook not redefined in the panel');
  const binding = between(
    panel,
    '  const {\n',
    '  } = useEntityInfoData({ t, shell, store });',
    'the panel destructures the controller',
  );
  for (const key of CONTROLLER_KEYS) {
    assert.ok(binding.includes(`    ${key},\n`), `panel binds ${key}`);
  }
  const returned = hookReturn(hook);
  for (const key of CONTROLLER_KEYS) {
    assert.ok(returned.includes(`    ${key},\n`), `hook returns ${key}`);
  }
  assert.ok(!returned.includes('store,'), 'the store is owned by the panel module');
  assert.ok(!returned.includes('setTagWrite,'), 'the tag setter stays internal');
  assert.ok(!returned.includes('setAttrWrite,'), 'the attribute setter stays internal');
  assert.ok(!returned.includes('clearDraft,'), 'the draft helper stays internal');
});

test('the data hook imports only shared helpers, React and the store/shell types', async () => {
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);

  assert.deepEqual(importSet(hook), [
    '../../cad/selection-wire.ts',
    '../../context.ts',
    '../../i18n.ts',
    '../../layers/layers.ts',
    './entity-info-attributes.ts',
    './entity-info.ts',
    'react',
  ]);
  assert.deepEqual(importSet(panel), [
    '../../context.ts',
    '../../host/invoke.ts',
    '../../icons.tsx',
    '../../layers/layers.ts',
    './EntityInfoControls.tsx',
    './EntityInfoFields.tsx',
    './entity-info.ts',
    './useEntityInfoData.ts',
    'react',
  ]);

  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import { useEffect, useRef, useState, useSyncExternalStore } from 'react';",
    "import type { CadSelection } from '../../cad/selection-wire.ts';",
    "import type { ShellValue } from '../../context.ts';",
    "import type { Translator } from '../../i18n.ts';",
    "import type { LayersStore } from '../../layers/layers.ts';",
    '  ENTITY_INFO_TAG_CONFIRM_MS,',
    '  ENTITY_INFO_ATTR_CONFIRM_MS,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect import');

  const code = withoutComments(hook);
  for (const forbidden of [
    './EntityInfoPanel.tsx',
    './EntityInfoFields.tsx',
    './EntityInfoControls.tsx',
    '.css',
    'entityInfoLayersStore',
    'createLayersStore',
    'invoke(',
    'cad_set_selected_property',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'addEventListener',
    'window.',
    'document.',
    'createPortal',
  ]) {
    assert.ok(!code.includes(forbidden), `data hook must not contain ${forbidden}`);
  }

  // The panel no longer carries the moved projections, settlement or writes.
  const panelCode = withoutComments(panel);
  for (const forbidden of [
    'entityInfoFields(',
    'entityInfoAttributes(',
    'entityInfoPreview(',
    'entityInfoSummary(',
    'entityInfoTagField(',
    'entityInfoTagSettlement(',
    'entityInfoAttributeCommit(',
    'entityInfoAttributeField(',
    'entityInfoAttributeSettlement(',
    'ENTITY_INFO_TAG_CONFIRM_MS',
    'ENTITY_INFO_ATTR_CONFIRM_MS',
    'applySelectedProperty(',
    'setTimeout(',
    'documentLabel = shell.status?.documentLabel',
  ]) {
    assert.ok(!panelCode.includes(forbidden), `panel must not keep ${forbidden}`);
  }
  assert.ok(panel.includes("import './concept-entity-info.css';"), 'the panel keeps the stylesheet');
});

test('the panel imports the hook and no module imports the hook back', async () => {
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const code = withoutComments(hook);

  for (const forbidden of [
    './EntityInfoPanel.tsx',
    './EntityInfoFields.tsx',
    './EntityInfoControls.tsx',
    './entity-info.ts',
    './entity-info-attributes.ts',
  ]) {
    if (forbidden === './entity-info.ts' || forbidden === './entity-info-attributes.ts') {
      assert.ok(code.includes(forbidden), `hook imports ${forbidden}`);
    } else {
      assert.ok(!code.includes(forbidden), `hook must not import ${forbidden}`);
    }
  }
  for (const name of [
    'domains/concept/entity-info.ts',
    'domains/concept/entity-info-attributes.ts',
    'domains/concept/EntityInfoFields.tsx',
    'domains/concept/EntityInfoControls.tsx',
    'domains/concept/EntityInfoPanel.tsx',
    'domains/concept/concept-entity-info.css',
    'domains/ui/tray-bodies.tsx',
    'context.ts',
    'i18n.ts',
    'layers/layers.ts',
    'cad/selection-wire.ts',
    'icons.tsx',
  ]) {
    const source = await readModule(name);
    if (name === 'domains/concept/EntityInfoPanel.tsx') {
      assert.match(source, /from '\.\/useEntityInfoData\.ts'/, `${name}: imports the hook`);
    } else {
      assert.doesNotMatch(source, /useEntityInfoData/, `${name}: no cycle to the data hook`);
    }
  }
});

test('the hook owns all state, refs and effects in their original order', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const fields = await readModule(FIELDS);
  const controls = await readModule(CONTROLS);

  assert.equal(count(panel, /\buseState(?:<|\()/g), 0, 'panel renders hook state');
  assert.equal(count(panel, /\buseRef(?:<|\()/g), 0, 'panel has no refs');
  assert.equal(count(panel, /\buseEffect\(/g), 0, 'panel has no effects');
  assert.equal(count(panel, /\buseSyncExternalStore\(/g), 0, 'panel has no store read');
  assert.equal(count(panel, /\buseId\(/g), 1, 'the panel keeps the base id');

  assert.equal(count(hook, /\buseState(?:<|\()/g), 6, 'six state owners');
  assert.equal(count(hook, /\buseRef(?:<|\()/g), 4, 'four refs');
  assert.equal(count(hook, /\buseEffect\(/g), 6, 'six effects');
  assert.equal(count(hook, /\buseSyncExternalStore\(/g), 1, 'one store read');
  assert.equal(count(hook, /\buseId\(/g), 0, 'no base id in the hook');
  assert.equal(
    count(panel, /\buseState(?:<|\()/g)
      + count(hook, /\buseState(?:<|\()/g)
      + count(fields, /\buseState(?:<|\()/g)
      + count(controls, /\buseState(?:<|\()/g),
    6,
    'the split keeps exactly the six existing state components',
  );

  // State and ref declaration order matches the original panel slots.
  const declarations = hook.slice(0, hook.indexOf('  useEffect(() => {'));
  const declarationOrder = [
    "const [tab, setTab] = useState<EntityInfoTab>('info');",
    'const tabRefs = useRef<Record<EntityInfoTab, HTMLButtonElement | null>>({ info: null, controls: null });',
    'const layersState = useSyncExternalStore(store.subscribe, store.getState);',
    'const [tagWrite, setTagWrite] = useState<EntityInfoTagWrite | null>(null);',
    'const [tagFailure, setTagFailure] = useState<EntityInfoTagFailure | null>(null);',
    'const [attrWrite, setAttrWrite] = useState<EntityInfoAttributeWrite | null>(null);',
    'const [attrFailure, setAttrFailure] = useState<EntityInfoAttributeFailure | null>(null);',
    'const [drafts, setDrafts] = useState<Record<string, string>>({});',
    'const identityRef = useRef({ documentLabel, selectionKey });',
    'const tagWriteRef = useRef<EntityInfoTagWrite | null>(null);',
    'const attrWriteRef = useRef<EntityInfoAttributeWrite | null>(null);',
  ];
  let previous = -1;
  for (const needle of declarationOrder) {
    const at = declarations.indexOf(needle);
    assert.ok(at > previous, `declaration order: ${needle}`);
    previous = at;
  }
  assert.ok(hook.indexOf('function tagWriteKey(') >= 0, 'tag key helper moved');
  assert.ok(hook.indexOf('function attrWriteKey(') >= 0, 'attribute key helper moved');
  assert.ok(declarations.includes('const identityKey = `${documentLabel ?? \'\'}\\u0000${selectionKey ?? \'\'}`;'));
  assert.ok(declarations.includes('const activeTagWriteKey = tagWriteKey(tagWrite);'));
  assert.ok(declarations.includes('const activeAttrWriteKey = attrWriteKey(attrWrite);'));

  // Effect registration order: store load, tag settle, tag timer, identity
  // reset, attribute settle, attribute timer.
  const effectOrder = [
    'if (documentLabel !== null) void store.load();',
    'const settlement = entityInfoTagSettlement(',
    '}, ENTITY_INFO_TAG_CONFIRM_MS);',
    '}, [identityKey]);',
    'const settlement = entityInfoAttributeSettlement(',
    '}, ENTITY_INFO_ATTR_CONFIRM_MS);',
  ];
  let effectAt = -1;
  for (const needle of effectOrder) {
    const at = hook.indexOf(needle);
    assert.ok(at > effectAt, `effect order: ${needle}`);
    effectAt = at;
  }
  const deps = [...hook.matchAll(/\}, \[([^\]]+)\]\);/g)].map(match => match[1]);
  assert.deepEqual(deps, [
    'store, documentLabel',
    'shell.status',
    'activeTagWriteKey',
    'identityKey',
    'shell.status',
    'activeAttrWriteKey',
  ]);
  assert.equal(count(hook, /return \(\) => \{ clearTimeout\(timer\); \};/g), 2, 'both timers clean up');
  assert.match(
    hook,
    /setAttrWrite\(null\);\s*setAttrFailure\(null\);\s*setDrafts\(\{\}\);\s*\}\s*,\s*\[identityKey\]/,
    'identity change resets the attribute write and drafts',
  );
  assert.ok(hook.includes("if (settlement.kind === 'waiting') {\n      setTagWrite({ ...tagWrite, polls: tagWrite.polls + 1 });"));
  assert.ok(hook.includes("if (settlement.kind === 'confirmed') setTagFailure(null);"));
  assert.ok(hook.includes("else if (settlement.kind === 'refused') setTagFailure({ kind: 'host', reason: settlement.reason });"));
  assert.ok(hook.includes("else if (settlement.kind === 'unconfirmed') setTagFailure({ kind: 'unconfirmed', reason: null });"));
  assert.ok(hook.includes("if (settlement.kind === 'confirmed') {\n      setAttrFailure(null);"));
  assert.ok(hook.includes("} else if (settlement.kind === 'refused') {"));
  assert.ok(hook.includes("} else if (settlement.kind === 'unconfirmed') {"));
  assert.ok(hook.includes('setAttrFailure(null);\n      setDrafts({});'), 'selection change clears attribute state');
});

test('the hook keeps the exact tag and attribute write, blur and keyboard order', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);

  const schedule = between(hook, 'const scheduleTagWrite = async', 'const clearDraft =', 'tag write');
  const scheduleOrder = [
    'if (documentLabel === null || tagWrite !== null || !tag.editable) return;',
    "if (name === '' || name === tag.current) return;",
    'const started = { documentLabel, selectionKey };',
    'const errorAtStart = entityInfoTagStatusError(shell.status?.error ?? null);',
    'setTagFailure(null);',
    'setTagWrite({ target: name, documentLabel, selectionKey, errorAtStart, polls: 0 });',
    "shell.applySelectedProperty('layer', name)",
    'const identity = identityRef.current;',
    'if (result?.kind === \'accepted\') return;',
    'setTagFailure({ kind: \'host\', reason });',
  ];
  let previous = -1;
  for (const needle of scheduleOrder) {
    const at = schedule.indexOf(needle);
    assert.ok(at > previous, `tag write order: ${needle}`);
    previous = at;
  }
  assert.ok(schedule.includes("result = { kind: 'refused', code: entityInfoTagErrorReason(error) };"));
  assert.ok(schedule.includes("? result.code.trim()\n      : 'property.write_failed';"));

  const submit = between(hook, 'const submitAttribute = async', 'const commitAttributeOnBlur =', 'attribute write');
  const submitOrder = [
    'if (documentLabel === null || attrWriteRef.current !== null) return;',
    'const attribute = attributes.find(entry => entry.key === key);',
    'if (attribute === undefined) return;',
    'const field = entityInfoAttributeField(attribute);',
    'const commit = entityInfoAttributeCommit(field, draft);',
    "if (commit.kind === 'skip') {",
    "if (commit.reason === 'unchanged') {",
    "if (commit.kind === 'invalid') {",
    'const started = { documentLabel, selectionKey };',
    'const errorAtStart = entityInfoTagStatusError(shell.status?.error ?? null);',
    'const write: EntityInfoAttributeWrite = {',
    'setAttrFailure(null);',
    'attrWriteRef.current = write;',
    'setAttrWrite(write);',
    'shell.applySelectedProperty(key, commit.value)',
    'const identity = identityRef.current;',
    "if (result?.kind === 'accepted') return;",
    'attrWriteRef.current = null;',
    'setAttrWrite(null);',
    "setAttrFailure({ kind: 'host', key, reason, target: commit.value });",
  ];
  previous = -1;
  for (const needle of submitOrder) {
    const at = submit.indexOf(needle);
    assert.ok(at > previous, `attribute write order: ${needle}`);
    previous = at;
  }

  const blur = between(hook, 'const commitAttributeOnBlur =', 'const onTabKeyDown =', 'attribute blur');
  for (const needle of [
    'if (attrWriteRef.current !== null) return;',
    'if (attrFailure !== null && attrFailure.key === attribute.key && attrFailure.target === draft) return;',
    'const field = entityInfoAttributeField(attribute);',
    'if (!field.editable || field.value === null) return;',
    'if (draft === field.value) {',
    'clearDraft(attribute.key);',
    'void submitAttribute(attribute.key, draft);',
  ]) {
    assert.ok(blur.includes(needle), `blur: ${needle}`);
  }

  const keyboard = between(hook, 'const onTabKeyDown =', '  return {', 'tab keyboard');
  const keyboardOrder = [
    'const next = entityInfoTabForKey(tab, event.key);',
    'if (next === null) return;',
    'event.preventDefault();',
    'setTab(next);',
    'tabRefs.current[next]?.focus();',
  ];
  previous = -1;
  for (const needle of keyboardOrder) {
    const at = keyboard.indexOf(needle);
    assert.ok(at > previous, `keyboard order: ${needle}`);
    previous = at;
  }

  // The panel keeps the tab button wiring and the real retry/store/properties
  // bindings; it adds no second state or key handler.
  assert.ok(panel.includes('ref={node => { tabRefs.current[entry] = node; }}'));
  assert.ok(panel.includes('onClick={() => setTab(entry)}'));
  assert.ok(panel.includes('onKeyDown={onTabKeyDown}'));
  assert.ok(panel.includes('onTagChange={name => { void scheduleTagWrite(name); }}'));
  assert.ok(panel.includes('onRetry={() => { void store.load(); }}'));
  assert.ok(panel.includes("onClick={() => shell.runAction('properties')}"));
  assert.ok(panel.includes('tagBusy={tagWrite !== null}'));
  assert.ok(panel.includes('tagFailure={tagFailure}'));
  assert.ok(panel.includes('attrWrite={attrWrite}'));
  assert.ok(panel.includes('attrFailure={attrFailure}'));
  assert.ok(panel.includes('drafts={drafts}'));
  assert.ok(panel.includes('onSubmit={submitAttribute}'));
  assert.ok(panel.includes('onChange={changeDraft}'));
  assert.ok(panel.includes('onBlur={commitAttributeOnBlur}'));
  assert.ok(panel.includes('onReset={resetDraft}'));
});
export { BANNED, CONTROLLER_KEYS, CONTROLS, FIELDS, HOOK, PANEL, between, count, hookReturn, importSet, physicalLines, withoutComments };
