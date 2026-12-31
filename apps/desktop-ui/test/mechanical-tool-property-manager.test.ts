// The mechanical active-tool PropertyManager round.
//
// While a real host tool runs, the mechanical left manager shows the
// PropertyManager: the real tool name, the shared step prompt and point count,
// and every real typed parameter through the same controls and shell channel
// as the status bar. The pure transition module is imported and exercised
// directly; the component, stylesheet and tray wiring are pinned by reading
// the shipped source. No DOM, React or host is involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  IDLE_TOOL_MANAGER_STATE,
  TOOL_MANAGER_ID,
  activeToolForPropertyManager,
  activeToolKey,
  nextToolManagerTransition,
} from '../src/domains/mechanical/tool-manager-transition.ts';

const COMPONENT = 'domains/mechanical/MechanicalToolPropertyManager.tsx';
const PM = 'domains/mechanical/MechanicalPropertyManager.tsx';
const CSS = 'domains/mechanical/mechanical-tool-property.css';
const TRANSITION = 'domains/mechanical/tool-manager-transition.ts';
const TRAY = 'domains/ui/DomainTray.tsx';
const SCOPE = ':root[data-domain="mechanical"]';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '');
}

function scopedRules(css) {
  const clean = stripComments(css);
  const rules = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    rules.push({ selector, body: chunk.slice(open + 1) });
  }
  return rules;
}

function blockFor(css, selector) {
  const found = scopedRules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

const MECHANICAL_LEFT = Object.freeze({
  domain: 'mechanical',
  side: 'left',
  toolKey: null,
  manager: 'mechanical.tree',
  featureEditActive: false,
});

function next(state, overrides = {}) {
  return nextToolManagerTransition(state, { ...MECHANICAL_LEFT, ...overrides });
}

test('only a real active tool reaches the PropertyManager', () => {
  assert.equal(activeToolForPropertyManager(null), null);
  assert.equal(activeToolForPropertyManager(undefined), null);
  assert.equal(activeToolForPropertyManager({ key: '', points: 0, ready: false }), null);
  assert.equal(activeToolForPropertyManager({ key: '   ', points: 0, ready: false }), null);
  assert.equal(activeToolForPropertyManager({ key: 42, points: 0, ready: false }), null);
  assert.equal(activeToolForPropertyManager({ points: 0, ready: false }), null);

  const tool = { key: 'draw.line', points: 2, ready: false };
  assert.equal(activeToolForPropertyManager(tool), tool);
  assert.equal(activeToolKey(tool), 'draw.line');
  assert.equal(activeToolKey({ key: '  draw.line  ' }), 'draw.line');
  assert.equal(activeToolKey({ key: '   ' }), null);
  assert.equal(activeToolKey(null), null);
});

test('the active-tool panel returns nothing without a real tool', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /import \{ activeToolForPropertyManager \} from '\.\/tool-manager-transition\.ts';/);
  assert.match(component, /const tool = activeToolForPropertyManager\(shell\.status\?\.tool \?\? null\);/);
  assert.match(component, /if \(tool === null\) return null;/);
  const guard = component.indexOf('if (tool === null) return null;');
  const header = component.indexOf('className="mechanical-tool-property__header"');
  assert.ok(guard > 0 && header > guard, 'no tool returns before the header and its buttons render');
  assert.doesNotMatch(component, /return <EntityInfoBody/, 'the PropertyManager owns the EntityInfo fallback');
});

