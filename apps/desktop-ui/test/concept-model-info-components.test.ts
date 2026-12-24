// Model Info > Components: the read-only definition list built from the real
// `cad_status.blocks` projection. The helper tests cover the state precedence,
// the real name/member mapping, the absence of a display cap and the refusal to
// invent fields; the source tests cover the host read, the read-only page, the
// stylesheet scope and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';

import { modelInfoComponents } from '../src/domains/concept/model-info-components.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { readCatalog, readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

const BLOCKS = [
  { name: 'Widget', memberCount: 2, basePoint: null },
  { name: 'Cabin Two', memberCount: 4, basePoint: null },
  { name: 'door', memberCount: 0, basePoint: { x: 0, y: 0, z: 0 } },
  { name: null, memberCount: 0, basePoint: null },
];

test('the Components page maps real definitions in host order without inventing fields', () => {
  const view = modelInfoComponents({ documentLabel: 'fixture.dwg', blocks: BLOCKS });
  assert.equal(view.state, 'rows');
  assert.equal(view.total, 4);
  assert.deepEqual(view.rows, [
    { id: 'block-0', name: 'Widget', memberCount: 2 },
    { id: 'block-1', name: 'Cabin Two', memberCount: 4 },
    { id: 'block-2', name: 'door', memberCount: 0 },
    { id: 'block-3', name: null, memberCount: 0 },
  ]);
  // The real zero member count stays zero, not a dropped/guessed row.
  assert.equal(view.rows[2].memberCount, 0);
  // Only the real name and member count are carried: no description,
  // thumbnail, collection, usage or base point is copied into the row.
  for (const row of view.rows) {
    assert.deepEqual(Object.keys(row).sort(), ['id', 'memberCount', 'name']);
  }
});

test('a blank stored name stays unnamed and an unreadable member count stays null', () => {
  const view = modelInfoComponents({
    documentLabel: 'fixture.dwg',
    blocks: [
      { name: '   ', memberCount: 1, basePoint: null },
      { name: '  Shed  ', memberCount: 3, basePoint: null },
      { name: 'Negative', memberCount: -1, basePoint: null },
      { name: 'Fractional', memberCount: 1.5, basePoint: null },
      { name: 'Missing', basePoint: null },
    ],
  });
  assert.equal(view.state, 'rows');
  assert.deepEqual(view.rows.map(row => [row.name, row.memberCount]), [
    [null, 1],
    ['Shed', 3],
    ['Negative', null],
    ['Fractional', null],
    ['Missing', null],
  ]);
  assert.equal(view.total, 5);
  // Every row key stays unique even when names repeat or are absent.
  assert.equal(new Set(view.rows.map(row => row.id)).size, 5);
});

test('the list has no display cap and reports the real total', () => {
  const blocks = Array.from({ length: 40 }, (_, index) => ({
    name: `Part ${index + 1}`,
    memberCount: index,
    basePoint: null,
  }));
  const view = modelInfoComponents({ documentLabel: 'big.dwg', blocks });
  assert.equal(view.state, 'rows');
  assert.equal(view.rows.length, 40);
  assert.equal(view.total, 40);
  assert.equal(view.rows[39].name, 'Part 40');
  assert.equal(view.rows[39].memberCount, 39);
});

test('loading, no document, an unreadable projection and an empty list are distinct states', () => {
  assert.deepEqual(
    modelInfoComponents({ documentLabel: 'fixture.dwg', loading: true, blocks: BLOCKS }),
    { state: 'loading', rows: [], total: 0 },
  );
  assert.equal(
    modelInfoComponents({ documentLabel: null, loading: true }).state,
    'loading',
    'loading outranks the absent document label',
  );
  for (const input of [
    { documentLabel: null, blocks: BLOCKS },
    { documentLabel: '   ', blocks: BLOCKS },
    {},
    null,
    undefined,
  ]) {
    assert.equal(modelInfoComponents(input).state, 'no-document');
  }
  // The host omitted the blocks projection (or could not read it): the page
  // reports unavailability instead of an empty list or an invented zero.
  for (const blocks of [undefined, null]) {
    assert.deepEqual(
      modelInfoComponents({ documentLabel: 'fixture.dwg', blocks }),
      { state: 'unavailable', rows: [], total: 0 },
    );
  }
  assert.deepEqual(
    modelInfoComponents({ documentLabel: 'fixture.dwg', blocks: [] }),
    { state: 'empty', rows: [], total: 0 },
  );
});

