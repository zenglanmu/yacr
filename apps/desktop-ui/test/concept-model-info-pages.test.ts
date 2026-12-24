// Round 178 Model Info page split structure.
//
// The state hook keeps the shared store, the tab refs, focus/Escape handling
// and every host status read and command action; the window keeps the editable
// Units draft. The read-only Credits, Rendering and Statistics pages are
// display-only modules that receive resolved views and callbacks through props.
// This suite pins the named exports, the import graph, the state ownership and
// the line-count band so the dialog stays under the code-file ceiling without a
// cycle.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

const PAGES = [
  {
    file: 'ConceptModelInfoCreditsPage.tsx',
    exportName: 'ConceptModelInfoCreditsPage',
    legacyName: 'CreditsPage',
    category: 'credits',
    imports: ['../../i18n.ts', './ConceptModelInfoControls.tsx', './model-info-credits.ts'],
    typeImports: [
      "import type { Translator } from '../../i18n.ts';",
      "import type { ModelInfoCreditsView } from './model-info-credits.ts';",
    ],
    renderNeedles: [
      'return <ConceptModelInfoCreditsPage t={t} view={inputs.credits} />;',
    ],
  },
  {
    file: 'ConceptModelInfoRenderingPage.tsx',
    exportName: 'ConceptModelInfoRenderingPage',
    legacyName: 'RenderingPage',
    category: 'rendering',
    imports: ['../../i18n.ts', './ConceptModelInfoControls.tsx', './model-info-rendering.ts'],
    typeImports: [
      "import type { Translator } from '../../i18n.ts';",
      "import type { ModelInfoRenderingView } from './model-info-rendering.ts';",
    ],
    renderNeedles: [
      'return <ConceptModelInfoRenderingPage t={t} view={inputs.rendering} />;',
    ],
  },
  {
    file: 'ConceptModelInfoStatisticsPage.tsx',
    exportName: 'ConceptModelInfoStatisticsPage',
    legacyName: 'StatisticsPage',
    category: 'statistics',
    imports: ['../../i18n.ts', './ConceptModelInfoControls.tsx', './model-info.ts'],
    typeImports: [
      "import type { Translator } from '../../i18n.ts';",
      "import type { ModelInfoStatRow } from './model-info.ts';",
    ],
    renderNeedles: [
      '<ConceptModelInfoStatisticsPage',
      'rows={inputs.statisticsRows}',
      'purgeAdmitted={inputs.purgeAdmitted}',
      'purgeTitle={inputs.purgeTitle}',
      'auditAdmitted={inputs.auditAdmitted}',
      'auditTitle={inputs.auditTitle}',
      'runPurge={inputs.runPurge}',
      'runAudit={inputs.runAudit}',
    ],
  },
];

