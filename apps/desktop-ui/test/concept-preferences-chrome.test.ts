// Concept Preferences window chrome and General page split structure.
//
// The title bar, category sidebar, footer and General page are presentational
// modules. The window keeps every piece of shared state (draft, baseline, load
// phase and error, busy, focus refs, write plan/settle, confirmed theme apply,
// Escape/backdrop and page keyboard navigation) and passes props/callbacks
// down. This suite pins the named exports, one-way imports, callback ownership,
// line budgets and unbranded wording.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the Preferences chrome exports the title bar, sidebar and footer, and the window renders them', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const general = await readModule('domains/concept/ConceptPreferencesGeneralPage.tsx');
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');

  // The dialog host still reaches the window through its named export.
  assert.match(host, /import \{ ConceptPreferencesDialog \} from '\.\/ConceptPreferencesDialog\.tsx';/);
  assert.match(host, /<ConceptPreferencesDialog \/>/);
  assert.match(dialog, /export function ConceptPreferencesDialog\(\)/);
  assert.match(dialog, /if \(!open\) return null;/);

  for (const name of [
    'ConceptPreferencesTitleBar',
    'ConceptPreferencesSidebar',
    'ConceptPreferencesFooter',
  ]) {
    assert.match(chrome, new RegExp(`export function ${name}\\(`), `${name} is a named chrome export`);
    assert.match(dialog, new RegExp(`<${name}`), `${name} stays rendered by the window`);
  }
  assert.match(
    dialog,
    /import \{\s*ConceptPreferencesFooter,\s*ConceptPreferencesSidebar,\s*ConceptPreferencesTitleBar,\s*\} from '\.\/ConceptPreferencesChrome\.tsx';/,
  );
  assert.match(dialog, /<ConceptPreferencesTitleBar t=\{t\} busy=\{busy\} onClose=\{closeConceptPreferencesDialog\} \/>/);
  assert.match(
    dialog,
    /<ConceptPreferencesSidebar[\s\S]*?pages=\{pages\}[\s\S]*?page=\{page\}[\s\S]*?onPageRef=\{\(id, node\) => \{ pageRefs\.current\[id\] = node; \}\}[\s\S]*?onSelect=\{selectConceptPreferencesPage\}[\s\S]*?onKeyDown=\{onPageKeyDown\}[\s\S]*?\/>/,
  );
  assert.match(
    dialog,
    /<ConceptPreferencesFooter[\s\S]*?busy=\{busy\}[\s\S]*?onConfirm=\{\(\) => \{ void confirm\(\); \}\}[\s\S]*?onCancel=\{closeConceptPreferencesDialog\}[\s\S]*?\/>/,
  );

  // The chrome keeps the measured structure, keys, aria and disabled states.
  assert.match(chrome, /<header className="concept-preferences__titlebar">/);
  assert.match(chrome, /<Icon name="app" size=\{16\} \/>/);
  assert.match(chrome, /<Icon name="close" size=\{14\} \/>/);
  assert.match(chrome, /id="concept-preferences-title"/);
  assert.match(chrome, /aria-label=\{t\('concept\.preferences\.close'\)\}/);
  assert.match(chrome, /title=\{t\('concept\.preferences\.close'\)\}/);
  assert.match(chrome, /<nav className="concept-preferences__sidebar" aria-label=\{t\('concept\.preferences\.pages_label'\)\}>/);
  assert.match(chrome, /concept-preferences__page\$\{page === entry\.id \? ' is-selected' : ''\}/);
  assert.match(chrome, /aria-current=\{page === entry\.id \? 'page' : undefined\}/);
  assert.match(chrome, /onClick=\{\(\) => onSelect\(entry\.id\)\}/);
  assert.match(chrome, /onKeyDown=\{event => onKeyDown\(event, entry\.id\)\}/);
  assert.match(chrome, /<footer className="concept-preferences__footer">/);
  assert.match(chrome, /concept-preferences__button--default/);
  assert.match(chrome, /concept-preferences__button--cancel/);
  assert.match(chrome, /t\('concept\.preferences\.ok'\)/);
  assert.match(chrome, /t\('concept\.preferences\.cancel'\)/);
  assert.match(chrome, /onClick=\{onConfirm\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(chrome, /disabled=\{busy\}/);

  // General is its own presentational module rendered by the page switch.
  assert.match(general, /export function ConceptPreferencesGeneralPage\(/);
  assert.match(
    pageContent,
    /import \{ ConceptPreferencesGeneralPage \} from '\.\/ConceptPreferencesGeneralPage\.tsx';/,
  );
  assert.match(
    pageContent,
    /case 'general':\s*\n\s*return \(\s*\n\s*<ConceptPreferencesGeneralPage[\s\S]*?onRecoverySecondsText=\{controls\.onRecoverySecondsText\}[\s\S]*?onAutoSave=\{controls\.onAutoSave\}[\s\S]*?onFormatNotice=\{controls\.onFormatNotice\}[\s\S]*?\/>/,
  );
  assert.doesNotMatch(dialog, /function GeneralPage\(/, 'General is no longer defined inside the window');
});

test('the Preferences chrome and General page only import presentational dependencies', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const general = await readModule('domains/concept/ConceptPreferencesGeneralPage.tsx');

  const chromeImports = [...chrome.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(chromeImports)].sort(),
    ['../../i18n.ts', '../../icons.tsx', './preferences-dialog.ts', 'react'],
    'the chrome imports only React, the icon set, the translator type and the page-id type',
  );
  const generalImports = [...general.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(generalImports)].sort(),
    ['../../i18n.ts', './ConceptPreferencesStaticPages.tsx', './preferences-draft.ts', 'react'],
    'General imports only React, the translator type, the draft helpers and the shared rows',
  );
  for (const source of [chrome, general]) {
    for (const match of source.matchAll(/from ['"]([^'"]+)['"]/g)) {
      if (match[1].startsWith('.')) assert.match(match[1], /\.(ts|tsx)$/, 'relative imports keep explicit extensions');
    }
  }

  // Neither new module can reach back into the window, the shell, the host or
  // any storage; the window owns the shared state and the actions.
  for (const [name, source] of [
    ['ConceptPreferencesChrome.tsx', chrome],
    ['ConceptPreferencesGeneralPage.tsx', general],
  ]) {
    for (const forbidden of [
      'ConceptPreferencesDialog',
      'closeConceptPreferencesDialog',
      'selectConceptPreferencesPage',
      'conceptPreferencesDialogPage',
      'subscribeConceptPreferencesDialog',
      'useState',
      'useEffect',
      'useRef',
      'useSyncExternalStore',
      'useShell',
      'useI18n',
      'invoke(',
      'readSettings',
      'writeSetting',
      'settleConceptPreferencesSettings',
      'applyConfirmedTheme',
      'localStorage',
      'sessionStorage',
      'createPortal',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not own ${forbidden}`);
    }
  }
  for (const helper of [
    'preferences-dialog.ts',
    'preferences-draft.ts',
    'preferences-draft-settings.ts',
    'preferences-settings.ts',
  ]) {
    const source = await readModule(`domains/concept/${helper}`);
    assert.ok(!source.includes('ConceptPreferencesChrome'), `no cycle back from ${helper}`);
    assert.ok(!source.includes('ConceptPreferencesGeneralPage'), `no cycle back from ${helper}`);
  }
  assert.ok(!chrome.includes('ConceptPreferencesGeneralPage'), 'chrome and General stay independent');
  assert.ok(!general.includes('ConceptPreferencesChrome'), 'General and chrome stay independent');

  // The dialog state hook keeps every shared state owner and commit/cancel
  // path; the window keeps the render-only backdrop close.
  for (const needle of [
    'const [draft, setDraft] = useState<ConceptPreferencesDraft>',
    'const [baseline, setBaseline] = useState<ConceptPreferencesSettings | null>(null);',
    "const [loadPhase, setLoadPhase] = useState<'loading' | 'ready' | 'failed'>('loading');",
    'const [loadError, setLoadError] = useState<string | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
    'const pageRefs = useRef<Partial<Record<PageId, HTMLButtonElement | null>>>({});',
    'const statusErrorRef = useRef<string | null>(null);',
    'async function confirm(): Promise<void> {',
    'function resetWorkspace(): void {',
    'readSettings(invoke)',
    'writeSetting(invoke, write.key, write.value)',
    'settleConceptPreferencesSettings(invoke, planned.writes)',
    'applyConceptPreferencesToolbarDraft(draft)',
    'applyConfirmedTheme(settled.settings.theme)',
    "if (event.key !== 'Escape'",
    'pageRefs.current[page]?.focus()',
  ]) {
    assert.ok(hook.includes(needle), `the dialog state hook keeps ${needle}`);
  }
  assert.ok(
    dialog.includes('if (event.target === event.currentTarget && !busy) closeConceptPreferencesDialog();'),
    'the window keeps the backdrop close',
  );
});

test('the split Preferences modules stay under their line budgets and reuse existing copy', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const general = await readModule('domains/concept/ConceptPreferencesGeneralPage.tsx');

  const dialogLines = dialog.split('\n').length;
  assert.ok(dialogLines < 220, `the window drops below 220 lines (got ${dialogLines})`);
  assert.ok(dialogLines >= 100, `the window keeps the rendered markup and notices (got ${dialogLines})`);
  const hookLines = hook.split('\n').length;
  assert.ok(hookLines < 1000, `the dialog state hook stays under the code-file ceiling (got ${hookLines})`);
  assert.ok(hookLines >= 300, `the dialog state hook keeps the shared state and page callbacks (got ${hookLines})`);
  assert.ok(pageContent.split('\n').length < 1000, 'the page content stays under the code-file ceiling');
  assert.ok(chrome.split('\n').length < 1000, 'the chrome stays under the code-file ceiling');
  assert.ok(general.split('\n').length < 1000, 'General stays under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptPreferencesDialog.tsx', dialog],
    ['useConceptPreferencesDialog.ts', hook],
    ['ConceptPreferencesPageContent.tsx', pageContent],
    ['ConceptPreferencesChrome.tsx', chrome],
    ['ConceptPreferencesGeneralPage.tsx', general],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains wording that must stay out of the UI`);
  }

  const keyPattern = /concept\.preferences\.[a-z0-9_.]+/g;
  const keys = new Set([
    ...[...chrome.matchAll(keyPattern)].map(match => match[0]),
    ...[...general.matchAll(keyPattern)].map(match => match[0]),
    ...[...hook.matchAll(keyPattern)].map(match => match[0]),
  ]);
  assert.ok(keys.size > 0, 'the new modules keep using the Preferences catalog');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.ok(catalog[key], `${locale} is missing ${key}`);
    }
  }
});
