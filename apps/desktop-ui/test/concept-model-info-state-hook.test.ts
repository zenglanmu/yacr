// Concept Model Info dialog state hook split (round 198).
//
// The Model Info window keeps the overlay, title bar, sidebar/page wiring,
// `renderPage` and the editable Units draft/busy/error state; the shared open
// and active category subscriptions, tab refs, focus/Escape effect, category
// keyboard navigation, host status reads, resolved views and Purge/Audit
// actions live in `useModelInfoDialog.ts`. This suite pins the hook export and
// call placement, the exact import set, the no-cycle rule, the state and effect
// ownership, the action ordering, the line budgets and the absence of new copy,
// storage, IPC or stylesheets.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const DIALOG = 'domains/concept/ConceptModelInfoDialog.tsx';
const HOOK = 'domains/concept/useModelInfoDialog.ts';
const CODE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the state hook owns the dialog state and the window imports and uses it once', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  assert.match(hook, /export function useModelInfoDialog\(/);
  assert.equal(
    (hook.match(/export function useModelInfoDialog\b/g) ?? []).length,
    1,
    'the state hook is exported once',
  );
  assert.match(hook, /export interface ModelInfoPageInputs\b/);
  assert.ok(
    !dialog.includes('export function useModelInfoDialog('),
    'the window does not redefine the hook',
  );

  // The public window export and the mount chain stay unchanged.
  assert.match(dialog, /export function ConceptModelInfoDialog\(\)/);
  assert.equal(
    (dialog.match(/export function ConceptModelInfoDialog\b/g) ?? []).length,
    1,
    'the window exports its entry once',
  );
  assert.doesNotMatch(dialog, /export function ConceptModelInfoDialog\([^)]/, 'the entry keeps no props');
  const shell = await readModule('shell/ShellChrome.tsx');
  assert.match(shell, /import \{ ConceptDialogs \} from '\.\.\/domains\/concept\/ConceptToolbarsDialog\.tsx';/);
  assert.match(shell, /<ConceptDialogs \/>/);
  const dialogs = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(dialogs, /import \{ ConceptModelInfoDialog \} from '\.\/ConceptModelInfoDialog\.tsx';/);
  assert.match(dialogs, /<ConceptModelInfoDialog \/>/);

  // The window imports both the hook and its page-input type by name and calls
  // the hook exactly once, unconditionally, before the open gate.
  assert.ok(dialog.includes("import { useModelInfoDialog } from './useModelInfoDialog.ts';"));
  assert.ok(dialog.includes("import type { ModelInfoPageInputs } from './useModelInfoDialog.ts';"));
  assert.equal(dialog.split('useModelInfoDialog(').length - 1, 1, 'one hook call site');
  assert.equal(
    (dialog.match(/from '\.\/useModelInfoDialog\.ts'/g) ?? []).length,
    2,
    'value and type imports from the hook module',
  );
  assert.ok(dialog.includes('const model = useModelInfoDialog();'));
  assert.ok(
    dialog.includes('const { t, open, active, registerTab, onCategoryKeyDown } = model;'),
  );
  assert.ok(
    dialog.indexOf('const model = useModelInfoDialog();') <
      dialog.indexOf('if (!open) return null;'),
    'the hook runs before the open gate',
  );
  assert.ok(dialog.includes('{renderPage(active, model)}'));
  assert.ok(dialog.includes('<ConceptModelInfoSidebar'));
  assert.ok(dialog.includes('registerTab={registerTab}'));
  assert.ok(dialog.includes('onSelect={selectConceptModelInfoCategory}'));
  assert.ok(dialog.includes('onKeyDown={onCategoryKeyDown}'));
  assert.ok(dialog.includes("import './concept-model-info.css';"), 'the window keeps the stylesheet');
  assert.ok(!hook.includes('.css'), 'the hook imports no stylesheet');
});

