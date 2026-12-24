// Concept Preferences page routing split structure (round 184).
//
// The page switch and the Compatibility page live in their own presentational
// module. The window keeps every shared state owner, the read/write/settle
// path, the theme apply, the reset action, the focus refs and the page order,
// and only passes the draft, the flags and the staging callbacks down. This
// suite pins the named exports, the one-way import, the exact import set, the
// display-only boundary, the state ownership and the line budgets.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const CONTENT = 'domains/concept/ConceptPreferencesPageContent.tsx';
const DIALOG = 'domains/concept/ConceptPreferencesDialog.tsx';
const PAGE_MODULES = [
  'domains/concept/ConceptPreferencesDrawingPage.tsx',
  'domains/concept/ConceptPreferencesFilesPage.tsx',
  'domains/concept/ConceptPreferencesGeneralPage.tsx',
  'domains/concept/ConceptPreferencesGraphicsPage.tsx',
  'domains/concept/ConceptPreferencesStaticPages.tsx',
  'domains/concept/ConceptShortcutsPage.tsx',
  'domains/concept/ConceptWorkspacePage.tsx',
];
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the page content module exposes the named component and the window renders it', async () => {
  const content = await readModule(CONTENT);
  const dialog = await readModule(DIALOG);
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');

  assert.match(content, /export function ConceptPreferencesPageContent\(/);
  assert.match(content, /export interface PreferencesPageControls \{/);
  assert.match(dialog, /import \{ ConceptPreferencesPageContent \} from '\.\/ConceptPreferencesPageContent\.tsx';/);
  assert.match(hook, /import type \{ PreferencesPageControls \} from '\.\/ConceptPreferencesPageContent\.tsx';/);
  assert.match(
    dialog,
    /<ConceptPreferencesPageContent page=\{page\} t=\{t\} draft=\{draft\} controls=\{controls\} \/>/,
  );

  // The window keeps the named entry and the page switch is gone from it.
  assert.match(dialog, /export function ConceptPreferencesDialog\(\)/);
  assert.doesNotMatch(dialog, /function renderPage\(/);
  assert.doesNotMatch(dialog, /function CompatibilityPage\(/);
  assert.doesNotMatch(dialog, /switch \(page\)/);
  for (const name of [
    'ConceptPreferencesDrawingPage',
    'ConceptPreferencesFilesPage',
    'ConceptPreferencesGeneralPage',
    'ConceptPreferencesGraphicsPage',
    'ConceptPreferencesStaticPages',
    'ConceptShortcutsPage',
    'ConceptWorkspacePage',
  ]) {
    assert.ok(!dialog.includes(`import { ${name}`), `${name} is no longer imported by the window`);
  }
  assert.ok(dialog.includes("<ConceptPreferencesPageContent"), 'the window mounts the page content component');
});

test('the page switch keeps every branch in the documented order with its original wiring', async () => {
  const content = await readModule(CONTENT);
  const pages = await readModule('domains/concept/ConceptPreferencesStaticPages.tsx');

  const branches = [...content.matchAll(/case '([a-z]+)':/g)].map(match => match[1]);
  assert.deepEqual(branches, [
    'accessibility',
    'applications',
    'compatibility',
    'drawing',
    'files',
    'general',
    'graphics',
    'shortcuts',
    'template',
    'workspace',
  ]);

  assert.match(pages, /export function AccessibilityPage\(/);
  assert.match(pages, /export function ApplicationsPage\(/);
  assert.match(pages, /export function TemplatePage\(/);
  assert.match(pages, /export function DisabledCheck\(/);
  assert.match(pages, /export function unavailable\(/);
  assert.match(content, /function CompatibilityPage\(/);
  assert.match(content, /concept\.preferences\.compatibility\.invert_wheel_hint/);
  assert.match(content, /onChange=\{event => onZoomWheel\(event\.target\.checked\)\}/);
  assert.match(content, /case 'compatibility':\s*\n\s*return \(\s*\n\s*<CompatibilityPage/);
  assert.match(content, /case 'shortcuts': return <ConceptShortcutsPage t=\{t\} \/>;/);
  assert.match(content, /case 'template': return <TemplatePage t=\{t\} \/>;/);

  const mounts = [
    ['ConceptPreferencesDrawingPage', 1],
    ['ConceptPreferencesFilesPage', 1],
    ['ConceptPreferencesGeneralPage', 1],
    ['ConceptPreferencesGraphicsPage', 1],
    ['ConceptShortcutsPage', 1],
    ['ConceptWorkspacePage', 1],
    ['AccessibilityPage', 1],
    ['ApplicationsPage', 1],
    ['TemplatePage', 1],
    ['CompatibilityPage', 1],
  ];
  for (const [name, count] of mounts) {
    assert.equal(content.split(`<${name}`).length - 1, count, `${name} keeps its render site`);
  }

  // Every control forwarded to the pages comes from the controls prop.
  for (const needle of [
    'busy={controls.busy}',
    'settingsReady={controls.settingsReady}',
    'onZoomWheel={controls.onZoomWheel}',
    'onGrid={controls.onGrid}',
    'onCrosshairSizeText={controls.onCrosshairSizeText}',
    'onPickboxSizeText={controls.onPickboxSizeText}',
    'onAxes={controls.onAxes}',
    'onSelectionHighlight={controls.onSelectionHighlight}',
    'onSnapHints={controls.onSnapHints}',
    'onSnapEnabled={controls.onSnapEnabled}',
    'onHoverPreview={controls.onHoverPreview}',
    'onApertureSizeText={controls.onApertureSizeText}',
    'onGripSizeText={controls.onGripSizeText}',
    'onGripObjLimitText={controls.onGripObjLimitText}',
    'onSnapSpacingText={controls.onSnapSpacingText}',
    'onLeftDragPans={controls.onLeftDragPans}',
    'onOrbitPoleMode={controls.onOrbitPoleMode}',
    'onOrbitSensitivityText={controls.onOrbitSensitivityText}',
    'onPinchPanDeadzoneText={controls.onPinchPanDeadzoneText}',
    'onPinchZoomDeadzoneText={controls.onPinchZoomDeadzoneText}',
    'onPinchSwitchChannel={controls.onPinchSwitchChannel}',
    'canPick={controls.canPick}',
    'onSupportPaths={controls.onSupportPaths}',
    'onFontsDirOverride={controls.onFontsDirOverride}',
    'onRefPathType={controls.onRefPathType}',
    'onPdfIncludeLayers={controls.onPdfIncludeLayers}',
    'onImportMaxMeshEdgesText={controls.onImportMaxMeshEdgesText}',
    'onRecoverySecondsText={controls.onRecoverySecondsText}',
    'onAutoSave={controls.onAutoSave}',
    'onFormatNotice={controls.onFormatNotice}',
    'onWgpuBackend={controls.onWgpuBackend}',
    'onMsaaMode={controls.onMsaaMode}',
    'onGpuStorageDisabled={controls.onGpuStorageDisabled}',
    'onGpuBudgetPercentText={controls.onGpuBudgetPercentText}',
    'onLargeToolIcons={controls.onLargeToolIcons}',
    'onTheme={controls.onTheme}',
    'onBackgroundModelText={controls.onBackgroundModelText}',
    'onBackgroundPaperText={controls.onBackgroundPaperText}',
    'onNavbarVisible={controls.onNavbarVisible}',
    'onViewCubeIn2d={controls.onViewCubeIn2d}',
    'onViewCubeIn3d={controls.onViewCubeIn3d}',
    'onReset={controls.onReset}',
  ]) {
    assert.ok(content.includes(needle), needle);
  }
});

test('the controls interface matches the window builder and forwards every field', async () => {
  const content = await readModule(CONTENT);
  const dialog = await readModule(DIALOG);
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');

  const interfaceStart = content.indexOf('export interface PreferencesPageControls {');
  const interfaceEnd = content.indexOf('}\n\nexport function ConceptPreferencesPageContent');
  assert.ok(interfaceStart > 0 && interfaceEnd > interfaceStart, 'the controls interface is bounded');
  const fields = [...content.slice(interfaceStart, interfaceEnd).matchAll(/readonly ([A-Za-z]+):/g)]
    .map(match => match[1]);
  assert.ok(fields.length > 30, `the controls interface keeps every field (${fields.length})`);
  for (const required of ['busy', 'settingsReady', 'canPick', 'onZoomWheel', 'onReset', 'onTheme']) {
    assert.ok(fields.includes(required), `controls interface keeps ${required}`);
  }

  const builderStart = hook.indexOf('const controls: PreferencesPageControls = {');
  const builderEnd = hook.indexOf('\n  };', builderStart);
  assert.ok(builderStart > 0 && builderEnd > builderStart, 'the dialog state hook keeps the controls builder');
  const builder = hook.slice(builderStart, builderEnd);
  for (const field of fields) {
    assert.ok(content.includes(`controls.${field}`), `the page content forwards ${field}`);
    assert.match(builder, new RegExp(`\\b${field}(?::|,)`), `the dialog state hook builds ${field}`);
  }
  assert.match(hook, /const controls: PreferencesPageControls = \{/);

  // The dialog state hook owns every shared state owner, effect and commit
  // path; the window renders its result.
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
    'applyConfirmedTheme(settled.settings.theme)',
    'applyConceptPreferencesToolbarDraft(draft)',
    "const PAGES: readonly PageEntry[] = Object.freeze([",
    'selectConceptPreferencesPage',
    'closeConceptPreferencesDialog',
    "if (event.key !== 'Escape'",
    'dataset.shortcutCapture',
    'pageRefs.current[page]?.focus()',
    'const active = PAGES.find(entry => entry.id === page) ?? PAGES[0];',
  ]) {
    assert.ok(hook.includes(needle), `the dialog state hook keeps ${needle}`);
  }

  assert.ok(dialog.split('\n').length >= 100, 'the window keeps the rendered markup and notices');
  assert.ok(dialog.split('\n').length <= 220, 'the window drops the shared state and callbacks');
  assert.ok(hook.split('\n').length >= 300, 'the dialog state hook keeps the shared state and callbacks');
  assert.ok(hook.split('\n').length <= 1000, 'the dialog state hook stays under the code-file ceiling');
  assert.ok(
    dialog.includes('useConceptPreferencesDialog()'),
    'the window binds the extracted dialog state hook',
  );
  assert.match(dialog, /import \{ useConceptPreferencesDialog \} from '\.\/useConceptPreferencesDialog\.ts';/);
});

test('the page content imports only presentation modules with explicit extensions', async () => {
  const content = await readModule(CONTENT);
  const imports = [...content.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(imports)].sort(),
    [
      '../../i18n.ts',
      './ConceptPreferencesDrawingPage.tsx',
      './ConceptPreferencesFilesPage.tsx',
      './ConceptPreferencesGeneralPage.tsx',
      './ConceptPreferencesGraphicsPage.tsx',
      './ConceptPreferencesStaticPages.tsx',
      './ConceptShortcutsPage.tsx',
      './ConceptWorkspacePage.tsx',
      './preferences-dialog.ts',
      './preferences-draft.ts',
      'react',
    ].sort(),
  );
  for (const match of content.matchAll(/from ['"]([^'"]+)['"]/g)) {
    if (match[1].startsWith('.')) {
      assert.match(match[1], /\.(ts|tsx)$/, 'relative imports keep explicit extensions');
    }
  }
  assert.match(content, /import type \{ Translator \} from '\.\.\/\.\.\/i18n\.ts';/);
  assert.match(content, /import type \{ ConceptPreferencesPageId \} from '\.\/preferences-dialog\.ts';/);
  assert.match(content, /import type \{ ConceptPreferencesDraft \} from '\.\/preferences-draft\.ts';/);
  assert.ok(!content.includes('preferences-draft-transitions'), 'no write plan import');
  assert.ok(!content.includes('preferences-settings'), 'no settle import');
  assert.ok(!content.includes('../host/'), 'no host adapter import');
  assert.ok(!content.includes('concept-preferences.css'), 'no stylesheet import');
});

test('the page content stays display-only and the modules cannot import each other cyclically', async () => {
  const content = await readModule(CONTENT);
  const dialog = await readModule(DIALOG);

  for (const forbidden of [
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
    'closeConceptPreferencesDialog',
    'selectConceptPreferencesPage',
    'subscribeConceptPreferencesDialog',
    'conceptPreferencesDialogOpen',
    'setDraft(',
    'withConceptPreferences',
    'submitCommand',
    'localStorage',
    'sessionStorage',
    'createPortal',
    'addEventListener',
    'window.',
    'document.',
  ]) {
    assert.ok(!content.includes(forbidden), `the page content must not own ${forbidden}`);
  }

  // The window imports the content; the content only type-imports the page
  // token and the draft shape and never imports the window back.
  assert.match(dialog, /import \{ ConceptPreferencesPageContent \} from '\.\/ConceptPreferencesPageContent\.tsx';/);
  assert.ok(!content.includes('ConceptPreferencesDialog'), 'the content never imports the window');
  for (const file of [
    'domains/concept/preferences-dialog.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/ConceptPreferencesChrome.tsx',
    ...PAGE_MODULES,
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('ConceptPreferencesPageContent'), `no cycle back from ${file}`);
  }
});

test('the split files stay concise and carry no brand, year or hardcoded copy', async () => {
  const content = await readModule(CONTENT);
  const dialog = await readModule(DIALOG);
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const contentLines = content.split('\n').length;
  assert.ok(contentLines > 0 && contentLines <= 1000, `${CONTENT} is ${contentLines} lines`);
  assert.ok(contentLines >= 150, `${CONTENT} keeps the whole page switch (${contentLines})`);
  assert.ok(dialog.split('\n').length <= 1000, 'the window stays under the code-file ceiling');
  assert.ok(hook.split('\n').length <= 1000, 'the dialog state hook stays under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptPreferencesPageContent.tsx', content],
    ['ConceptPreferencesDialog.tsx', dialog],
    ['useConceptPreferencesDialog.ts', hook],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains wording that must stay out of the UI`);
    assert.ok(!/[\u3400-\u4dbf\u4e00-\u9fff]/.test(source), `${name} has no hardcoded CJK`);
  }

  const keys = new Set([...content.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]));
  assert.ok(keys.size > 0, 'the page content keeps using the Preferences catalog');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.ok(catalog[key] && catalog[key].trim().length > 0, `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key}`);
    }
  }
});
