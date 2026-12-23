// Concept Preferences window split structure (round 148).
//
// The static presentation pages (Accessibility, Applications, Template) and the
// shared DisabledCheck helper live in their own module; Graphics is a live page
// beside Drawing, Files and Workspace. The window keeps every piece of shared
// state (draft, baseline, load phase and error, busy/confirm, selected page,
// focus refs) plus the live pages, the page order, the sidebar and the footer.
// This suite pins that boundary, the named exports and the one-way import so
// neither file grows back across the ceiling or imports the other cyclically.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the Preferences window keeps its public entry and mounts the extracted static pages', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const pages = await readModule('domains/concept/ConceptPreferencesStaticPages.tsx');
  const graphics = await readModule('domains/concept/ConceptPreferencesGraphicsPage.tsx');
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');

  // The dialog host still reaches the window through its named export.
  assert.match(dialog, /export function ConceptPreferencesDialog\(\)/);
  assert.match(dialog, /if \(!open\) return null;/);
  assert.match(host, /import \{ ConceptPreferencesDialog \} from '\.\/ConceptPreferencesDialog\.tsx';/);
  assert.match(host, /<ConceptPreferencesDialog \/>/);

  // The static pages are imported with explicit props and no longer defined
  // inside the window module.
  const staticImport = pageContent.match(/import \{([^}]+)\} from '\.\/ConceptPreferencesStaticPages\.tsx';/);
  assert.ok(staticImport, 'the page content imports the static pages module');
  const imported = staticImport[1].split(',').map(entry => entry.trim()).filter(Boolean).sort();
  assert.deepEqual(imported, [
    'AccessibilityPage',
    'ApplicationsPage',
    'DisabledCheck',
    'TemplatePage',
    'unavailable',
  ]);
  for (const name of ['AccessibilityPage', 'ApplicationsPage', 'DisabledCheck', 'TemplatePage', 'unavailable']) {
    assert.match(pages, new RegExp(`export function ${name}\\(`), `${name} is a named export of the static pages`);
    assert.doesNotMatch(dialog, new RegExp(`function ${name}\\(`), `${name} is no longer defined in the window`);
    assert.doesNotMatch(pageContent, new RegExp(`function ${name}\\(`), `${name} is not redefined by page content`);
  }
  assert.match(graphics, /export function ConceptPreferencesGraphicsPage\(/);
  assert.match(pageContent, /import \{ ConceptPreferencesGraphicsPage \} from '\.\/ConceptPreferencesGraphicsPage\.tsx';/);
  assert.doesNotMatch(pages, /function GraphicsPage\(/, 'Graphics is the live page module, not a static page');
  assert.match(pageContent, /case 'accessibility': return <AccessibilityPage t=\{t\} \/>;/);
  assert.match(pageContent, /case 'applications': return <ApplicationsPage t=\{t\} \/>;/);
  assert.match(pageContent, /case 'graphics':\s*\n\s*return \(\s*\n\s*<ConceptPreferencesGraphicsPage/);
  assert.match(pageContent, /case 'template': return <TemplatePage t=\{t\} \/>;/);
  assert.doesNotMatch(pages, /function renderPage\(/);

  // The static module only imports the translator type and React: it cannot
  // reach back into the window, the shell, the settings store or a command.
  const pageImports = [...pages.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(pageImports)].sort(), ['../../i18n.ts', 'react']);
  for (const forbidden of [
    'ConceptPreferencesDialog',
    'preferences-dialog',
    'closeConceptPreferencesDialog',
    'useState',
    'useEffect',
    'useRef',
    'useSyncExternalStore',
    'useShell',
    'invoke(',
    'submitCommand',
    'localStorage',
    'sessionStorage',
    'createPortal',
  ]) {
    assert.ok(!pages.includes(forbidden), `static pages must not use ${forbidden}`);
  }
  for (const file of [
    await readModule('domains/concept/preferences-dialog.ts'),
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
    await readModule('domains/concept/preferences-settings.ts'),
  ]) {
    assert.ok(!file.includes('ConceptPreferencesStaticPages'), 'no cycle back from the store/helpers');
  }

  // The static pages keep their disabled reference rows with the neutral
  // title and the measured group/row classes.
  for (const key of [
    'concept.preferences.accessibility.axis_colors',
    'concept.preferences.applications.image_editor',
    'concept.preferences.template.list',
  ]) {
    assert.ok(pages.includes(key), `static page keeps ${key}`);
  }
  assert.ok(graphics.includes('concept.preferences.graphics.gpu_selection'), 'Graphics keeps its disabled reference rows');
  assert.match(graphics, /id="concept-preferences-graphics-msaa"/, 'Graphics renders the real anti-aliasing select');
  assert.match(graphics, /MSAA_MODE_CHOICES\.map\(choice =>/, 'the anti-aliasing choices come from the Options token list');
  assert.match(graphics, /id="concept-preferences-fast-feedback" labelKey="concept\.preferences\.graphics\.fast_feedback"/);
  assert.match(graphics, /id="concept-preferences-max-texture" labelKey="concept\.preferences\.graphics\.max_texture"/);
  assert.match(pageContent, /onMsaaMode=\{controls\.onMsaaMode\}/);
  assert.match(hook, /withConceptPreferencesMsaaMode\(current, value\)/);
  assert.match(pages, /title=\{unavailable\(t\)\}/);
  assert.match(pages, /className="concept-preferences__group"/);
  assert.match(pages, /disabled/);

  assert.ok(dialog.split('\n').length < 1000, 'window stays under the code-file ceiling');
  assert.ok(hook.split('\n').length < 1000, 'dialog state hook stays under the code-file ceiling');
  assert.ok(pageContent.split('\n').length < 1000, 'page content stays under the code-file ceiling');
  assert.ok(pages.split('\n').length < 1000, 'static pages stay under the code-file ceiling');
  for (const [name, source] of [
    ['ConceptPreferencesDialog.tsx', dialog],
    ['useConceptPreferencesDialog.ts', hook],
    ['ConceptPreferencesPageContent.tsx', pageContent],
    ['ConceptPreferencesStaticPages.tsx', pages],
    ['ConceptPreferencesGraphicsPage.tsx', graphics],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains wording that must stay out of the UI`);
  }
});

test('the window keeps the shared Preferences state and the live page wiring', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const pages = await readModule('domains/concept/ConceptPreferencesStaticPages.tsx');
  const filesPage = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const draftSource = await readModule('domains/concept/preferences-draft.ts');
  const draftDefaults = await readModule('domains/concept/preferences-draft-defaults.ts');

  // Every shared state owner, effect and commit/reset path lives in the
  // dialog state hook; the window renders its state and actions.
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
    'setDraft(current => resetConceptWorkspace(current))',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of ['useState', 'useEffect', 'useRef', 'useSyncExternalStore', 'pageRefs', 'baseline', 'EMPTY_SETTINGS']) {
    assert.ok(!pages.includes(needle), `static pages must not own ${needle}`);
  }

  // The live pages, the page order, the sidebar and the footer stay mounted by
  // the window with their explicit props.
  for (const [name, path] of [
    ['ConceptPreferencesDrawingPage', './ConceptPreferencesDrawingPage.tsx'],
    ['ConceptPreferencesFilesPage', './ConceptPreferencesFilesPage.tsx'],
    ['ConceptPreferencesGraphicsPage', './ConceptPreferencesGraphicsPage.tsx'],
    ['ConceptShortcutsPage', './ConceptShortcutsPage.tsx'],
    ['ConceptWorkspacePage', './ConceptWorkspacePage.tsx'],
  ]) {
    assert.ok(pageContent.includes(`import { ${name} } from '${path}';`), `${name} import stays with the page content`);
    assert.ok(!dialog.includes(`import { ${name} } from '${path}';`), `${name} is no longer imported by the window`);
  }
  assert.match(hook, /const PAGES: readonly PageEntry\[\] = Object.freeze\(\[/);
  assert.match(dialog, /onSelect=\{selectConceptPreferencesPage\}/);
  assert.match(chrome, /onSelect\(entry\.id\)/);
  assert.match(dialog, /onClose=\{closeConceptPreferencesDialog\}/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/);
  assert.match(chrome, /onClick=\{onClose\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.doesNotMatch(dialog, /concept\.preferences\.shortcuts\.(import|export)/,
    'the Shortcuts page owns the real file actions');
  assert.ok(dialog.includes("import './concept-preferences.css';"), 'the window keeps the stylesheet');
  assert.ok(!pages.includes('concept-preferences.css'), 'static pages rely on the window stylesheet');

  // The Files page stages the fonts override through a callback into the
  // window draft; the dialog state hook owns the native picker gate and the
  // write plan.
  assert.match(hook, /import \{ canPickDirectory \} from '\.\.\/\.\.\/options\/fonts-dir\.ts';/);
  assert.match(hook, /const canPick = canPickDirectory\(shell\);/);
  assert.match(
    pageContent,
    /<ConceptPreferencesFilesPage[\s\S]*?canPick=\{controls\.canPick\}[\s\S]*?onFontsDirOverride=\{controls\.onFontsDirOverride\}/,
  );
  assert.match(hook, /onFontsDirOverride: value => setDraft\(current => withConceptPreferencesFontsDirOverride\(current, value\)\)/);
  assert.match(pageContent, /onRefPathType=\{controls\.onRefPathType\}/);
  assert.match(hook, /onRefPathType: value => setDraft\(current => withConceptPreferencesRefPathType\(current, value\)\)/);
  assert.match(filesPage, /id="concept-preferences-ref-path-type"/);
  assert.match(filesPage, /export function ConceptPreferencesFilesPage\(/);
  assert.match(filesPage, /const picked = await pickDirectory\(invoke\);/);
  assert.match(filesPage, /onFontsDirOverride\(picked\);/);
  assert.match(filesPage, /onFontsDirOverride\(''\);/);
  assert.doesNotMatch(filesPage, /writeSetting\(|withConceptPreferencesFontsDirOverride\(|setDraft\(/);
  assert.doesNotMatch(filesPage, /invoke\(\s*['"]cad_|cad_set_setting|cad_pick_directory/);
  assert.doesNotMatch(filesPage, /localStorage|sessionStorage/);
  assert.ok(filesPage.split('\n').length < 1000, 'the Files page stays under the code-file ceiling');
  assert.ok(draftSource.split('\n').length < 1000, 'the draft stays under the code-file ceiling');
  assert.ok(draftDefaults.split('\n').length < 1000, 'the draft defaults stay under the code-file ceiling');
});