test('the hook imports only React, the shared contexts and the existing dialog helpers without cycles', async () => {
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    '../../context.ts',
    '../../i18n.ts',
    './model-info-credits.ts',
    './model-info-dialog.ts',
    './model-info-rendering.ts',
    './model-info.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect imports');
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.ok(hook.includes("import { useEffect, useRef, useSyncExternalStore } from 'react';"));
  assert.ok(hook.includes("import type { KeyboardEvent as ReactKeyboardEvent } from 'react';"));
  assert.ok(hook.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(hook.includes("import type { Translator } from '../../i18n.ts';"));
  assert.ok(hook.includes("import { modelInfoCredits } from './model-info-credits.ts';"));
  assert.ok(hook.includes("import { modelInfoRendering } from './model-info-rendering.ts';"));

  // The hook never imports the window back or renders a page module.
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptModelInfoDialog[^'"]*['"]/);
  assert.ok(!hook.includes('ConceptModelInfoDialog.tsx'));
  for (const page of [
    'ConceptModelInfoFilePage.tsx',
    'ConceptModelInfoComponentsPage.tsx',
    'ConceptModelInfoCreditsPage.tsx',
    'ConceptModelInfoDimensionsPage.tsx',
    'ConceptModelInfoRenderingPage.tsx',
    'ConceptModelInfoStatisticsPage.tsx',
    'ConceptModelInfoTextPage.tsx',
    'ConceptModelInfoUnitsPage.tsx',
    'ConceptModelInfoStaticPages.tsx',
    'ConceptModelInfoSidebar.tsx',
  ]) {
    assert.ok(!hook.includes(page), `the hook does not import ${page}`);
  }

  // No helper, store, dialog, view, page, layout or portal module imports the
  // hook; only the window does.
  for (const file of [
    'domains/concept/model-info.ts',
    'domains/concept/model-info-dialog.ts',
    'domains/concept/model-info-credits.ts',
    'domains/concept/model-info-rendering.ts',
    'domains/concept/model-info-units.ts',
    'domains/concept/model-info-file.ts',
    'domains/concept/model-info-components.ts',
    'domains/concept/model-info-styles.ts',
    'domains/concept/ConceptModelInfoControls.tsx',
    'domains/concept/ConceptModelInfoStaticPages.tsx',
    'domains/concept/ConceptModelInfoSidebar.tsx',
    'domains/concept/ConceptModelInfoUnitsPage.tsx',
    'domains/concept/ConceptModelInfoFilePage.tsx',
    'domains/concept/ConceptModelInfoComponentsPage.tsx',
    'domains/concept/ConceptModelInfoCreditsPage.tsx',
    'domains/concept/ConceptModelInfoRenderingPage.tsx',
    'domains/concept/ConceptModelInfoStatisticsPage.tsx',
    'domains/concept/ConceptModelInfoDimensionsPage.tsx',
    'domains/concept/ConceptModelInfoTextPage.tsx',
    'domains/concept/concept-model-info.css',
    'domains/concept/ConceptToolbarsDialog.tsx',
    'shell/ShellChrome.tsx',
    'context.ts',
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('useModelInfoDialog'), `${file}: no cycle to the state hook`);
  }
  assert.ok((await readModule(DIALOG)).includes('useModelInfoDialog'));
});

test('the hook owns the state, refs, subscriptions and derived page inputs with the original shapes', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  for (const needle of [
    'export interface ModelInfoPageInputs {',
    'readonly t: Translator;',
    'readonly status: ModelInfoStatusSource | null;',
    'readonly fileSource: ModelInfoFileSource | null;',
    'readonly credits: ModelInfoCreditsView;',
    'readonly rendering: ModelInfoRenderingView;',
    'readonly statisticsRows: readonly ModelInfoStatRow[];',
    'readonly purgeAdmitted: boolean;',
    'readonly purgeTitle: string;',
    'readonly auditAdmitted: boolean;',
    'readonly auditTitle: string;',
    'readonly runPurge: () => void;',
    'readonly runAudit: () => void;',
    'const open = useSyncExternalStore(',
    'const active = useSyncExternalStore(',
    'conceptModelInfoDialogOpen,',
    'conceptModelInfoDialogCategory,',
    'subscribeConceptModelInfoDialog,',
    'const activeRef = useRef<ConceptModelInfoCategoryId>(active);',
    'activeRef.current = active;',
    'const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({',
    'const EMPTY_TAB_REFS: Record<ConceptModelInfoCategoryId, HTMLButtonElement | null> = {',
    'function focusCategory(index: number): void {',
    'function onCategoryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {',
    'function registerTab(id: ConceptModelInfoCategoryId, node: HTMLButtonElement | null): void {',
    'const status = shell.status as unknown as ModelInfoStatusSource | null;',
    'const fileSource: ModelInfoFileSource = {',
    'documentLabel: shell.documentLabel ?? status?.documentLabel ?? null,',
    'documentProperties: status?.documentProperties ?? null,',
    'const credits = modelInfoCredits({',
    'const rendering = modelInfoRendering({',
    'const statisticsRows = modelInfoStatistics(status);',
    "const purgeAdmitted = shell.canCommand('PURGE');",
    'const purgeTitle = purgeAdmitted',
    "const auditAdmitted = shell.canCommand('AUDIT');",
    'const auditTitle = auditAdmitted',
    'function runPurge(): void {',
    'function runAudit(): void {',
    'return {',
    't,',
    'open,',
    'active,',
    'registerTab,',
    'onCategoryKeyDown,',
    'status,',
    'fileSource,',
    'credits,',
    'rendering,',
    'statisticsRows,',
    'purgeAdmitted,',
    'purgeTitle,',
    'runPurge,',
    'auditAdmitted,',
    'auditTitle,',
    'runAudit,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The hook owns the store subscriptions, the focus/Escape effect and every
  // host read/action; the window keeps only the Units draft state.
  for (const forbidden of ['useEffect', 'useRef', 'useSyncExternalStore']) {
    assert.ok(!dialog.includes(forbidden), `the window no longer owns ${forbidden}`);
  }
  for (const needle of ['subscribeConceptModelInfoDialog', 'conceptModelInfoDialogOpen', 'conceptModelInfoDialogCategory']) {
    assert.ok(!dialog.includes(needle), `the window does not subscribe directly: ${needle}`);
  }
  assert.equal(
    (dialog.match(/const \[[^\]]+\] = useState/g) ?? []).length,
    3,
    'the window keeps exactly the three Units state hooks',
  );
  assert.equal(hook.includes('useState'), false, 'the hook keeps no local state');

  // The Units draft/busy/error flow and the awaiting UNITS funnel stay in the
  // window; the hook only receives the resolved status and never submits.
  for (const forbidden of [
    'unitsDraft',
    'modelInfoUnitsPlan',
    'modelInfoUnitsDraft',
    'modelInfoUnitsEditable',
    'modelInfoUnitsApplyDisabled',
    'submitCommand',
  ]) {
    assert.ok(!hook.includes(forbidden), `the hook does not own the Units flow: ${forbidden}`);
  }
});

test('the hook keeps the focus, deep-link and command ordering without new effects or copy', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  const at = (needle: string) => {
    const index = hook.indexOf(needle);
    assert.ok(index >= 0, `missing ${needle}`);
    return index;
  };

  // The two store subscriptions come before the refs, then the single effect.
  assert.ok(at('const open = useSyncExternalStore(') < at('const active = useSyncExternalStore('));
  assert.ok(at('const active = useSyncExternalStore(') < at('const activeRef = useRef<ConceptModelInfoCategoryId>(active);'));
  assert.ok(at('const activeRef = useRef<ConceptModelInfoCategoryId>(active);') < at('const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({'));
  assert.ok(at('const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({') < at('useEffect(() => {'));
  assert.equal((hook.match(/useEffect\(\(\) => \{/g) ?? []).length, 1, 'one focus/Escape effect');
  assert.equal((hook.match(/window\.addEventListener\('keydown', onKeyDown, true\);/g) ?? []).length, 1);
  assert.equal((hook.match(/window\.removeEventListener\('keydown', onKeyDown, true\);/g) ?? []).length, 1);
  assert.equal((hook.match(/previous\.focus\(\)/g) ?? []).length, 1);
  assert.ok(hook.includes('}, [open]);'), 'the effect still depends only on the open flag');

  // Open focus/Escape: focus the active tab before installing the listener,
  // close on Escape capture, and return focus to the opener in cleanup.
  const effectStart = hook.indexOf('useEffect(() => {');
  const effectEnd = hook.indexOf('\n  }, [open]);', effectStart);
  assert.ok(effectEnd > effectStart);
  const effect = hook.slice(effectStart, effectEnd);
  for (const needle of [
    'if (!open) return;',
    'const previous = document.activeElement;',
    'tabRefs.current[activeRef.current]?.focus();',
    "if (event.key !== 'Escape' || event.isComposing) return;",
    'event.preventDefault();',
    'event.stopPropagation();',
    'closeConceptModelInfoDialog();',
    'window.addEventListener(\'keydown\', onKeyDown, true);',
    'window.removeEventListener(\'keydown\', onKeyDown, true);',
    'if (previous instanceof HTMLElement && previous.isConnected) previous.focus();',
  ]) {
    assert.ok(effect.includes(needle), needle);
  }
  assert.ok(
    effect.indexOf('tabRefs.current[activeRef.current]?.focus();') <
      effect.indexOf('window.addEventListener'),
    'focus moves into the window before the key listener is installed',
  );
  assert.ok(
    effect.indexOf('window.removeEventListener') < effect.indexOf('previous.focus();'),
    'the listener is removed before focus returns to the opener',
  );

  // Tab navigation wraps through the shared category store, then focuses the
  // selected tab; the store write happens first.
  assert.ok(
    at('selectConceptModelInfoCategory(next.id);') <
      at('tabRefs.current[next.id]?.focus();'),
    'the category is selected before its tab is focused',
  );
  for (const needle of [
    "event.key === 'ArrowDown' || event.key === 'ArrowRight'",
    "event.key === 'ArrowUp' || event.key === 'ArrowLeft'",
    "event.key === 'Home'",
    "event.key === 'End'",
    'const count = CONCEPT_MODEL_INFO_CATEGORIES.length;',
    'const next = CONCEPT_MODEL_INFO_CATEGORIES[(index + count) % count];',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // Purge and Audit still gate on admission, close the window first and then
  // run the shared command once each.
  for (const [name, command] of [['runPurge', 'PURGE'], ['runAudit', 'AUDIT']]) {
    const start = hook.indexOf(`function ${name}(): void {`);
    assert.ok(start >= 0, `${name} must exist`);
    const end = hook.indexOf('\n  }', start);
    assert.ok(end > start, `${name} must be a complete function`);
    const body = hook.slice(start, end);
    assert.ok(body.includes(`if (!shell.canCommand('${command}')) return;`));
    assert.ok(
      body.indexOf('closeConceptModelInfoDialog();') <
        body.indexOf(`shell.runCommand('${command}');`),
      `${name} closes the window before running`,
    );
    assert.equal((hook.match(new RegExp(`runCommand\\('${command}'\\)`, 'g')) ?? []).length, 1);
  }

  // The window still gates on the returned open flag and keeps the backdrop,
  // close button and sidebar wiring from the hook.
  assert.ok(dialog.includes('if (!open) return null;'));
  assert.ok(dialog.includes('if (event.target === event.currentTarget) closeConceptModelInfoDialog();'));
  assert.ok(dialog.includes('onClick={closeConceptModelInfoDialog}'));
  assert.ok(dialog.includes('active={active}'));
  assert.ok(dialog.includes('registerTab={registerTab}'));
  assert.ok(dialog.includes('onSelect={selectConceptModelInfoCategory}'));
  assert.ok(dialog.includes('onKeyDown={onCategoryKeyDown}'));

  // No new copy, IPC, storage, stylesheet or portal is introduced by the hook.
  const hookKeys = [
    ...new Set([...hook.matchAll(/'((?:concept\.model_info|units_dialog)\.[a-z_.]+)'/g)].map(match => match[1])),
  ].sort();
  assert.deepEqual(hookKeys, [
    'concept.model_info.statistics.audit_hint',
    'concept.model_info.statistics.purge_hint',
    'concept.model_info.unavailable',
    'units_dialog.no_document',
  ]);
  for (const forbidden of [
    'invoke(',
    '@tauri-apps',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'fetch(',
    'XMLHttpRequest',
    'createPortal',
  ]) {
    assert.ok(!hook.includes(forbidden), `the hook adds no ${forbidden}`);
  }
  assert.equal(
    (hook.match(/export function /g) ?? []).length,
    1,
    'the hook exports no component besides the hook',
  );
});

test('both split files stay in the line band, unbranded and CJK-free', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const dialogLines = physicalLines(dialog);
  const hookLines = physicalLines(hook);
  assert.ok(dialogLines >= 180, `dialog has ${dialogLines} lines, expected >= 180`);
  assert.ok(dialogLines <= 280, `dialog has ${dialogLines} lines, expected <= 280`);
  assert.ok(hookLines >= 120, `hook has ${hookLines} lines, expected >= 120`);
  assert.ok(hookLines < 1000, `hook has ${hookLines} lines`);
  for (const [name, source] of [
    ['ConceptModelInfoDialog.tsx', dialog],
    ['useModelInfoDialog.ts', hook],
  ]) {
    assert.doesNotMatch(source, CODE_BANNED, `${name} contains wording that must stay out of the UI`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
});
