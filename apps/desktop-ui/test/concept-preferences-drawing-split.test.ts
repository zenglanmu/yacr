// Concept Preferences > Drawing display split structure (round 183).
//
// ConceptPreferencesDrawingPage keeps the named export, the props contract and
// the disabled click-style, lasso-direction and miscellaneous rows, and owns no
// state: the draft, the ready/busy flags and the staging callbacks arrive from
// the window. The Cursor & Grid, Display helpers, Selection, Grips & Snapping
// and Pointer & Navigation groups live in four display-only modules. This
// suite pins the named exports, the mount order, the exact import boundary, the
// no-cycle rule, state ownership and the line budgets so the page cannot grow
// back across the split.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PAGE = 'domains/concept/ConceptPreferencesDrawingPage.tsx';
const GRID = 'domains/concept/DrawingPreferencesGrid.tsx';
const HELPERS = 'domains/concept/DrawingPreferencesHelpers.tsx';
const SELECTION = 'domains/concept/DrawingPreferencesSelection.tsx';
const POINTER = 'domains/concept/DrawingPreferencesPointer.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
const CODE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

const VIEWS = [
  {
    name: 'DrawingPreferencesGrid',
    file: GRID,
    titleKey: 'concept.preferences.drawing.cursor_grid',
    callbacks: [
      ['onGrid', 'boolean'],
      ['onCrosshairSizeText', 'string'],
      ['onPickboxSizeText', 'string'],
    ],
    booleans: [['grid', 'gridAvailable', 'onGrid']],
    texts: [
      ['crosshairSizeText', 'crosshairAvailable', 'onCrosshairSizeText'],
      ['pickboxSizeText', 'pickboxAvailable', 'onPickboxSizeText'],
    ],
    ids: [
      'concept-preferences-show-grid',
      'concept-preferences-crosshair-size',
      'concept-preferences-pickbox-size',
    ],
  },
  {
    name: 'DrawingPreferencesHelpers',
    file: HELPERS,
    titleKey: 'concept.preferences.drawing.display_helpers',
    callbacks: [
      ['onAxes', 'boolean'],
      ['onSelectionHighlight', 'boolean'],
      ['onSnapHints', 'boolean'],
      ['onSnapEnabled', 'boolean'],
      ['onHoverPreview', 'boolean'],
    ],
    booleans: [
      ['axes', 'axesAvailable', 'onAxes'],
      ['selectionHighlight', 'selectionHighlightAvailable', 'onSelectionHighlight'],
      ['snapHints', 'snapHintsAvailable', 'onSnapHints'],
      ['snapEnabled', 'snapEnabledAvailable', 'onSnapEnabled'],
      ['hoverPreview', 'hoverPreviewAvailable', 'onHoverPreview'],
    ],
    texts: [],
    ids: [
      'concept-preferences-axes',
      'concept-preferences-selection-highlight',
      'concept-preferences-snap-hints',
      'concept-preferences-snap-enabled',
      'concept-preferences-hover-preview',
    ],
  },
  {
    name: 'DrawingPreferencesSelection',
    file: SELECTION,
    titleKey: 'concept.preferences.drawing.selection_grips_snap',
    callbacks: [
      ['onApertureSizeText', 'string'],
      ['onGripSizeText', 'string'],
      ['onGripObjLimitText', 'string'],
      ['onSnapSpacingText', 'string'],
    ],
    booleans: [],
    texts: [
      ['apertureSizeText', 'apertureAvailable', 'onApertureSizeText'],
      ['gripSizeText', 'gripSizeAvailable', 'onGripSizeText'],
      ['gripObjLimitText', 'gripObjLimitAvailable', 'onGripObjLimitText'],
      ['snapSpacingText', 'snapSpacingAvailable', 'onSnapSpacingText'],
    ],
    ids: [
      'concept-preferences-aperture-size',
      'concept-preferences-grip-size',
      'concept-preferences-grip-obj-limit',
      'concept-preferences-snap-spacing',
    ],
  },
  {
    name: 'DrawingPreferencesPointer',
    file: POINTER,
    titleKey: 'concept.preferences.drawing.pointer_navigation',
    callbacks: [
      ['onLeftDragPans', 'boolean'],
      ['onOrbitPoleMode', 'string'],
      ['onOrbitSensitivityText', 'string'],
      ['onPinchPanDeadzoneText', 'string'],
      ['onPinchZoomDeadzoneText', 'string'],
      ['onPinchSwitchChannel', 'boolean'],
    ],
    booleans: [
      ['leftDragPans', 'leftDragPansAvailable', 'onLeftDragPans'],
      ['pinchSwitchChannel', 'pinchSwitchChannelAvailable', 'onPinchSwitchChannel'],
    ],
    texts: [
      ['orbitSensitivityText', 'orbitSensitivityAvailable', 'onOrbitSensitivityText'],
      ['pinchPanDeadzoneText', 'pinchPanDeadzoneAvailable', 'onPinchPanDeadzoneText'],
      ['pinchZoomDeadzoneText', 'pinchZoomDeadzoneAvailable', 'onPinchZoomDeadzoneText'],
    ],
    ids: [
      'concept-preferences-left-drag-pans',
      'concept-preferences-orbit-sensitivity',
      'concept-preferences-orbit-pole-mode',
      'concept-preferences-pinch-pan-deadzone',
      'concept-preferences-pinch-zoom-deadzone',
      'concept-preferences-pinch-switch-channel',
    ],
  },
];

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source) {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function assertOrder(source, needles, label) {
  let last = -1;
  for (const needle of needles) {
    const at = source.indexOf(needle);
    assert.ok(at > last, `${label}: ${needle} comes after the previous control`);
    last = at;
  }
}

function mountBlock(source, tag) {
  const start = source.indexOf(`<${tag}`);
  assert.ok(start >= 0, `${tag} is mounted`);
  const end = source.indexOf('/>', start);
  assert.ok(end > start, `${tag} mount is closed`);
  return source.slice(start, end);
}

test('the Drawing page keeps its public entry, props contract and mounts the extracted groups', async () => {
  const page = await readModule(PAGE);
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const sources = {};
  for (const view of VIEWS) sources[view.file] = await readModule(view.file);

  // The dialog still reaches the page through its named export and props.
  assert.match(page, /export function ConceptPreferencesDrawingPage\(/);
  assert.match(pageContent, /import \{ ConceptPreferencesDrawingPage \} from '\.\/ConceptPreferencesDrawingPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesDrawingPage/);
  assert.ok(dialog.includes("<ConceptPreferencesPageContent"), 'the window mounts the page content switch');

  // Each group is imported by name, rendered exactly once and no longer
  // defined inside the page.
  for (const view of VIEWS) {
    const source = sources[view.file];
    assert.ok(page.includes(`import { ${view.name} } from './${view.name}.tsx';`), `${view.name} import`);
    assert.match(source, new RegExp(`export function ${view.name}\\(`), `${view.name} named export`);
    assert.doesNotMatch(page, new RegExp(`export function ${view.name}\\(`), `${view.name} moved out of the page`);
    assert.equal(page.split(`<${view.name}`).length - 1, 1, `${view.name} has one render site`);
  }

  // Every callback prop stays in the page contract and is forwarded unchanged.
  for (const view of VIEWS) {
    const block = mountBlock(page, view.name);
    for (const [name, kind] of view.callbacks) {
      assert.ok(page.includes(`readonly ${name}: (value: ${kind}) => void;`), `${name} prop signature`);
      assert.ok(block.includes(`${name}={${name}}`), `${name} forwarded to ${view.name}`);
    }
    for (const needle of ['t={t}', 'draft={draft}', 'busy={busy}', 'settingsReady={settingsReady}']) {
      assert.ok(block.includes(needle), `${view.name} receives ${needle}`);
    }
  }

  // The page mounts the four real groups in document order and keeps the
  // disabled official rows after them.
  const order = [
    '<DrawingPreferencesGrid',
    '<DrawingPreferencesHelpers',
    '<DrawingPreferencesSelection',
    '<DrawingPreferencesPointer',
    'concept.preferences.drawing.click_style',
    'concept.preferences.drawing.lasso_direction',
    'concept.preferences.drawing.miscellaneous',
  ];
  assertOrder(page, order, 'Drawing page block order');

  // The page still defines the neutral reason and the disabled row helper.
  assert.ok(page.includes('function unavailable(t: Translator): string {'));
  assert.ok(page.includes('function DisabledCheck('));
  assert.match(page, /title=\{unavailable\(t\)\}/);
  assert.equal(page.split('readOnly').length - 1, 1, 'only the disabled helper carries readOnly');
  assert.ok(
    page.indexOf('readOnly') < page.indexOf('export function ConceptPreferencesDrawingPage('),
    'readOnly belongs to the disabled helper, not the live page',
  );
  for (const id of [
    'concept-preferences-click-drag',
    'concept-preferences-auto-detect',
    'concept-preferences-click-move',
    'concept-preferences-continue-line',
    'concept-preferences-lasso-cw',
    'concept-preferences-lasso-ccw',
    'concept-preferences-crosshairs',
    'concept-preferences-disable-prepick',
    'concept-preferences-rotation-grips',
  ]) {
    assert.ok(page.includes(`id="${id}"`), `${id} stays in the disabled rows`);
  }
  assert.ok(page.includes('name="concept-preferences-click-style"'));
  assert.ok(page.includes('name="concept-preferences-lasso"'));
  assert.ok(page.includes('indent'));

  // The real control markup moved out of the page with its group key.
  for (const view of VIEWS) {
    const source = sources[view.file];
    assert.ok(!page.includes(view.titleKey), `${view.titleKey} moved out of the page`);
    assert.ok(source.includes(view.titleKey), `${view.titleKey} lives in ${view.name}`);
  }
  for (const needle of [
    'type="number"',
    'concept-preferences__input',
    'concept-preferences__inline',
    'concept-preferences__unit',
    'concept-preferences__hint',
    'concept-preferences-show-grid',
    'concept-preferences-axes',
  ]) {
    assert.ok(!page.includes(needle), `the page no longer renders ${needle}`);
  }
});

test('the four display views keep their named exports, props and real control order', async () => {
  for (const view of VIEWS) {
    const source = await readModule(view.file);
    assert.match(source, new RegExp(`export function ${view.name}\\(`));
    assert.match(source, /return \(\s*<section className="concept-preferences__group">/);
    assert.equal(source.split('className="concept-preferences__group"').length - 1, 1, `${view.name} one group`);
    assert.ok(source.includes(`{t('${view.titleKey}')}`), `${view.name} group title`);
    assert.doesNotMatch(source, /readOnly/, `${view.name} live controls stay editable`);

    // Explicit display props: translator, draft, ready/busy flags and callbacks.
    for (const [name, kind] of view.callbacks) {
      assert.ok(source.includes(`readonly ${name}: (value: ${kind}) => void;`), `${view.name}: ${name} prop`);
      assert.ok(source.includes(`${name},`), `${view.name}: ${name} destructured`);
    }
    for (const needle of [
      'readonly t: Translator;',
      'readonly draft: ConceptPreferencesDraft;',
      'readonly busy: boolean;',
      'readonly settingsReady: boolean;',
    ]) {
      assert.ok(source.includes(needle), `${view.name}: ${needle}`);
    }

    // Every boolean control keeps its availability, staged value, busy disable,
    // neutral title and staged callback.
    for (const [field, available, handler] of view.booleans) {
      const title = available.replace(/Available$/, 'Title');
      assert.ok(source.includes(`const ${available} = settingsReady && draft.${field} !== null;`), `${view.name}: ${available}`);
      assert.ok(source.includes(`const ${title} = `), `${view.name}: ${title}`);
      assert.ok(source.includes(`checked={draft.${field} === true}`), `${view.name}: ${field} checked`);
      assert.ok(source.includes(`disabled={!${available} || busy}`), `${view.name}: ${field} disabled`);
      assert.ok(source.includes(`title={${title}}`), `${view.name}: ${field} title`);
      assert.ok(
        source.includes(`concept-preferences__label\${${available} ? '' : ' concept-preferences__label--disabled'}`),
        `${view.name}: ${field} label class`,
      );
      assert.ok(source.includes(`onChange={event => ${handler}(event.target.checked)}`), `${view.name}: ${field} change`);
    }

    // Every numeric field keeps its exact text draft, range, busy disable,
    // neutral title and staged callback.
    for (const [field, available, handler] of view.texts) {
      const title = available.replace(/Available$/, 'Title');
      assert.ok(source.includes(`const ${available} = settingsReady && draft.${field} !== null;`), `${view.name}: ${available}`);
      assert.ok(source.includes(`const ${title} = `), `${view.name}: ${title}`);
      assert.ok(source.includes(`value={draft.${field} ?? ''}`), `${view.name}: ${field} value`);
      assert.ok(source.includes(`disabled={!${available} || busy}`), `${view.name}: ${field} disabled`);
      assert.ok(source.includes(`title={${title}}`), `${view.name}: ${field} title`);
      assert.ok(
        source.includes(`concept-preferences__label\${${available} ? '' : ' concept-preferences__label--disabled'}`),
        `${view.name}: ${field} label class`,
      );
      assert.ok(source.includes(`onChange={event => ${handler}(event.target.value)}`), `${view.name}: ${field} change`);
    }

    // Every control id and label association is preserved in its view.
    for (const id of view.ids) {
      assert.ok(source.includes(`id="${id}"`), `${view.name}: id ${id}`);
      assert.ok(source.includes(`htmlFor="${id}"`), `${view.name}: htmlFor ${id}`);
    }
    assertOrder(source, view.ids.map(id => `id="${id}"`), view.name);
  }

  // Shared range constants stay attached to the numeric controls moved out.
  const grid = await readModule(GRID);
  const selection = await readModule(SELECTION);
  const pointer = await readModule(POINTER);
  for (const [source, pairs] of [
    [grid, [
      ['min', 'CROSSHAIR_SIZE_MIN'],
      ['max', 'CROSSHAIR_SIZE_MAX'],
      ['min', 'PICKBOX_SIZE_MIN'],
      ['max', 'PICKBOX_SIZE_MAX'],
    ]],
    [selection, [
      ['min', 'APERTURE_SIZE_MIN'],
      ['max', 'APERTURE_SIZE_MAX'],
      ['min', 'GRIP_SIZE_MIN'],
      ['max', 'GRIP_SIZE_MAX'],
      ['min', 'GRIP_OBJ_LIMIT_MIN'],
      ['max', 'GRIP_OBJ_LIMIT_MAX'],
      ['min', 'SNAP_SPACING_MIN'],
      ['max', 'SNAP_SPACING_MAX'],
    ]],
    [pointer, [
      ['min', 'ORBIT_SENSITIVITY_MIN'],
      ['max', 'ORBIT_SENSITIVITY_MAX'],
      ['min', 'PINCH_PAN_DEADZONE_MIN'],
      ['max', 'PINCH_PAN_DEADZONE_MAX'],
      ['min', 'PINCH_ZOOM_DEADZONE_MIN'],
      ['max', 'PINCH_ZOOM_DEADZONE_MAX'],
    ]],
  ]) {
    for (const [attribute, constant] of pairs) {
      assert.ok(source.includes(`${attribute}={${constant}}`), `${attribute}={${constant}}`);
    }
  }
  assert.match(selection, /min=\{SNAP_SPACING_MIN\}[\s\S]{0,80}max=\{SNAP_SPACING_MAX\}[\s\S]{0,80}step="any"/);
  assert.match(pointer, /min=\{ORBIT_SENSITIVITY_MIN\}[\s\S]{0,80}max=\{ORBIT_SENSITIVITY_MAX\}[\s\S]{0,80}step="any"/);
});

test('the split views import only their display boundary and have no cycle back', async () => {
  const page = await readModule(PAGE);
  const viewImports = {
    [GRID]: ['../../i18n.ts', './ConceptPreferencesStaticPages.tsx', './preferences-draft-defaults.ts', './preferences-draft.ts', 'react'],
    [HELPERS]: ['../../i18n.ts', './ConceptPreferencesStaticPages.tsx', './preferences-draft.ts', 'react'],
    [SELECTION]: ['../../i18n.ts', './ConceptPreferencesStaticPages.tsx', './preferences-draft-defaults.ts', './preferences-draft.ts', 'react'],
    [POINTER]: ['../../i18n.ts', './ConceptPreferencesStaticPages.tsx', './preferences-draft-defaults.ts', './preferences-draft.ts', 'react'],
  };
  for (const [file, expected] of Object.entries(viewImports)) {
    const source = await readModule(file);
    assert.deepEqual(importSet(source), expected, `${file} import set`);
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${file}: explicit ${match[1]}`);
    }
    assert.ok(source.includes("import type { Translator } from '../../i18n.ts';"), `${file}: translator type`);
    assert.ok(source.includes("import type { ConceptPreferencesDraft } from './preferences-draft.ts';"), `${file}: draft type`);
    assert.ok(source.includes("import { unavailable } from './ConceptPreferencesStaticPages.tsx';"), `${file}: shared neutral helper`);
    assert.doesNotMatch(source, /^import ['"]/m, `${file}: no side-effect import`);
    assert.doesNotMatch(source, /from ['"][^'"]*ConceptPreferencesDrawingPage[^'"]*['"]/, `${file}: no page import`);
    assert.doesNotMatch(source, /from ['"][^'"]*ConceptPreferencesDialog[^'"]*['"]/, `${file}: no dialog import`);
    assert.doesNotMatch(source, /from ['"][^'"]*DrawingPreferences[^'"]*['"]/, `${file}: no sibling view import`);
    assert.ok(!source.includes('invoke('), `${file}: no invoke`);
    assert.ok(!source.includes('preferences-dialog'), `${file}: no dialog helper`);
    assert.ok(!source.includes('preferences-draft-transitions'), `${file}: no write plan`);
    assert.ok(!source.includes('../host/'), `${file}: no host adapter`);
    assert.ok(!source.includes('shell/'), `${file}: no shell store`);
  }

  // No dependency of the views imports any view back, so no cycle exists.
  for (const file of [
    'domains/concept/ConceptPreferencesStaticPages.tsx',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'i18n.ts',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, /DrawingPreferences(Grid|Helpers|Selection|Pointer)/, `${file}: no cycle`);
  }
  assert.match(page, /import \{ DrawingPreferencesGrid \} from '\.\/DrawingPreferencesGrid\.tsx';/);
  assert.match(page, /import \{ DrawingPreferencesHelpers \} from '\.\/DrawingPreferencesHelpers\.tsx';/);
  assert.match(page, /import \{ DrawingPreferencesSelection \} from '\.\/DrawingPreferencesSelection\.tsx';/);
  assert.match(page, /import \{ DrawingPreferencesPointer \} from '\.\/DrawingPreferencesPointer\.tsx';/);
});

test('the views are display-only and the page and views own no state', async () => {
  const page = await readModule(PAGE);
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const viewSources = [];
  for (const view of VIEWS) viewSources.push([view, await readModule(view.file)]);
  const combined = [page, ...viewSources.map(([, source]) => source)].join('\n');

  // No hooks, stores, commands, IPC, storage, DOM listeners or writes anywhere
  // in the split files.
  assert.equal((combined.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'no state hook');
  assert.equal((combined.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no ref hook');
  assert.equal((combined.match(/\buseEffect\(/g) ?? []).length, 0, 'no effect hook');
  assert.doesNotMatch(combined, /\buse(SyncExternalStore|Memo|Reducer|Callback|LayoutEffect)\b/);
  for (const forbidden of [
    'useShell', 'invoke(', 'cad_command', 'cad_status', 'cad_set_', 'writeSetting',
    'readSettings', 'setDraft(', 'withConceptPreferences', 'submitCommand',
    'localStorage', 'sessionStorage', 'createPortal', 'addEventListener',
    'window.', 'document.', 'readSettings(invoke)',
  ]) {
    assert.ok(!combined.includes(forbidden), `the split modules must not contain ${forbidden}`);
  }

  // The page only forwards props: it never calls a staging callback and never
  // carries setting keys, ranges or persisted values.
  assert.doesNotMatch(page, /on[A-Z][A-Za-z]+\(/, 'the page does not call its callbacks');
  assert.doesNotMatch(page, /_SETTING/);
  assert.doesNotMatch(page, /_SIZE_(MIN|MAX)|_MIN\b|_MAX\b/);
  assert.ok(!page.includes('event =>'), 'the page adds no event handlers of its own');
  assert.ok(!page.includes('concept-preferences.css'), 'no stylesheet import');
  for (const [view, source] of viewSources) {
    assert.ok(!source.includes('concept-preferences.css'), `${view.name}: no stylesheet import`);
  }

  // The dialog state hook stays the single state owner and the write/confirm
  // path; the window renders its result.
  for (const needle of [
    'const [draft, setDraft] = useState<ConceptPreferencesDraft>',
    'const [baseline, setBaseline] = useState<ConceptPreferencesSettings | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
    'writeSetting(invoke, write.key, write.value)',
    'settleConceptPreferencesSettings(invoke, planned.writes)',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const sources = {};
  for (const view of VIEWS) sources[view.file] = await readModule(view.file);
  const page = await readModule(PAGE);
  sources[PAGE] = page;

  const pageLines = physicalLines(page);
  assert.ok(pageLines >= 120 && pageLines <= 300, `ConceptPreferencesDrawingPage.tsx is ${pageLines} lines`);
  assert.ok(pageLines < 588, 'the page shrank from its pre-split 588 lines');
  for (const view of VIEWS) {
    const lines = physicalLines(sources[view.file]);
    assert.ok(lines > 0 && lines <= 1000, `${view.file} is ${lines} lines`);
  }

  for (const [file, source] of Object.entries(sources)) {
    const name = file.split('/').pop();
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), CODE_BANNED, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
  }

  // Every literal copy key the split files render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set();
  for (const source of Object.values(sources)) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 40, 'the split files render the catalog copy');
  for (const key of keys) {
    assert.match(key, /^(concept\.preferences\.|options\.)/, key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
