// The mechanical Confirmation Corner (round 5 + round 6): the shared
// feature-edit actions, the pure pattern gate (feature edit / active tool /
// none), the overlay component, its scoped stylesheet and its single mount
// beside the heads-up toolbar.
//
// The shared actions and the component are pinned by reading the shipped source
// (the action imports the real `invoke` seam, so the suite checks the exact
// contract instead of mocking a second transport). The late-answer guard is
// imported and exercised through the real store transitions. No DOM, React or
// host is involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  beginFeatureEdit,
  cancelFeatureEdit,
  featureEditSnapshot,
  featureEditStillSubmitting,
  setFeatureEditBusy,
} from '../src/domains/mechanical/feature-edit-store.ts';
import {
  confirmationCornerActive,
  confirmationCornerPattern,
} from '../src/domains/mechanical/confirmation-corner.ts';

const ACTIONS = 'domains/mechanical/feature-edit-actions.ts';
const GATE = 'domains/mechanical/confirmation-corner.ts';
const COMPONENT = 'domains/mechanical/MechanicalConfirmationCorner.tsx';
const CSS = 'domains/mechanical/mechanical-confirmation.css';
const PM = 'domains/mechanical/MechanicalPropertyManager.tsx';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const EDIT_STORE = 'domains/mechanical/feature-edit-store.ts';
const SCOPE = ':root[data-domain="mechanical"]';

const EDIT = Object.freeze({
  document: '/parts/blade.dwg',
  order: '2',
  value: '10',
  label: 'Extrude',
  error: '',
  busy: false,
});

const BASE = Object.freeze({
  domain: 'mechanical',
  mobile: false,
  viewerMode: false,
  documentVisible: true,
  documentLabel: '/parts/blade.dwg',
  edit: EDIT,
  tool: null,
});

const TOOL = Object.freeze({ key: 'draw.line', points: 1 });

function resetStores() {
  cancelFeatureEdit();
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
}

function scopedRules(css) {
  const clean = stripComments(css);
  const rules = [];
  let index = 0;
  while (index < clean.length) {
    const open = clean.indexOf('{', index);
    if (open === -1) break;
    const selector = clean.slice(index, open).trim();
    // Walk to this block's matching brace so an `@media` wrapper is unwrapped
    // and its inner rules are still checked against the scope.
    let depth = 1;
    let cursor = open + 1;
    while (cursor < clean.length && depth > 0) {
      if (clean[cursor] === '{') depth += 1;
      else if (clean[cursor] === '}') depth -= 1;
      cursor += 1;
    }
    const body = clean.slice(open + 1, cursor - 1);
    if (selector.startsWith('@media')) {
      for (const inner of scopedRules(body)) rules.push(inner);
    } else if (selector !== '') {
      rules.push({ selector, body });
    }
    index = cursor;
  }
  return rules;
}