test('the page reads the real status.blocks projection and keeps the list read-only', async () => {
  const page = await readModule('domains/concept/ConceptModelInfoComponentsPage.tsx');
  assert.ok(page.includes('useShell()'));
  assert.ok(page.includes('status?.blocks'));
  assert.ok(page.includes("documentLabel: status?.documentLabel ?? null"));
  assert.ok(page.includes('loading: status?.loading === true'));
  assert.ok(page.includes('modelInfoComponents({'));
  assert.ok(page.includes("t('concept.model_info.components.list_label')"));
  assert.ok(page.includes("t('concept.model_info.components.members'"));
  assert.ok(page.includes("t('concept.model_info.components.unnamed')"));
  assert.ok(page.includes("t('concept.model_info.components.empty')"));
  assert.ok(page.includes("t('concept.model_info.components.no_document')"));
  assert.ok(page.includes("t('concept.model_info.components.loading')"));
  assert.ok(page.includes("t('concept.model_info.components.unavailable')"));
  assert.ok(page.includes("t('concept.model_info.components.total'"));
  assert.ok(page.includes('className="concept-model-info__components-row"'));
  assert.ok(page.includes('title={displayName}'), 'long names stay readable in place');
  // The list stays read-only: the only real action is the shared Purge Unused
  // button below, which goes through the shell command funnel. There is no
  // direct IPC, no insert path and no second button.
  assert.doesNotMatch(page, /\binvoke\b|cad_command|submitCommand|INSERT/);
  assert.equal((page.match(/<button\b/g) ?? []).length, 1, 'only the purge button exists');
  assert.equal(
    (page.match(/onClick=/g) ?? []).length,
    1,
    'only the purge button has a click handler',
  );
  assert.ok(page.includes('disabled'), 'the display toggles stay disabled');
  // The helper itself must not reach a command or a host channel either.
  const helper = await readModule('domains/concept/model-info-components.ts');
  assert.doesNotMatch(helper, /\binvoke\b|cad_command|runCommand|submitCommand|host\/invoke/);
  assert.doesNotMatch(helper, /\.slice\(/, 'the helper never truncates the reported list');
  assert.doesNotMatch(helper, /COMPONENT_LIST_LIMIT/);
});

test('Components Purge Unused is admission-gated and runs the real PURGE selector', async () => {
  const page = await readModule('domains/concept/ConceptModelInfoComponentsPage.tsx');
  assert.ok(
    page.includes(
      "import { closeConceptModelInfoDialog } from './model-info-dialog.ts';",
    ),
  );
  assert.ok(page.includes("const purgeAdmitted = shell.canCommand('PURGE');"));
  assert.ok(page.includes('disabled={!purgeAdmitted}'));
  assert.ok(page.includes('title={purgeTitle}'));
  assert.ok(page.includes('onClick={runPurge}'));
  assert.ok(page.includes('type="button"'));
  assert.ok(page.includes("t('concept.model_info.components.purge')"));
  assert.ok(page.includes("t('concept.model_info.components.purge_hint')"));

  // The disabled title names the real reason: no document, or the host does
  // not admit the command right now. The enabled title explains the dialog.
  const titleStart = page.indexOf('const purgeTitle = purgeAdmitted');
  assert.ok(titleStart >= 0);
  const purgeTitle = page.slice(titleStart, page.indexOf('function runPurge', titleStart));
  assert.ok(purgeTitle.includes("t('concept.model_info.components.purge_hint')"));
  assert.ok(purgeTitle.includes('status?.documentLabel'));
  assert.ok(purgeTitle.includes("'concept.model_info.unavailable'"));
  assert.ok(purgeTitle.includes("'units_dialog.no_document'"));

  // The handler guards admission, closes Model Info first and then opens the
  // Purge dialog through the one command funnel.
  const runStart = page.indexOf('function runPurge(): void {');
  assert.ok(runStart >= 0);
  const runPurge = page.slice(runStart, page.indexOf('const message', runStart));
  assert.ok(runPurge.includes("if (!shell.canCommand('PURGE')) return;"));
  const closeAt = runPurge.indexOf('closeConceptModelInfoDialog();');
  const commandAt = runPurge.indexOf("shell.runCommand('PURGE');");
  assert.ok(closeAt >= 0, 'the handler closes Model Info');
  assert.ok(commandAt > closeAt, 'Model Info closes before the PURGE selector runs');

  // The button never reports a purge itself: no IPC, no local result state,
  // no fabricated count and no success copy. The shared command result and
  // history own the real outcome, including host refusals.
  assert.doesNotMatch(page, /\binvoke\b|cad_command|submitCommand/);
  assert.doesNotMatch(page, /useState|useEffect|localStorage|sessionStorage/);
  assert.doesNotMatch(
    page,
    /setError|setCommandResult|commandResult|\.then\(|await |success|成功|purged|已清除|已清理/i,
  );

  // Bare PURGE is the real Purge dialog selector, not a typed per-kind purge
  // or a local filter; admission is the same host-gated check as Statistics.
  assert.deepEqual(localSelectorFor('PURGE', 'desktop'), { kind: 'purge' });
  assert.equal(localSelectorFor('PURGE LAYER', 'desktop'), null);

  setCommandCatalog(['PURGE']);
  const open = { documentLabel: 'model.ymodel', loading: false };
  assert.equal(
    admitCommandText('PURGE', { status: open, domain: 'concept' }).kind,
    'admitted',
  );
  assert.equal(
    admitCommandText('PURGE', {
      status: { documentLabel: null, loading: false },
      domain: 'concept',
    }).kind,
    'unavailable',
    'no document disables the purge action',
  );
  assert.equal(
    admitCommandText('PURGE', { status: open, domain: 'concept', pending: true }).kind,
    'unavailable',
    'a command in flight disables the purge action',
  );
  setCommandCatalog([]);
});

test('the dialog renders the extracted Components page', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  assert.ok(
    dialog.includes("import { ConceptModelInfoComponentsPage } from './ConceptModelInfoComponentsPage.tsx';"),
  );
  assert.ok(dialog.includes("case 'components':"));
  assert.ok(dialog.includes('return <ConceptModelInfoComponentsPage t={t} />;'));
  assert.equal(dialog.includes('function ComponentsPage'), false);
  // Navigation, focus and Escape handling stay untouched in the state hook.
  assert.ok(hook.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('closeConceptModelInfoDialog()'));
});

test('the components list stays scrollable inside its own Model Info box', async () => {
  const css = await readModule('domains/concept/concept-model-info.css');
  const rule = (selector: string) => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start >= 0, `${selector} rule exists`);
    return css.slice(start, css.indexOf('}', start));
  };
  const list = rule('.concept-model-info__components-list');
  assert.ok(list.includes('max-height:'));
  assert.ok(list.includes('overflow-y: auto;'));
  const row = rule('.concept-model-info__components-row');
  assert.ok(row.includes('display: flex;'));
  assert.ok(row.includes('justify-content: space-between;'));
  assert.ok(!row.includes('cursor: pointer'), 'read-only rows are not clickable');
  const actionRow = rule('.concept-model-info__button-row');
  assert.ok(actionRow.includes('display: flex;'));
  assert.ok(actionRow.includes('gap: 8px;'));
  const button = rule('.concept-model-info__button');
  assert.ok(button.includes('cursor: pointer;'));
  assert.ok(css.includes('.concept-model-info__button:focus-visible'));
  assert.ok(css.includes('.concept-model-info__button:disabled'));
  const name = rule('.concept-model-info__components-name');
  assert.ok(name.includes('overflow: hidden;'));
  assert.ok(name.includes('text-overflow: ellipsis;'));
  const members = rule('.concept-model-info__components-members');
  assert.ok(members.includes('white-space: nowrap;'));
  assert.ok(members.includes('font-variant-numeric: tabular-nums;'));
  const note = rule('.concept-model-info__components-note');
  assert.ok(note.includes('color: #6b6b6b;'));
});

