// Concept Model Info dialog split structure (round 148, page split round 178,
// page-display split round 183, state hook split round 198).
//
// The state hook keeps the shared dialog state (open flag and active category
// from the shared store, tab refs, focus movement and Escape handling) while
// the window keeps the editable Units draft/busy/error state. The reusable
// display primitives, the sidebar tablist, the static pages and the read-only
// Credits, Rendering and Statistics pages live in their own modules. This suite
// pins that module boundary, the named exports and the import chain so the
// dialog stays under the code-file ceiling and no new module imports it back
// cyclically.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('the dialog keeps its public entry and mounts the extracted display modules', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const controls = await readModule('domains/concept/ConceptModelInfoControls.tsx');
  const sidebar = await readModule('domains/concept/ConceptModelInfoSidebar.tsx');
  const staticPages = await readModule('domains/concept/ConceptModelInfoStaticPages.tsx');
  const unitsPage = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');

  // The host entry keeps its single named export.
  assert.match(dialog, /export function ConceptModelInfoDialog\(\)/);
  assert.equal(
    (dialog.match(/export function ConceptModelInfoDialog\b/g) ?? []).length,
    1,
    'the dialog exports its entry once',
  );

  // Each extracted module owns the named exports its old home used to define.
  for (const name of ['Group', 'DisabledCheck', 'DisabledSpinbox', 'DisabledButton']) {
    assert.match(
      controls,
      new RegExp(`export function ${name}\\(`),
      `controls must export ${name}`,
    );
    assert.doesNotMatch(
      dialog,
      new RegExp(`function ${name}\\b`),
      `${name} is no longer defined inside the dialog`,
    );
  }
  for (const name of ['AnimationPage', 'ClassificationsPage', 'GeoPage']) {
    assert.match(
      staticPages,
      new RegExp(`export function ${name}\\(`),
      `static pages must export ${name}`,
    );
    assert.doesNotMatch(
      dialog,
      new RegExp(`function ${name}\\b`),
      `${name} is no longer defined inside the dialog`,
    );
  }
  assert.match(sidebar, /export function ConceptModelInfoSidebar\(/);
  assert.doesNotMatch(dialog, /function ConceptModelInfoSidebar\b/);

  // The dialog imports and renders the extracted modules with explicit props.
  // The Units page display is its own module and imports the shared controls.
  assert.match(unitsPage, /export function ConceptModelInfoUnitsPage\(/);
  assert.ok(
    unitsPage.includes(
      "import { DisabledCheck, Group } from './ConceptModelInfoControls.tsx';",
    ),
  );
  assert.ok(
    dialog.includes(
      "import { ConceptModelInfoUnitsPage } from './ConceptModelInfoUnitsPage.tsx';",
    ),
  );
  assert.ok(dialog.includes('<ConceptModelInfoUnitsPage'));
  assert.ok(
    dialog.includes(
      "import {\n  AnimationPage,\n  ClassificationsPage,\n  GeoPage,\n} from './ConceptModelInfoStaticPages.tsx';",
    ),
  );
  assert.ok(
    dialog.includes(
      "import { ConceptModelInfoSidebar } from './ConceptModelInfoSidebar.tsx';",
    ),
  );
  assert.ok(dialog.includes('<ConceptModelInfoSidebar'));
  assert.ok(dialog.includes('active={active}'));
  assert.ok(dialog.includes('registerTab={registerTab}'));
  assert.ok(dialog.includes('onSelect={selectConceptModelInfoCategory}'));
  assert.ok(dialog.includes('onKeyDown={onCategoryKeyDown}'));
  assert.ok(dialog.includes("case 'animation':"));
  assert.ok(dialog.includes('return <AnimationPage t={t} />;'));
  assert.ok(dialog.includes("case 'classifications':"));
  assert.ok(dialog.includes('return <ClassificationsPage t={t} />;'));
  assert.ok(dialog.includes("case 'geo-location':"));
  assert.ok(dialog.includes('return <GeoPage t={t} />;'));
  assert.ok(dialog.includes("case 'units':"));
  assert.ok(dialog.includes('return <UnitsPage t={t} status={status} />;'));

  // The extracted modules import only the shared types and pure helpers they
  // render from; none of them reaches back into the dialog.
  const importsOf = source =>
    [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
  assert.deepEqual(importsOf(controls), ['../../i18n.ts', 'react']);
  assert.deepEqual(importsOf(staticPages), [
    '../../i18n.ts',
    '../../icons.tsx',
    './ConceptModelInfoControls.tsx',
    './ScenePlayInterval.tsx',
    './scene-play-delay.ts',
  ]);
  assert.deepEqual(importsOf(sidebar), ['../../i18n.ts', './model-info.ts', 'react']);
  assert.deepEqual(importsOf(unitsPage), [
    '../../cad/units-dialog.ts',
    '../../i18n.ts',
    './ConceptModelInfoControls.tsx',
  ]);
  for (const [name, source] of [
    ['ConceptModelInfoControls.tsx', controls],
    ['ConceptModelInfoStaticPages.tsx', staticPages],
    ['ConceptModelInfoSidebar.tsx', sidebar],
    ['ConceptModelInfoUnitsPage.tsx', unitsPage],
  ]) {
    assert.doesNotMatch(
      source,
      /from ['"][^'"]*ConceptModelInfoDialog[^'"]*['"]/,
      `${name} must not import the dialog`,
    );
    assert.ok(!source.includes('ConceptModelInfoDialog'), `${name}: no cycle to the dialog`);
  }
  for (const name of ['model-info.ts', 'model-info-dialog.ts']) {
    const helper = await readModule(`domains/concept/${name}`);
    for (const component of [
      'ConceptModelInfoControls',
      'ConceptModelInfoStaticPages',
      'ConceptModelInfoSidebar',
      'ConceptModelInfoUnitsPage',
    ]) {
      assert.ok(!helper.includes(component), `${name}: no cycle to ${component}`);
    }
  }

  // The display modules own no state and never reach the shell, a command
  // funnel, IPC or persistence. Animation's Scene Delay is the one real local
  // control here: it subscribes through the shared Scenes interval hook while
  // Classifications and Geo-location stay display-only.
  for (const [name, source] of [
    ['ConceptModelInfoControls.tsx', controls],
    ['ConceptModelInfoStaticPages.tsx', staticPages],
    ['ConceptModelInfoSidebar.tsx', sidebar],
    ['ConceptModelInfoUnitsPage.tsx', unitsPage],
  ]) {
    for (const forbidden of [
      'useState',
      'useEffect',
      'useSyncExternalStore',
      'useRef',
      'useShell',
      'submitCommand',
      'runCommand',
      'invoke(',
      'localStorage',
      'sessionStorage',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must stay display-only: ${forbidden}`);
    }
  }
  assert.ok(staticPages.includes('useScenePlayInterval()'));
  const afterAnimation = staticPages.slice(
    staticPages.indexOf('export function ClassificationsPage'),
  );
  for (const forbidden of [
    'useScenePlayInterval',
    'useState',
    'useEffect',
    'useSyncExternalStore',
    'useRef',
  ]) {
    assert.ok(
      !afterAnimation.includes(forbidden),
      `ClassificationsPage and GeoPage must stay display-only: ${forbidden}`,
    );
  }

  // The sidebar receives the selection/focus wiring instead of reading the
  // shared store itself.
  assert.ok(sidebar.includes('role="tablist"'));
  assert.ok(sidebar.includes('CONCEPT_MODEL_INFO_CATEGORIES.map'));
  assert.ok(sidebar.includes('ref={node => registerTab(category.id, node)}'));
  assert.ok(sidebar.includes('onClick={() => onSelect(category.id)}'));
  assert.ok(sidebar.includes('onKeyDown={event => onKeyDown(event, index)}'));
  assert.ok(!sidebar.includes('selectConceptModelInfoCategory'));

  // The static pages stay disabled with a neutral title; the controls carry
  // the shared disabled check/spinbox/button markup.
  assert.ok(staticPages.includes('DisabledSpinbox'));
  assert.ok(staticPages.includes('DisabledCheck'));
  assert.ok(staticPages.includes('DisabledButton'));
  assert.ok(unitsPage.includes('UnitsSelect'));
  assert.ok(unitsPage.includes('DisabledCheck'));
  assert.ok(controls.includes("concept.model_info.unavailable"));
  assert.ok(controls.includes('readOnly'));
  assert.ok(controls.includes('disabled'));
});

test('the state hook keeps the shared window state and the dialog keeps the editable Units page', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');

  // Shared open/category store, focus restoration and tab refs live in the
  // state hook; the window gates on the returned open flag.
  for (const needle of [
    'const open = useSyncExternalStore(',
    'subscribeConceptModelInfoDialog,',
    'conceptModelInfoDialogOpen,',
    'const active = useSyncExternalStore(',
    'conceptModelInfoDialogCategory,',
    'const activeRef = useRef<ConceptModelInfoCategoryId>(active);',
    'const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({',
    'const EMPTY_TAB_REFS: Record<ConceptModelInfoCategoryId, HTMLButtonElement | null> = {',
    'function focusCategory(index: number): void {',
    'function onCategoryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {',
    'function registerTab(id: ConceptModelInfoCategoryId, node: HTMLButtonElement | null): void {',
    'selectConceptModelInfoCategory(next.id);',
    'tabRefs.current[next.id]?.focus();',
    'tabRefs.current[activeRef.current]?.focus();',
    "if (event.key !== 'Escape' || event.isComposing) return;",
    'previous.focus()',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(dialog.includes('if (!open) return null;'));

  // The editable Units page still owns its draft, busy and error state and its
  // real UNITS submit funnel inside the dialog module.
  for (const needle of [
    'const [draft, setDraft] = useState<UnitsDraft | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
    'modelInfoUnitsPlan(units, activeDraft)',
    'modelInfoUnitsDraft(units)',
    'for (const line of plan.commands) await shell.submitCommand(line);',
    'setDraft(null);',
    'function renderPage(',
    "case 'units':",
    'return <UnitsPage t={t} status={status} />;',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }

  // The split keeps every file under the code-file ceiling and the dialog in
  // the intended target band after the page split.
  const dialogLines = dialog.split('\n').length;
  assert.ok(dialogLines >= 180, `dialog has ${dialogLines} lines, expected >= 180`);
  assert.ok(dialogLines <= 280, `dialog has ${dialogLines} lines, expected <= 280`);
  const hookLines = hook.split('\n').length;
  assert.ok(hookLines < 1000, `useModelInfoDialog.ts has ${hookLines} lines`);
  for (const name of [
    'ConceptModelInfoControls.tsx',
    'ConceptModelInfoStaticPages.tsx',
    'ConceptModelInfoSidebar.tsx',
    'ConceptModelInfoUnitsPage.tsx',
    'ConceptModelInfoCreditsPage.tsx',
    'ConceptModelInfoRenderingPage.tsx',
    'ConceptModelInfoStatisticsPage.tsx',
  ]) {
    const source = await readModule(`domains/concept/${name}`);
    const lines = source.split('\n').length;
    assert.ok(lines < 1000, `${name} has ${lines} lines`);
  }
});