function blockFor(css, selector) {
  const found = scopedRules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

test('the Confirmation Corner gate requires the mechanical desktop view with a live document edit', () => {
  assert.equal(confirmationCornerPattern(BASE), 'feature');
  assert.equal(confirmationCornerActive(BASE), true);
  for (const [key, value] of [
    ['domain', 'cad2d'],
    ['domain', 'bim'],
    ['domain', 'concept'],
    ['domain', 'unknown'],
    ['mobile', true],
    ['viewerMode', true],
    ['documentVisible', false],
    ['documentLabel', null],
    ['edit', null],
  ]) {
    assert.equal(
      confirmationCornerPattern({ ...BASE, [key]: value }),
      'none',
      `${key}=${String(value)} must hide the corner`,
    );
    assert.equal(
      confirmationCornerActive({ ...BASE, [key]: value }),
      false,
      `${key}=${String(value)} must hide the corner`,
    );
  }
  assert.equal(
    confirmationCornerPattern({ ...BASE, edit: { ...EDIT, document: '/parts/other.dwg' } }),
    'none',
    'an edit from another document must hide the corner',
  );
  assert.equal(
    confirmationCornerPattern({ ...BASE, edit: { ...EDIT, busy: true } }),
    'feature',
    'a busy edit still shows the corner so the buttons can be disabled',
  );
});

test('the pattern shows the tool corner only with a valid active tool key and lets a feature edit win', () => {
  assert.equal(confirmationCornerPattern({ ...BASE, edit: null, tool: TOOL }), 'tool');
  assert.equal(confirmationCornerPattern({ ...BASE, edit: null, tool: { key: 'draw.line' } }), 'tool');
  assert.equal(confirmationCornerPattern({ ...BASE, tool: TOOL }), 'feature',
    'a feature edit for the document beats an active tool');
  assert.equal(confirmationCornerPattern({ ...BASE, edit: { ...EDIT, busy: true }, tool: TOOL }), 'feature');
  assert.equal(
    confirmationCornerPattern({ ...BASE, edit: { ...EDIT, document: '/parts/other.dwg' }, tool: TOOL }),
    'tool',
    'an edit for another document is not this document\'s feature edit',
  );
  assert.equal(confirmationCornerPattern({ ...BASE, edit: null }), 'none',
    'neither a feature edit nor a tool renders nothing');
  assert.equal(confirmationCornerPattern({ ...BASE, edit: null, tool: undefined }), 'none');
  assert.equal(confirmationCornerPattern({ ...BASE, edit: null, tool: null }), 'none');

  for (const tool of [
    {},
    { key: '' },
    { key: '   ' },
    { key: 7 },
    { key: null },
    { key: true },
    { key: {} },
    { key: [] },
  ]) {
    assert.equal(
      confirmationCornerPattern({ ...BASE, edit: null, tool }),
      'none',
      `tool=${JSON.stringify(tool)} must not show the corner`,
    );
  }

  for (const [key, value] of [
    ['domain', 'cad2d'],
    ['domain', 'bim'],
    ['domain', 'concept'],
    ['domain', 'unknown'],
    ['mobile', true],
    ['viewerMode', true],
    ['documentVisible', false],
    ['documentLabel', null],
  ]) {
    assert.equal(
      confirmationCornerPattern({ ...BASE, edit: null, tool: TOOL, [key]: value }),
      'none',
      `an active tool with ${key}=${String(value)} must hide the corner`,
    );
  }
});

test('the late-answer guard only matches the same in-flight edit', () => {
  resetStores();
  beginFeatureEdit({ document: '/parts/a.dwg', order: 2, value: 10, label: 'Extrude' });
  const first = featureEditSnapshot().edit;
  assert.ok(first);
  assert.equal(featureEditStillSubmitting(first), false, 'a clean edit is not in flight');

  setFeatureEditBusy(true);
  assert.equal(featureEditStillSubmitting(first), true, 'the same busy edit matches');

  beginFeatureEdit({ document: '/parts/a.dwg', order: 3, value: 12, label: 'Extrude' });
  assert.equal(featureEditStillSubmitting(first), false, 'a new order/value makes the old answer stale');

  setFeatureEditBusy(true);
  const second = featureEditSnapshot().edit;
  assert.ok(second);
  assert.equal(featureEditStillSubmitting(second), true);

  beginFeatureEdit({ document: '/parts/a.dwg', order: 3, value: 99, label: 'Extrude' });
  assert.equal(featureEditStillSubmitting(second), false, 'a new distance makes the old answer stale');

  setFeatureEditBusy(true);
  const third = featureEditSnapshot().edit;
  assert.ok(third);
  assert.equal(featureEditStillSubmitting(third), true);

  beginFeatureEdit({ document: '/parts/b.dwg', order: 3, value: 99, label: 'Extrude' });
  assert.equal(featureEditStillSubmitting(third), false, 'a document switch makes the old answer stale');

  cancelFeatureEdit();
  assert.equal(featureEditSnapshot().edit, null);
});

test('the shared action is the one real FEATUREEDIT submit path and keeps failures', async () => {
  const source = await readModule(ACTIONS);
  const clean = stripComments(source);

  assert.match(clean, /import type \{ Translator \} from '\.\.\/\.\.\/i18n\.ts';/);
  assert.match(clean, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(clean, /featureEditStillSubmitting,/);
  assert.match(clean, /export \{ cancelFeatureEdit \};/);
  assert.match(clean, /export async function submitFeatureEdit\(t: Translator\): Promise<void> \{/);

  // Busy/empty guard, the existing FEATUREEDIT builder and the one cad_command
  // call; only accepted === true clears, and a refusal keeps the edit with the
  // real message.
  assert.match(clean, /const target = featureEditSnapshot\(\)\.edit;/);
  assert.match(clean, /if \(target === null \|\| target\.busy\) return;/);
  assert.match(clean, /const command = featureEditCommand\(target\.order, target\.value\);/);
  assert.match(clean, /if \(command === null\) \{\s*failFeatureEdit\(t\('mechanical\.tree\.edit_invalid'\)\);\s*return;\s*\}/);
  assert.match(clean, /setFeatureEditError\(''\);/);
  assert.match(clean, /setFeatureEditBusy\(true\);/);
  assert.match(clean, /const answer = await invoke\('cad_command', \{ command \}\);/);
  assert.match(clean, /accepted !== true/);
  assert.match(clean, /throw new Error\(command\);/);
  assert.match(clean, /if \(featureEditStillSubmitting\(target\)\) clearFeatureEdit\(\);/);
  assert.match(clean, /const message = reason instanceof Error \? reason\.message : String\(reason\);/);
  assert.match(clean, /if \(featureEditStillSubmitting\(target\)\) failFeatureEdit\(message\);/);

  assert.equal((clean.match(/invoke\(/g) ?? []).length, 1, 'one host submit path');
  assert.deepEqual(
    [...new Set([...clean.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
    'no new command name',
  );
  for (const banned of ['@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'window.', 'XMLHttpRequest', 'navigator']) {
    assert.equal(clean.includes(banned), false, `the action module must not add ${banned}`);
  }
});

test('the PropertyManager uses the shared action instead of its own submit copy', async () => {
  const component = await readModule(PM);
  const clean = stripComments(component);
  assert.match(clean, /import \{ MechanicalToolPropertyManager \} from '\.\/MechanicalToolPropertyManager\.tsx';/);
  assert.match(clean, /import \{ activeToolForPropertyManager \} from '\.\/tool-manager-transition\.ts';/);
  assert.match(clean, /import \{ cancelFeatureEdit, submitFeatureEdit \} from '\.\/feature-edit-actions\.ts';/);
  assert.match(clean, /onClick=\{\(\) => \{ void submitFeatureEdit\(t\); \}\}/);
  assert.match(clean, /onClick=\{cancelFeatureEdit\}/);
  assert.equal((clean.match(/invoke\(/g) ?? []).length, 0, 'no direct host call in the panel');
  assert.doesNotMatch(clean, /featureEditCommand|failFeatureEdit|clearFeatureEdit|setFeatureEditBusy|setFeatureEditError/);
  assert.match(
    clean,
    /if \(snapshot\.edit === null \|\| edit === null\) \{\s*if \(activeToolForPropertyManager\(shell\.status\?\.tool \?\? null\) === null\) return <EntityInfoBody \/>;\s*return <MechanicalToolPropertyManager \/>;\s*\}/,
    'no edit falls back to the active tool panel first, then EntityInfo',
  );
  assert.match(clean, /aria-busy=\{edit\.busy\}/);
  assert.match(clean, /disabled=\{edit\.busy\}/);
});

test('the Confirmation Corner is one group whose buttons call the feature actions or the real CONFIRM/CANCEL funnel', async () => {
  const component = await readModule(COMPONENT);
  const clean = stripComments(component);

  // The hooks run unconditionally, before the render gate returns.
  assert.match(clean, /import React, \{ useSyncExternalStore \} from 'react';/);
  assert.match(clean, /import \{ useI18n, useShell \} from '\.\.\/\.\.\/context\.ts';/);
  assert.match(clean, /const \{ t \} = useI18n\(\);/);
  assert.match(clean, /const shell = useShell\(\);/);
  assert.match(clean, /useSyncExternalStore\(\s*subscribeFeatureEdit,\s*featureEditSnapshot,\s*featureEditSnapshot,\s*\);/);
  assert.equal((clean.match(/useSyncExternalStore\(/g) ?? []).length, 1);
  const early = clean.indexOf("if (pattern === 'none') return null;");
  assert.ok(early > 0, 'the component renders nothing when gated off');
  assert.ok(clean.indexOf('useI18n()') < early);
  assert.ok(clean.indexOf('useShell()') < early);
  assert.ok(clean.indexOf('useSyncExternalStore(') < early);
  assert.match(clean, /import \{ usePointerPlacement \} from '\.\/pointer-placement\.ts';/);
  assert.ok(clean.indexOf('usePointerPlacement<HTMLDivElement>(') > 0);
  assert.ok(clean.indexOf('usePointerPlacement<HTMLDivElement>(') < early);
  assert.match(
    clean,
    /const placement = usePointerPlacement<HTMLDivElement>\(\{\s*enabled: pattern !== 'none',\s*blocked: shell\.popupOpen,\s*\}\);/,
    'the corner is movable only while its visible pattern is live and no popup owns the keyboard',
  );
  assert.match(
    clean,
    /<div\s+ref=\{placement\.ref\}\s+style=\{placement\.style\}\s+className="sw-confirmation-corner"/,
    'the corner root measures itself for the pointer clamp and receives the fixed style',
  );

  assert.match(clean, /const documentLabel = shell\.status\?\.documentLabel \?\? null;/);
  assert.match(clean, /const edit = featureEditForDocument\(documentLabel\);/);
  assert.match(clean, /const pattern = confirmationCornerPattern\(\{/);
  assert.match(clean, /domain: renderedDomain\(shell\.status\),/);
  assert.match(clean, /mobile: shell\.mobile,/);
  assert.match(clean, /viewerMode: shell\.viewerMode,/);
  assert.match(clean, /documentVisible: shell\.documentVisible,/);
  assert.match(clean, /documentLabel,/);
  assert.match(clean, /edit,/);
  assert.match(clean, /tool: shell\.status\?\.tool \?\? null,/);
  assert.match(clean, /const live = pattern === 'feature' \? edit : null;/,
    'feature mode owns the edit; tool mode must not carry a feature edit into the render');

  assert.match(clean, /role="group"/);
  assert.match(clean, /aria-label=\{t\('mechanical\.tree\.menu\.label'\)\}/);
  assert.match(clean, /<Icon name="check" size=\{14\} \/>/);
  assert.match(clean, /<Icon name="close" size=\{14\} \/>/);
  assert.match(clean, /title=\{live !== null \? t\('mechanical\.tree\.edit_apply'\) : t\('tool\.prompt\.confirm'\)\}/);
  assert.match(clean, /aria-label=\{live !== null \? t\('mechanical\.tree\.edit_apply'\) : t\('tool\.prompt\.confirm'\)\}/);
  assert.match(clean, /title=\{live !== null \? t\('tool\.cancel'\) : t\('tool\.prompt\.cancel'\)\}/);
  assert.match(clean, /aria-label=\{live !== null \? t\('tool\.cancel'\) : t\('tool\.prompt\.cancel'\)\}/);
  assert.match(clean, /aria-busy=\{live !== null \? live\.busy : undefined\}/);
  assert.equal(
    (clean.match(/disabled=\{live !== null \? live\.busy : undefined\}/g) ?? []).length,
    2,
    'only the feature buttons disable while a feature submit is busy',
  );
  assert.match(clean, /live !== null\s*\? \(\) => \{ void submitFeatureEdit\(t\); \}\s*: \(\) => \{ void shell\.submitCommand\('CONFIRM'\); \}/);
  assert.match(clean, /live !== null\s*\? cancelFeatureEdit\s*: \(\) => \{ void shell\.submitCommand\('CANCEL'\); \}/);
  assert.equal((clean.match(/shell\.submitCommand\(/g) ?? []).length, 2, 'one CONFIRM and one CANCEL call');
  assert.equal((clean.match(/submitFeatureEdit\(/g) ?? []).length, 1, 'the feature confirm path is unchanged');
  assert.match(clean, /role="alert"/);
  assert.match(clean, /\{live !== null && live\.error !== '' \? \(/,
    'the error line only exists in feature mode');
  assert.match(clean, /\{live\.error\}/);
  assert.equal((clean.match(/<button/g) ?? []).length, 2, 'exactly the confirm and cancel buttons');

  assert.equal((clean.match(/invoke\(/g) ?? []).length, 0, 'the corner has no direct host call');
  assert.doesNotMatch(clean, /clearFeatureEdit|failFeatureEdit|setFeatureEdit|featureEditCommand/,
    'the corner never clears or edits the feature store itself');
  for (const banned of ['@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', "'cad_command'", '"cad_command"']) {
    assert.equal(clean.includes(banned), false, `the corner must not add ${banned}`);
  }
});

test('the corner reuses existing catalog keys and adds no new strings', async () => {
  const component = await readModule(COMPONENT);
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const keys = [...new Set([...component.matchAll(/t\('([^']+)'\)/g)].map(match => match[1]))].sort();
  assert.deepEqual(keys, [
    'mechanical.tree.edit_apply',
    'mechanical.tree.menu.label',
    'tool.cancel',
    'tool.prompt.cancel',
    'tool.prompt.confirm',
  ]);
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
  }
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
});

test('the Confirmation Corner stylesheet is mechanical-scoped and clears the ViewCube', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  assert.ok(rules.length > 0, 'the stylesheet has rules');
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(SCOPE),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
      assert.ok(part.includes('.sw-confirmation-corner'), `not a confirmation-corner selector: ${part.trim()}`);
    }
  }

  const root = blockFor(css, `${SCOPE} .sw-confirmation-corner`);
  assert.match(root, /position:\s*absolute;/);
  assert.match(root, /top:\s*8px;/);
  assert.match(root, /right:\s*calc\(var\(--navrail-w\) \+ 150px\);/);
  assert.match(root, /z-index:\s*7;/);
  assert.match(root, /pointer-events:\s*none;/);
  assert.match(root, /font-size:\s*11px;/, 'the label size stays 11px');
  const offsetMatch = root.match(/var\(--navrail-w\) \+ (\d+)px/);
  assert.ok(offsetMatch, 'the corner offset uses the navigation rail width');
  // The ViewCube is 128px wide at navrail+14, so its left edge is navrail+142.
  assert.ok(Number(offsetMatch[1]) >= 14 + 128 + 8, 'the corner leaves a gap left of the ViewCube');

  const actions = blockFor(css, `${SCOPE} .sw-confirmation-corner__actions`);
  assert.match(actions, /border:\s*1px solid #c6c6c6;/);
  assert.match(actions, /background:\s*rgba\(247, 247, 247, \.92\);/);
  assert.match(actions, /pointer-events:\s*auto;/);
  assert.match(blockFor(css, `${SCOPE} .sw-confirmation-corner__button`), /width:\s*24px;/);
  assert.match(blockFor(css, `${SCOPE} .sw-confirmation-corner__button`), /height:\s*24px;/);
  assert.match(blockFor(css, `${SCOPE} .sw-confirmation-corner__button:disabled`), /opacity:\s*0\.45;/);
  assert.match(blockFor(css, `${SCOPE} .sw-confirmation-corner__button:focus-visible`), /outline:\s*1px solid var\(--focus\);/);
  assert.match(blockFor(css, `${SCOPE} .sw-confirmation-corner__confirm`), /color:\s*var\(--ok\);/);
  assert.match(blockFor(css, `${SCOPE} .sw-confirmation-corner__cancel`), /color:\s*var\(--danger\);/);
  const error = blockFor(css, `${SCOPE} .sw-confirmation-corner__error`);
  assert.match(error, /max-width:\s*220px;/);
  assert.match(error, /font-size:\s*10\.5px;/);
  assert.match(error, /color:\s*var\(--danger\);/);
  assert.match(blockFor(css, `${SCOPE}[data-layout="mobile"] .sw-confirmation-corner`), /display:\s*none;/);
  assert.match(
    css,
    /@media \(max-width: 1200px\) \{\s*:root\[data-domain="mechanical"\] \.sw-confirmation-corner \{\s*top: 44px;/,
    'a narrow desktop steps the corner below the centred heads-up toolbar',
  );

  assert.doesNotMatch(css, /--[a-z-]+\s*:/, 'no new custom properties');
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the heads-up toolbar mounts the corner beside it exactly once', async () => {
  const toolbar = await readModule(TOOLBAR);
  const workspace = await readModule('components/Workspace.tsx');

  assert.ok(toolbar.includes("import { MechanicalConfirmationCorner } from './MechanicalConfirmationCorner.tsx';"));
  const first = toolbar.indexOf('<MechanicalConfirmationCorner />');
  const last = toolbar.lastIndexOf('<MechanicalConfirmationCorner />');
  assert.ok(first > 0 && first === last, 'exactly one mount point');
  assert.ok(toolbar.indexOf('<div className="sw-headsup"') < first, 'rendered beside the heads-up toolbar');
  assert.ok(toolbar.includes('<>') && toolbar.includes('</>'), 'the toolbar and corner share one fragment');
  assert.equal(toolbar.includes('invoke('), false, 'the toolbar adds no host path');
  assert.equal(workspace.includes('MechanicalConfirmationCorner'), false, 'Workspace is not touched');
});

test('the corner modules add no command, IPC seam or storage', async () => {
  const files = [
    ['feature-edit-actions.ts', await readModule(ACTIONS)],
    ['confirmation-corner.ts', await readModule(GATE)],
    ['MechanicalConfirmationCorner.tsx', await readModule(COMPONENT)],
    ['HeadsUpToolbar.tsx', await readModule(TOOLBAR)],
  ];
  for (const [name, source] of files) {
    const clean = stripComments(source);
    for (const banned of ['@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest']) {
      assert.equal(clean.includes(banned), false, `${name} must not add ${banned}`);
    }
    const cadNames = [...new Set([...clean.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))];
    if (name === 'feature-edit-actions.ts') {
      assert.deepEqual(cadNames, ["'cad_command'"], 'the action uses only the existing cad_command');
    } else {
      assert.deepEqual(cadNames, [], `${name} adds no command name`);
    }
  }
});

test('the touched corner files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalConfirmationCorner.tsx', await readModule(COMPONENT)],
    ['confirmation-corner.ts', await readModule(GATE)],
    ['mechanical-confirmation.css', await readModule(CSS)],
    ['feature-edit-actions.ts', await readModule(ACTIONS)],
    ['feature-edit-store.ts', await readModule(EDIT_STORE)],
    ['MechanicalPropertyManager.tsx', await readModule(PM)],
    ['HeadsUpToolbar.tsx', await readModule(TOOLBAR)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