test('the header carries real confirm and cancel buttons through shell.submitCommand', async () => {
  const component = await readModule(COMPONENT);
  const clean = stripComments(component).replace(/\/\/[^\n]*/g, '');

  assert.match(component, /import \{ Icon \} from '\.\.\/\.\.\/icons\.tsx';/);
  assert.match(
    component,
    /title=\{t\(toolNameKey\)\}>\{t\(toolNameKey\)\}<\/span>\s*<div className="mechanical-tool-property__actions">/,
    'the action pair sits beside the tool title in the header',
  );
  assert.match(
    component,
    /className="mechanical-tool-property__action mechanical-tool-property__confirm"/,
  );
  assert.match(
    component,
    /className="mechanical-tool-property__action mechanical-tool-property__cancel"/,
  );
  assert.match(component, /<Icon name="check" size=\{14\} \/>/);
  assert.match(component, /<Icon name="close" size=\{14\} \/>/);
  assert.match(
    component,
    /title=\{t\('tool\.prompt\.confirm'\)\}\s*aria-label=\{t\('tool\.prompt\.confirm'\)\}\s*onClick=\{\(\) => \{ void shell\.submitCommand\('CONFIRM'\); \}\}/,
  );
  assert.match(
    component,
    /title=\{t\('tool\.prompt\.cancel'\)\}\s*aria-label=\{t\('tool\.prompt\.cancel'\)\}\s*onClick=\{\(\) => \{ void shell\.submitCommand\('CANCEL'\); \}\}/,
  );

  const header = component.indexOf('className="mechanical-tool-property__header"');
  const actions = component.indexOf('className="mechanical-tool-property__actions"');
  const confirm = component.indexOf('mechanical-tool-property__confirm');
  const cancel = component.indexOf('mechanical-tool-property__cancel');
  const step = component.indexOf('className="mechanical-tool-property__step"');
  assert.ok(header > 0 && actions > header, 'the actions live in the header');
  assert.ok(confirm > actions && cancel > confirm, 'confirm comes before cancel');
  assert.ok(step > cancel, 'the buttons stay above the step prompt');

  assert.deepEqual(
    [...clean.matchAll(/shell\.submitCommand\('([^']+)'\)/g)].map(match => match[1]),
    ['CONFIRM', 'CANCEL'],
    'the only submitted selectors are the existing CONFIRM and CANCEL',
  );
  assert.equal(
    clean.match(/shell\.submitCommand\(/g)?.length ?? 0,
    2,
    'no other command is submitted from this panel',
  );
  assert.equal((clean.match(/'CONFIRM'/g) ?? []).length, 1);
  assert.equal((clean.match(/'CANCEL'/g) ?? []).length, 1);

  assert.doesNotMatch(clean, /feature-edit|submitFeatureEdit|cancelFeatureEdit|updateFeatureEdit/);
  assert.doesNotMatch(component, /useState|useEffect|useReducer|useRef/);
  assert.doesNotMatch(clean, /shell\.status\s*=|shell\.status\?\.tool\s*=|setStatus|setTool|clearTool/);
  assert.doesNotMatch(clean, /\bdisabled=|\baria-busy=/, 'both buttons stay clickable without guessing state');
  assert.doesNotMatch(clean, /'cad_[a-z_]+'|@tauri-apps|localStorage|sessionStorage|indexedDB/);
  assert.doesNotMatch(clean, /\b(invoke|fetch|XMLHttpRequest)\b/);
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
});

test('the panel shows the real tool name, step, point count and existing Enter/Esc prompts', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /import \{ toolLabelKey \} from '\.\.\/\.\.\/commands\/commands\.ts';/);
  assert.match(component, /import \{ toolStepPromptKey \} from '\.\.\/\.\.\/cad\/cad\.ts';/);
  assert.match(component, /const toolNameKey = toolLabelKey\(tool\.key\);/);
  assert.match(component, /if \(toolNameKey === null\) return null;/);
  assert.match(component, /title=\{t\(toolNameKey\)\}>\{t\(toolNameKey\)\}<\/span>/);
  assert.match(component, /const stepKey = toolStepPromptKey\(tool, shell\.status\?\.selection\);/);
  assert.match(
    component,
    /stepKey === null \? null : \(\s*<p className="mechanical-tool-property__step">\{t\(stepKey\)\}<\/p>/,
  );
  assert.match(component, /const points = Number\.isSafeInteger\(tool\.points\) \? tool\.points : 0;/);
  assert.match(component, /const openEnded = tool\.openEnded === true;/);
  assert.match(component, /\{openEnded \? t\('tool\.open_ended'\) : t\('tool\.points', \{ count: points \}\)\}/);
  assert.match(component, /\{t\('tool\.prompt\.confirm'\)\} \(Enter\)/);
  assert.match(component, /\{t\('tool\.prompt\.cancel'\)\} \(Esc\)/);
  assert.doesNotMatch(component, /tool\.draw\./, 'no guessed tool name table');
});

test('parameter rows reuse the shared controls and the status-bar channel', async () => {
  const component = await readModule(COMPONENT);

  assert.match(
    component,
    /import \{\s*ParameterChoices,\s*ParameterFlag,\s*ParameterGridChoices,\s*ParameterStepper,\s*ParameterSwatch,\s*\} from '\.\.\/\.\.\/components\/ParameterControls\.tsx';/,
  );
  assert.match(
    component,
    /const views = toolParameterViews\(\s*shell\.status,\s*shell\.canCommand,\s*shell\.toolParameterPending as ToolParameterPending \| null,\s*\);/,
  );
  assert.match(component, /<ParameterFlag view=\{view\} onToggle=\{shell\.toggleToolParameter\} \/>/);
  assert.match(component, /<ParameterGridChoices view=\{view\} onChoose=\{shell\.stepToolParameter\} \/>/);
  assert.match(component, /<ParameterChoices view=\{view\} onChoose=\{shell\.stepToolParameter\} \/>/);
  assert.match(component, /<ParameterSwatch view=\{view\} onChoose=\{shell\.stepToolParameter\} \/>/);
  assert.match(component, /<ParameterStepper view=\{view\} onStep=\{shell\.stepToolParameter\} \/>/);
  assert.match(component, /views\.length === 0 \? null : \(/);
  assert.match(component, /views\.map\(view => \{/);
  assert.match(component, /const key = `\$\{tool\.key\}:\$\{view\.key\}`;/);
  assert.doesNotMatch(component, /<input\b/, 'the panel invents no input of its own');
  assert.doesNotMatch(component, /useState|useEffect|useRef|useReducer/, 'no local mirror lives here');
});

test('the active-tool panel and transition add no IPC, storage or command', async () => {
  for (const [name, source] of [
    ['MechanicalToolPropertyManager.tsx', await readModule(COMPONENT)],
    ['tool-manager-transition.ts', await readModule(TRANSITION)],
  ]) {
    const clean = stripComments(source).replace(/\/\/[^\n]*/g, '');
    assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|XMLHttpRequest|globalThis)\b/, `${name}: no call`);
    assert.doesNotMatch(clean, /localStorage|sessionStorage|indexedDB/, `${name}: no storage`);
    assert.doesNotMatch(clean, /'cad_[a-z_]+'|@tauri-apps/, `${name}: no IPC name`);
    assert.doesNotMatch(clean, /setMechanicalManager|runCommand|dispatchEvent/, `${name}: no write here`);
  }
});

test('the PropertyManager priority is feature edit, then active tool, then EntityInfo', async () => {
  const component = await readModule(PM);

  assert.match(component, /import \{ MechanicalToolPropertyManager \} from '\.\/MechanicalToolPropertyManager\.tsx';/);
  assert.match(component, /import \{ activeToolForPropertyManager \} from '\.\/tool-manager-transition\.ts';/);

  const edit = component.indexOf('const edit = featureEditForDocument(documentLabel);');
  const noEdit = component.indexOf('if (snapshot.edit === null || edit === null) {');
  const toolCheck = component.indexOf(
    'if (activeToolForPropertyManager(shell.status?.tool ?? null) === null) return <EntityInfoBody />;',
  );
  const toolPanel = component.indexOf('return <MechanicalToolPropertyManager />;');
  const editPanel = component.indexOf('className="mechanical-property"');
  assert.ok(edit > 0 && noEdit > edit, 'the feature-edit selector runs first');
  assert.ok(toolCheck > noEdit, 'the tool check sits inside the no-edit branch');
  assert.ok(toolPanel > toolCheck, 'the tool panel follows the guard');
  assert.ok(editPanel > toolPanel, 'a live feature edit still renders its own panel');
  assert.match(component, /className="[^"]*\bmechanical-property__confirm\b[^"]*"/);
  assert.match(component, /className="[^"]*\bmechanical-property__cancel\b[^"]*"/);
  assert.equal(
    (component.match(/<MechanicalToolPropertyManager\b/g) ?? []).length,
    1,
    'one active-tool panel, only in the no-edit branch',
  );
});

test('tool start remembers the manager and selects the PropertyManager once', () => {
  const start = next(IDLE_TOOL_MANAGER_STATE, {
    toolKey: 'draw.line',
    manager: 'mechanical.tree',
  });
  assert.equal(start.selectManager, TOOL_MANAGER_ID);
  assert.deepEqual(start.state, {
    toolKey: 'draw.line',
    savedManager: 'mechanical.tree',
    overridden: false,
  });

  const repeated = next(start.state, { toolKey: 'draw.line', manager: TOOL_MANAGER_ID });
  assert.equal(repeated.selectManager, null, 'the same poll does not select again');
  assert.equal(repeated.state, start.state, 'the state stays referentially stable');

  const switchedTool = next(start.state, { toolKey: 'draw.revolve', manager: TOOL_MANAGER_ID });
  assert.equal(switchedTool.selectManager, null);
  assert.equal(switchedTool.state.toolKey, 'draw.revolve');
  assert.equal(switchedTool.state.savedManager, 'mechanical.tree');
});

test('a tool that starts on the PropertyManager needs no switch and restores nothing else', () => {
  const start = next(IDLE_TOOL_MANAGER_STATE, { toolKey: 'draw.line', manager: TOOL_MANAGER_ID });
  assert.equal(start.selectManager, null);
  assert.equal(start.state.savedManager, TOOL_MANAGER_ID);
  assert.equal(start.state.overridden, false);

  const end = next(start.state, { toolKey: null, manager: TOOL_MANAGER_ID });
  assert.equal(end.selectManager, null, 'there is no other manager to restore');
  assert.deepEqual(end.state, IDLE_TOOL_MANAGER_STATE);
});

test('tool end restores the remembered manager once', () => {
  const start = next(IDLE_TOOL_MANAGER_STATE, {
    toolKey: 'draw.line',
    manager: 'mechanical.configurations',
  });
  assert.equal(start.selectManager, TOOL_MANAGER_ID);

  const end = next(start.state, { toolKey: null, manager: TOOL_MANAGER_ID });
  assert.equal(end.selectManager, 'mechanical.configurations');
  assert.deepEqual(end.state, IDLE_TOOL_MANAGER_STATE);

  const repeated = next(end.state, { toolKey: null, manager: 'mechanical.configurations' });
  assert.equal(repeated.selectManager, null);
  assert.equal(repeated.state, IDLE_TOOL_MANAGER_STATE);
});

test('a manager chosen during the tool is never overridden at the end', () => {
  const start = next(IDLE_TOOL_MANAGER_STATE, {
    toolKey: 'draw.line',
    manager: 'mechanical.tree',
  });
  const manual = next(start.state, { toolKey: 'draw.line', manager: 'mechanical.display' });
  assert.equal(manual.selectManager, null);
  assert.equal(manual.state.overridden, true);

  const end = next(manual.state, { toolKey: null, manager: 'mechanical.display' });
  assert.equal(end.selectManager, null, 'the user manager stays selected');
  assert.deepEqual(end.state, IDLE_TOOL_MANAGER_STATE);

  const back = next(manual.state, { toolKey: 'draw.line', manager: TOOL_MANAGER_ID });
  assert.equal(back.state.overridden, true, 'returning to the PropertyManager is still the user pick');
  const endBack = next(back.state, { toolKey: null, manager: TOOL_MANAGER_ID });
  assert.equal(endBack.selectManager, null);
  assert.deepEqual(endBack.state, IDLE_TOOL_MANAGER_STATE);
});

test('a live feature edit keeps the PropertyManager when the tool ends', () => {
  const start = next(IDLE_TOOL_MANAGER_STATE, {
    toolKey: 'draw.line',
    manager: 'mechanical.tree',
  });
  const end = next(start.state, {
    toolKey: null,
    manager: TOOL_MANAGER_ID,
    featureEditActive: true,
  });
  assert.equal(end.selectManager, null, 'the feature edit still owns the panel');
  assert.deepEqual(end.state, IDLE_TOOL_MANAGER_STATE);

  const fromProperties = next(IDLE_TOOL_MANAGER_STATE, {
    toolKey: 'draw.line',
    manager: TOOL_MANAGER_ID,
    featureEditActive: true,
  });
  assert.equal(fromProperties.selectManager, null, 'already on the PropertyManager');
  assert.equal(fromProperties.state.savedManager, TOOL_MANAGER_ID);

  const editEnded = next(fromProperties.state, {
    toolKey: 'draw.line',
    manager: TOOL_MANAGER_ID,
    featureEditActive: false,
  });
  const endAfterEdit = next(editEnded.state, {
    toolKey: null,
    manager: TOOL_MANAGER_ID,
    featureEditActive: false,
  });
  assert.equal(endAfterEdit.selectManager, null, 'the saved manager already is the PropertyManager');
});

test('other domains and the right-hand tray never select the mechanical manager', () => {
  for (const observation of [
    { domain: 'concept', side: 'left' },
    { domain: 'bim', side: 'left' },
    { domain: 'cad2d', side: 'right' },
    { domain: 'mechanical', side: 'right' },
  ]) {
    const start = next(IDLE_TOOL_MANAGER_STATE, {
      ...observation,
      toolKey: 'draw.line',
      manager: 'mechanical.tree',
    });
    assert.equal(start.selectManager, null, `${observation.domain}/${observation.side}: no switch`);
    assert.equal(start.state, IDLE_TOOL_MANAGER_STATE);
  }

  const active = { toolKey: 'draw.line', savedManager: 'mechanical.tree', overridden: false };
  const away = next(active, { domain: 'bim', side: 'left', toolKey: null, manager: 'mechanical.tree' });
  assert.equal(away.selectManager, null);
  assert.equal(away.state, IDLE_TOOL_MANAGER_STATE, 'leaving the mechanical domain drops the remembered manager');
});

test('DomainTray follows the real tool and applies only the helper selection', async () => {
  const tray = await readModule(TRAY);

  assert.match(
    tray,
    /import \{\s*featureEditForDocument,\s*subscribeFeatureEdit,\s*\} from '\.\.\/mechanical\/feature-edit-store\.ts';/,
  );
  assert.match(tray, /import type \{ ToolManagerState \} from '\.\.\/mechanical\/tool-manager-transition\.ts';/);
  assert.match(
    tray,
    /import \{\s*IDLE_TOOL_MANAGER_STATE,\s*activeToolKey,\s*nextToolManagerTransition,\s*\} from '\.\.\/mechanical\/tool-manager-transition\.ts';/,
  );
  assert.match(tray, /const documentLabel = status\?\.documentLabel \?\? null;/);
  assert.match(
    tray,
    /useSyncExternalStore\(\s*subscribeFeatureEdit,\s*\(\) => featureEditForDocument\(documentLabel\) !== null,\s*\(\) => featureEditForDocument\(documentLabel\) !== null,\s*\);/,
  );
  assert.match(tray, /const activeTool = activeToolKey\(status\?\.tool\);/);
  assert.match(tray, /const toolManagerState = useRef<ToolManagerState>\(IDLE_TOOL_MANAGER_STATE\);/);
  assert.match(
    tray,
    /const transition = nextToolManagerTransition\(toolManagerState\.current, \{[\s\S]*?domain,\s*side,\s*toolKey: activeTool,\s*manager,\s*featureEditActive,/,
  );
  assert.match(tray, /\}, \[domain, side, activeTool, manager, featureEditActive\]\);/);

  const effectStart = tray.indexOf('const transition = nextToolManagerTransition');
  const effectEnd = tray.indexOf('}, [domain, side, activeTool, manager, featureEditActive]);', effectStart);
  assert.ok(effectStart > 0 && effectEnd > effectStart, 'the tool-manager effect is present');
  const effect = tray.slice(effectStart, effectEnd);
  assert.equal((effect.match(/setMechanicalManager\(/g) ?? []).length, 1, 'one selection per transition');
  assert.match(effect, /toolManagerState\.current = transition\.state;/);
  assert.match(effect, /if \(transition\.selectManager !== null\) \{\s*setMechanicalManager\(transition\.selectManager\);\s*\}/);

  assert.doesNotMatch(tray, /invoke\(|cad_command|@tauri-apps|localStorage|sessionStorage|indexedDB/);
  assert.match(tray, /if \(domain === 'mechanical' && side === 'left'\) \{/, 'the mechanical left tray stays the only branch');
});

test('the active-tool panel reuses existing catalog keys and adds no strings', async () => {
  const component = await readModule(COMPONENT);
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const keys = [...new Set([...component.matchAll(/t\('([^']+)'(?=[,)])/g)].map(match => match[1]))].sort();
  assert.deepEqual(keys, [
    'mechanical.panel.properties',
    'tool.open_ended',
    'tool.points',
    'tool.prompt.cancel',
    'tool.prompt.confirm',
  ]);
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
  }
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
});

test('the active-tool stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);

  assert.ok(rules.length > 0, 'the stylesheet has rules');
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(SCOPE),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }

  blockFor(css, `${SCOPE} .mechanical-tool-property`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__header`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__title`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__actions`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__action`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__confirm`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__cancel`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__rows`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__row`);
  blockFor(css, `${SCOPE} .mechanical-tool-property__prompts`);
  const headerBody = blockFor(css, `${SCOPE} .mechanical-tool-property__header`);
  assert.match(headerBody, /display:\s*flex/);
  assert.match(headerBody, /align-items:\s*center/);
  assert.match(headerBody, /gap:\s*6px/);
  const titleBody = blockFor(css, `${SCOPE} .mechanical-tool-property__title`);
  assert.match(titleBody, /flex:\s*1 1 auto/);
  assert.match(titleBody, /min-width:\s*0/);
  const actionBody = blockFor(css, `${SCOPE} .mechanical-tool-property__action`);
  assert.match(actionBody, /width:\s*24px/);
  assert.match(actionBody, /height:\s*24px/);
  assert.match(actionBody, /border:\s*0/);
  assert.match(actionBody, /background:\s*transparent/);
  assert.match(blockFor(css, `${SCOPE} .mechanical-tool-property__confirm`), /color:\s*var\(--ok\)/);
  assert.match(blockFor(css, `${SCOPE} .mechanical-tool-property__cancel`), /color:\s*var\(--danger\)/);
  assert.match(
    blockFor(css, `${SCOPE} .mechanical-tool-property__action:focus-visible`),
    /outline:\s*1px solid var\(--focus\)/,
  );
  assert.match(
    blockFor(css, `${SCOPE} .mechanical-tool-property__action:disabled`),
    /opacity:\s*0\.45/,
  );
  const hover = scopedRules(css).find(rule =>
    rule.selector.includes('.mechanical-tool-property__confirm:hover:not(:disabled)') &&
    rule.selector.includes('.mechanical-tool-property__cancel:hover:not(:disabled)'));
  assert.ok(hover, 'confirm and cancel share the scoped hover rule');
  assert.match(hover.body, /background:\s*var\(--hover\)/);
  const clean = stripComments(css);
  assert.ok(!/^\s*:root\s*\{/m.test(clean), 'no bare root block');
  assert.doesNotMatch(clean, /@(media|supports|import|font-face|keyframes|layer)\b/);
  assert.match(clean, /\.mechanical-tool-property__row \.status-stepper/, 'the shared parameter chip is reused');
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(|data:image/i);
  assert.doesNotMatch(css, /未实现|尚未实现|not implemented|\bpending\b|\bhost\b|\bplaceholder\b|2026|2027/i);
});

test('the active-tool PropertyManager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalToolPropertyManager.tsx', await readModule(COMPONENT)],
    ['mechanical-tool-property.css', await readModule(CSS)],
    ['tool-manager-transition.ts', await readModule(TRANSITION)],
    ['MechanicalPropertyManager.tsx', await readModule(PM)],
    ['DomainTray.tsx', await readModule(TRAY)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