test('the Components page catalog keys exist in both locales with matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const prefix = 'concept.model_info.components.';
  const zhKeys = Object.keys(zh).filter(key => key.startsWith(prefix)).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith(prefix)).sort();
  assert.deepEqual(zhKeys, enKeys);
  for (const key of [
    'list_label',
    'total',
    'members',
    'unnamed',
    'empty',
    'no_document',
    'loading',
    'unavailable',
    'read_only',
    'purge',
    'purge_hint',
  ]) {
    assert.ok(zhKeys.includes(`${prefix}${key}`), `missing ${key}`);
  }
  const page = await readModule('domains/concept/ConceptModelInfoComponentsPage.tsx');
  const referenced = [...page.matchAll(/t\(\s*'(concept\.model_info\.components\.[a-z_]+)'/g)]
    .map(match => match[1]);
  assert.ok(referenced.length >= 9);
  for (const key of referenced) {
    assert.ok(key in zh, `zh-CN is missing ${key}`);
    assert.ok(key in en, `en is missing ${key}`);
  }
  for (const key of zhKeys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
    const placeholders = (value: string) => [...value.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1])
      .sort();
    assert.deepEqual(
      placeholders(zh[key]),
      placeholders(en[key]),
      `${key} placeholders differ between locales`,
    );
  }
});

test('the new Components files stay free of product branding and development wording', async () => {
  for (const file of [
    'domains/concept/model-info-components.ts',
    'domains/concept/ConceptModelInfoComponentsPage.tsx',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