function importsOf(source) {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

async function readDialog() {
  return readModule('domains/concept/ConceptModelInfoDialog.tsx');
}

test('the three read-only pages are named modules mounted by the dialog', async () => {
  const dialog = await readDialog();
  for (const page of PAGES) {
    const source = await readModule(`domains/concept/${page.file}`);
    assert.match(
      source,
      new RegExp(`export function ${page.exportName}\\(`),
      `${page.file} must export ${page.exportName}`,
    );
    assert.equal(
      (source.match(new RegExp(`export function ${page.exportName}\\b`, 'g')) ?? []).length,
      1,
      `${page.exportName} is exported once`,
    );
    // The dialog imports and renders the extracted page; the old inline
    // component definition is gone from the window module.
    assert.ok(
      dialog.includes(`import { ${page.exportName} } from './${page.file}';`),
      `the dialog must import ${page.exportName}`,
    );
    assert.ok(dialog.includes(`case '${page.category}':`), `${page.category} case remains`);
    for (const needle of page.renderNeedles) {
      assert.ok(dialog.includes(needle), `the dialog must render ${needle}`);
    }
    assert.doesNotMatch(
      dialog,
      new RegExp(`function ${page.legacyName}\\b`),
      `${page.legacyName} is no longer defined inside the dialog`,
    );
  }
});

test('the pages import only their shared types and display primitives', async () => {
  for (const page of PAGES) {
    const source = await readModule(`domains/concept/${page.file}`);
    assert.deepEqual(importsOf(source), page.imports, `${page.file}: exact import set`);
    for (const typeImport of page.typeImports) {
      assert.ok(source.includes(typeImport), `${page.file}: ${typeImport}`);
    }
    for (const target of importsOf(source)) {
      if (target.startsWith('.')) {
        assert.match(target, /\.(ts|tsx)$/, `${page.file}: ${target} needs an explicit extension`);
      }
    }
    // None of the extracted modules reaches back into the window or its store.
    for (const forbidden of [
      'ConceptModelInfoDialog',
      'model-info-dialog',
      'useShell',
      'useState',
      'useEffect',
      'useSyncExternalStore',
      'useRef',
      'submitCommand',
      'runCommand',
      'invoke(',
      'localStorage',
      'sessionStorage',
      '@tauri-apps',
      'cad_command',
    ]) {
      assert.ok(
        !source.includes(forbidden),
        `${page.file} must stay display-only: ${forbidden}`,
      );
    }
  }

  // The shared helpers stay unaware of the extracted pages, so there is no
  // cycle through the helper modules either.
  for (const helperName of [
    'model-info.ts',
    'model-info-dialog.ts',
    'model-info-credits.ts',
    'model-info-rendering.ts',
  ]) {
    const helper = await readModule(`domains/concept/${helperName}`);
    for (const page of PAGES) {
      assert.ok(
        !helper.includes(page.exportName),
        `${helperName}: no cycle to ${page.exportName}`,
      );
    }
  }
});

test('the state hook and window own the shared state while the pages stay stateless', async () => {
  const dialog = await readDialog();
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  assert.equal(countOf(hook, /const open = useSyncExternalStore\(/g), 1);
  assert.equal(countOf(hook, /const active = useSyncExternalStore\(/g), 1);
  assert.equal(countOf(hook, /const activeRef = useRef/g), 1);
  assert.equal(countOf(hook, /const tabRefs = useRef/g), 1);
  assert.equal(countOf(hook, /const \[[^\]]+\] = useState/g), 0);
  assert.equal(countOf(dialog, /const \[[^\]]+\] = useState/g), 3);
  assert.equal(countOf(hook, /useEffect\(\(\) => \{/g), 1);
  assert.equal(countOf(dialog, /useEffect\(\(\) => \{/g), 0);
  for (const needle of [
    'const [draft, setDraft] = useState<UnitsDraft | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  for (const page of PAGES) {
    const source = await readModule(`domains/concept/${page.file}`);
    assert.equal(countOf(source, /\buseState\b/g), 0, `${page.file}: no state`);
    assert.equal(countOf(source, /\buseRef\b/g), 0, `${page.file}: no refs`);
    assert.equal(countOf(source, /\buseEffect\b/g), 0, `${page.file}: no effects`);
    assert.equal(
      countOf(source, /useSyncExternalStore/g),
      0,
      `${page.file}: no external store subscription`,
    );
  }
});

test('the state hook owns every status read and command action', async () => {
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  for (const needle of [
    'modelInfoCredits({',
    'modelInfoRendering({',
    'modelInfoStatistics(status)',
    "const purgeAdmitted = shell.canCommand('PURGE');",
    "const auditAdmitted = shell.canCommand('AUDIT');",
    "if (!shell.canCommand('PURGE')) return;",
    "if (!shell.canCommand('AUDIT')) return;",
    "shell.runCommand('PURGE');",
    "shell.runCommand('AUDIT');",
    'closeConceptModelInfoDialog();',
    'function runPurge(): void {',
    'function runAudit(): void {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.equal(
    (hook.match(/runCommand\('PURGE'\)/g) ?? []).length,
    1,
    'PURGE is dispatched once from the window',
  );
  assert.equal(
    (hook.match(/runCommand\('AUDIT'\)/g) ?? []).length,
    1,
    'AUDIT is dispatched once from the window',
  );
  assert.ok(
    hook.indexOf("closeConceptModelInfoDialog();\n    shell.runCommand('PURGE');") >= 0,
    'Purge closes the window before running',
  );
  assert.ok(
    hook.indexOf("closeConceptModelInfoDialog();\n    shell.runCommand('AUDIT');") >= 0,
    'Audit closes the window before running',
  );
  const dialog = await readDialog();
  assert.equal(dialog.includes('runCommand('), false, 'the window renders actions from the hook');
  assert.equal(dialog.includes('canCommand('), false, 'the window renders actions from the hook');
  for (const page of PAGES) {
    const source = await readModule(`domains/concept/${page.file}`);
    for (const forbidden of [
      'modelInfoCredits(',
      'modelInfoRendering(',
      'modelInfoStatistics(',
      'canCommand',
      'runCommand',
      'closeConceptModelInfoDialog',
      'model-info-dialog',
    ]) {
      assert.ok(
        !source.includes(forbidden),
        `${page.file} must not read or dispatch: ${forbidden}`,
      );
    }
  }
});

test('the extracted pages keep the exact markup and props wiring', async () => {
  const credits = await readModule('domains/concept/ConceptModelInfoCreditsPage.tsx');
  const rendering = await readModule('domains/concept/ConceptModelInfoRenderingPage.tsx');
  const statistics = await readModule('domains/concept/ConceptModelInfoStatisticsPage.tsx');

  // Credits: verbatim author, neutral empty states, disabled claim action.
  assert.ok(credits.includes('{view.author}'));
  assert.ok(credits.includes('className="concept-model-info__list concept-model-info__credits-list"'));
  assert.ok(credits.includes('className="concept-model-info__credits-author"'));
  assert.ok(credits.includes('title={t(\'concept.model_info.read_only\')}'));
  assert.ok(credits.includes('<DisabledButton labelKey="concept.model_info.credits.claim" t={t} />'));
  assert.equal(/onClick=|onChange=|onKeyDown=/.test(credits), false);
  assert.equal(credits.includes('<input'), false, 'the Credits page has no writable field');

  // Rendering: real read-only rows, swatches and the disabled MSAA checkbox.
  assert.ok(rendering.includes('className="concept-model-info__field concept-model-info__rendering-row"'));
  assert.ok(rendering.includes('className="concept-model-info__swatch"'));
  assert.ok(rendering.includes('className={`concept-model-info__value${row.available ? \'\' : \' is-unavailable\'}`}'));
  assert.ok(rendering.includes('<DisabledCheck'));
  assert.ok(rendering.includes('checked={view.antiAliased.checked === true}'));
  assert.ok(rendering.includes('unavailable={!view.antiAliased.available}'));
  assert.ok(rendering.includes("'options.help.msaaMode'"));
  assert.equal(/onClick=|onChange=|onKeyDown=/.test(rendering), false);
  assert.equal(rendering.includes('<input'), false, 'the Rendering page has no writable field');

  // Statistics: real rows, Purge/Audit callbacks and the disabled Fix action.
  assert.ok(statistics.includes('rows.map(row =>'));
  assert.ok(statistics.includes('{row.count}'));
  assert.ok(statistics.includes('<DisabledCheck labelKey="concept.model_info.statistics.show_nested" t={t} />'));
  assert.ok(statistics.includes('disabled={!purgeAdmitted}'));
  assert.ok(statistics.includes('title={purgeTitle}'));
  assert.ok(statistics.includes('onClick={runPurge}'));
  assert.ok(statistics.includes('disabled={!auditAdmitted}'));
  assert.ok(statistics.includes('title={auditTitle}'));
  assert.ok(statistics.includes('aria-label={t(\'concept.model_info.statistics.audit\')}'));
  assert.ok(statistics.includes('onClick={runAudit}'));
  assert.ok(statistics.includes('<DisabledButton labelKey="concept.model_info.statistics.fix" t={t} />'));
  assert.ok(
    statistics.indexOf('onClick={runPurge}') < statistics.indexOf('onClick={runAudit}'),
    'Purge sits before Audit',
  );
  assert.ok(
    statistics.indexOf('onClick={runAudit}') <
      statistics.indexOf('labelKey="concept.model_info.statistics.fix"'),
    'Audit sits before the disabled Fix entry',
  );
});

test('the page files stay free of branding, development wording and hardcoded CJK', async () => {
  for (const page of PAGES) {
    const source = await readModule(`domains/concept/${page.file}`);
    assert.doesNotMatch(source, BANNED, `${page.file} contains wording that must stay out of the UI`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${page.file}: no hardcoded CJK`);
  }
});

test('the dialog enters the target band and every page stays under the ceiling', async () => {
  const dialogLines = (await readDialog()).split('\n').length;
  assert.ok(dialogLines >= 180, `dialog has ${dialogLines} lines, expected >= 180`);
  assert.ok(dialogLines <= 280, `dialog has ${dialogLines} lines, expected <= 280`);
  const hookLines = (await readModule('domains/concept/useModelInfoDialog.ts')).split('\n').length;
  assert.ok(hookLines < 1000, `useModelInfoDialog.ts has ${hookLines} lines`);
  for (const page of PAGES) {
    const lines = (await readModule(`domains/concept/${page.file}`)).split('\n').length;
    assert.ok(lines < 1000, `${page.file} has ${lines} lines`);
  }
});

function countOf(source, pattern) {
  return (source.match(pattern) ?? []).length;
}
