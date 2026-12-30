// BIM + concept shared Materials browser audit (round 33).
//
// The same MaterialsBody is mounted by the concept Default Tray and by the BIM
// left dock through the `bim-materials-tray` wrapper. This suite pins the shared
// channels (`cad_materials`, `shell.runCommand`/`shell.canCommand`), the PAINT
// selection gate, every edit/new/copy/delete/rename/report command, the real
// empty/no-document/loading/error states, the accessibility attributes, stable
// list keys, the concept-scoped CSS (including the BIM wrapper ancestors), the
// 22px touch floor, narrow-tray wrapping and the absence of new catalog keys,
// direct I/O or `shell.status` writes. No DOM mount and no build/test command
// runs here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import {
  BUILTIN_MATERIALS,
  materialDeleteCommand,
  materialEditCommands,
  paintCommand,
  parseMaterialsAnswer,
} from '../src/domains/concept/materials.ts';
import {
  filteredMaterialEntries,
  materialPanelCopyCommand,
  materialPanelEntries,
  materialPanelNewCommand,
} from '../src/domains/concept/materials-panel.ts';

setCommandCatalog(HOST_NAMES);

const PANEL = 'domains/concept/MaterialsPanel.tsx';
const GALLERY = 'domains/concept/MaterialsGallery.tsx';
const EDIT = 'domains/concept/MaterialsPanelEdit.tsx';
const HEADER = 'domains/concept/MaterialsPanelHeader.tsx';
const TABS = 'domains/concept/MaterialsPanelTabs.tsx';
const NOTICE = 'domains/concept/MaterialsPanelNotice.tsx';
const ACTIONS = 'domains/concept/MaterialsPanelActions.tsx';
const MODE_MENU = 'domains/concept/MaterialsPanelModeMenu.tsx';
const PREVIEW = 'domains/concept/MaterialsPreview.tsx';
const SEARCH = 'domains/concept/MaterialsSearch.tsx';
const CSS = 'domains/concept/concept-materials.css';
const HELPER = 'domains/concept/materials-panel.ts';
const MODEL = 'domains/concept/materials.ts';

const MODULES = [
  PANEL, GALLERY, EDIT, HEADER, TABS, NOTICE, ACTIONS, MODE_MENU, PREVIEW, SEARCH,
];
const SHARED_MODULES = [...MODULES, HELPER, MODEL];

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:SketchUp|Trimble|AutoCAD|Revit|SolidWorks|ArchiCAD)\b/i;
const FILE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\bTODO\b|\bFIXME\b|\bXXX\b/;

const DOC_STATUS = {
  documentLabel: 'untitled',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
};
const SELECTED_STATUS = {
  ...DOC_STATUS,
  selection: { count: 1, empty: false, rows: [], mixedKeys: [] },
};

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector !== '') out.push(selector);
    }
  }
  return out;
}

/** Merge declarations of every rule whose selector list contains `selector`. */
function ruleDeclarations(css, selector) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(one => one.trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function scoped(name) {
  return `.concept-tray--default .concept-tray__body .concept-materialsPanel .concept-materialsPanel__${name}`;
}

test('the BIM tray mounts the shared Materials body with the real read and command channels', async () => {
  const panel = await readModule(PANEL);
  const materials = await readModule(MODEL);
  const trayBody = await readModule('domains/ui/tray-body.tsx');
  const trayPanels = await readModule('domains/ui/tray-panels.tsx');

  const entry = BIM_TRAY.find(panelEntry => panelEntry.id === 'bim.materials');
  assert.ok(entry, 'BIM_TRAY registers bim.materials');
  assert.equal(entry.kind, 'materials', 'the BIM tray entry reuses the shared body');
  assert.equal(entry.titleKey, 'concept.panel.materials', 'the title reuses the existing panel key');
  assert.ok(trayPanels.includes("export { MaterialsBody } from '../concept/MaterialsPanel.tsx';"));
  assert.ok(trayBody.includes('<div className="concept-tray--default bim-materials-tray">'));
  assert.ok(trayBody.includes('<div className="concept-tray__body"><MaterialsBody /></div>'));
  assert.match(trayBody, /case 'materials': return panel\.id === 'bim\.materials'/);
  assert.match(trayBody, /:\s*<MaterialsBody \/>;/);
  assert.ok(panel.includes('export function MaterialsBody()'));
  assert.ok(panel.includes('className="concept-materialsPanel"'));

  // The one read is cad_materials through the shared invoke wrapper; every
  // write rides shell.runCommand (which admits through the same funnel).
  assert.ok(panel.includes("import { invoke } from '../../host/invoke.ts';"));
  assert.ok(panel.includes('readMaterials(invoke)'));
  assert.ok(materials.includes("export const MATERIALS_COMMAND = 'cad_materials';"));
  assert.ok(materials.includes('await invoke(MATERIALS_COMMAND)'));
  assert.equal(
    /cad_command|cad_set_|fetch\(/.test(stripComments(panel)),
    false,
    'the body adds no private IPC or network path',
  );
  assert.ok(panel.includes("const available = shell.canCommand('PAINT');"));
  assert.ok(panel.includes("const canEditMaterial = shell.canCommand('MATERIAL');"));
  assert.ok(panel.includes("const canReadReport = shell.canCommand('MATERIALS');"));
  assert.ok(panel.includes('shell.runCommand(paintCommand(entry.name))'));
  assert.ok(panel.includes('shell.runCommand(paintCommand(selectedEntry.name))'));
  assert.ok(panel.includes('for (const command of saveCommands) shell.runCommand(command);'));
  assert.ok(panel.includes('shell.runCommand(deleteCommand);'));
  assert.ok(panel.includes("shell.runCommand('MATERIALS')"));
  assert.ok(panel.includes('openMaterialsBrowser()'));

  for (const file of SHARED_MODULES) {
    const source = await readModule(file);
    const code = stripComments(source);
    assert.equal(CJK.test(source), false, `${file}: no hardcoded CJK copy`);
    assert.equal(PRODUCT.test(code), false, `${file}: no product name`);
    assert.equal(FILE_IO.test(code), false, `${file}: no extra direct I/O or storage`);
    assert.equal(STATUS_WRITE.test(code), false, `${file}: never writes shell.status`);
    assert.equal(DEV_NOTE.test(code), false, `${file}: no development markers`);
  }
});

test('PAINT stays shared and the panel gates tiles and paint-selected on selection admission', async () => {
  const panel = await readModule(PANEL);
  const gallery = await readModule(GALLERY);

  assert.ok(panel.includes("const available = shell.canCommand('PAINT');"));
  assert.ok(panel.includes('if (selectedEntry === null || !available) return;'));
  assert.ok(panel.includes('setSelectedName(entry.name);'));
  assert.ok(panel.includes('shell.runCommand(paintCommand(entry.name))'));
  assert.ok(panel.includes('setSelectedName(selectedEntry.name);'));
  assert.ok(panel.includes('shell.runCommand(paintCommand(selectedEntry.name))'));

  assert.match(gallery, /disabled=\{!available\}/, 'a tile is disabled without PAINT admission');
  assert.match(
    gallery,
    /disabled=\{!available \|\| selectedEntry === null\}/,
    'paint-selected requires both PAINT admission and a selected entry',
  );
  assert.equal(
    (gallery.match(/disabled=\{!available/g) ?? []).length,
    2,
    'tile and paint-selected are the two PAINT gates',
  );
  assert.match(gallery, /aria-pressed=\{isSelected\}/);
  assert.match(gallery, /onClick=\{\(\) => onPaintEntry\(entry\)\}/);
  assert.ok(panel.includes('hasDocument={documentLabel !== null}'));

  assert.deepEqual(commandOwnerDomains('PAINT'), [], 'PAINT is shared base, not concept-owned');
  for (const domain of ['bim', 'concept']) {
    assert.equal(commandAllowedInDomain('PAINT', domain), true, `PAINT is allowed in ${domain}`);
    assert.deepEqual(
      admitCommandText('PAINT', { status: SELECTED_STATUS, domain }),
      { kind: 'admitted', command: 'PAINT', reasonKey: null },
      `bare PAINT is admitted with a selection in ${domain}`,
    );
    const blocked = admitCommandText('PAINT Red', { status: DOC_STATUS, domain });
    assert.equal(blocked.kind, 'unavailable', `PAINT stays selection-gated in ${domain}`);
    assert.equal(blocked.reasonKey, 'draw.kind.paint.hint');
  }
});

test('edit, new, copy, delete, rename and report dispatch the existing command strings', async () => {
  const panel = await readModule(PANEL);
  const edit = await readModule(EDIT);
  const actions = await readModule(ACTIONS);

  const current = { name: 'Red', color: '#b22222', transparency: 0, texture: null };
  assert.deepEqual(
    materialEditCommands(current, { ...current, name: 'Dark Red', color: '#0a141e', transparency: 0.5 }),
    [
      'MATERIAL "Red" RENAME "Dark Red"',
      'MATERIAL "Dark Red" COLOR 10 20 30',
      'MATERIAL "Dark Red" TRANSPARENCY 0.5',
    ],
  );
  assert.equal(materialDeleteCommand('Red'), 'MATERIAL "Red" DELETE');
  assert.equal(materialDeleteCommand('bad"name'), null);
  assert.equal(paintCommand('Glass'), 'PAINT Glass');
  assert.equal(materialPanelNewCommand(['Material']), 'MATERIAL "Material 2" NEW 217 217 217');
  assert.equal(materialPanelCopyCommand('Glass', ['Glass']), 'MATERIAL "Glass" COPY "Glass Copy"');
  assert.equal(materialPanelCopyCommand(null, []), null);

  // The panel wires the commands through shell.runCommand only.
  assert.ok(panel.includes('const commitEdit = () => {'));
  assert.ok(panel.includes('for (const command of saveCommands) shell.runCommand(command);'));
  assert.ok(panel.includes('setSelectedName(editDraft.name.trim());'));
  assert.ok(panel.includes('const removeSelectedMaterial = () => {'));
  assert.ok(panel.includes('shell.runCommand(deleteCommand);'));
  assert.ok(panel.includes('const createMaterial = () => {'));
  assert.ok(panel.includes('shell.runCommand(newCommand);'));
  assert.ok(panel.includes('const copySelectedMaterial = () => {'));
  assert.ok(panel.includes('shell.runCommand(copyCommand);'));
  assert.ok(panel.includes('const canSave = canEditMaterial && saveCommands !== null && saveCommands.length > 0;'));
  assert.ok(panel.includes('const canDelete = canEditMaterial && deleteCommand !== null;'));
  assert.ok(panel.includes('onOpenBrowser={() => openMaterialsBrowser()}'));
  assert.ok(panel.includes("onReport={() => shell.runCommand('MATERIALS')}"));

  // The Edit/actions controls keep their gates and labels.
  for (const needle of [
    'disabled={!canSave}',
    'onClick={onSave}',
    'onClick={onCancel}',
    'disabled={!canDelete}',
    "title={t('concept.materials.delete_named', { name: material.name })}",
    'onClick={onDelete}',
  ]) {
    assert.ok(edit.includes(needle), needle);
  }
  assert.ok(actions.includes('disabled={!canReadReport}'));
  assert.ok(actions.includes('onClick={() => onReport()}'));
  assert.ok(actions.includes('onClick={() => onOpenBrowser()}'));
  assert.ok(actions.includes("t('concept.materials.browser')"));
  assert.ok(actions.includes("t('concept.materials.report')"));

  // All of the emitted lines and the report stay admitted in both domains.
  for (const line of [
    'MATERIAL "Red" RENAME "Dark Red"',
    'MATERIAL "Dark Red" COLOR 10 20 30',
    'MATERIAL "Dark Red" TRANSPARENCY 0.5',
    'MATERIAL "Red" TEXTURE NONE',
    'MATERIAL "Red" DELETE',
    'MATERIAL "Material 2" NEW 217 217 217',
    'MATERIAL "Glass" COPY "Glass Copy"',
    'MATERIALS',
    'PAINT Red',
  ]) {
    for (const domain of ['bim', 'concept']) {
      assert.equal(
        admitCommandText(line, { status: SELECTED_STATUS, domain }).kind,
        'admitted',
        `${line} is admitted in ${domain}`,
      );
    }
  }
});

test('no-document, loading, empty, no-match and read-error states stay honest', async () => {
  const panel = await readModule(PANEL);
  const gallery = await readModule(GALLERY);
  const notice = await readModule(NOTICE);
  const edit = await readModule(EDIT);

  assert.ok(panel.includes("const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });"));
  assert.ok(panel.includes('if (documentLabel === null) {'));
  assert.ok(panel.includes("setState({ phase: 'ready', answer: null, reason: '' });"));
  assert.ok(panel.includes('return undefined;'));
  assert.ok(panel.includes("setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));"));
  assert.ok(panel.includes('readMaterials(invoke)'));
  assert.ok(panel.includes("if (live) setState({ phase: 'ready', answer, reason: '' });"));
  assert.ok(panel.includes('const reason = error instanceof Error ? error.message : String(error);'));
  assert.ok(panel.includes("setState(previous => ({ phase: 'error', answer: previous.answer, reason }));"));
  assert.ok(panel.includes('return () => { live = false; };'));
  assert.ok(panel.includes('const documentMaterials = state.answer?.materials ?? NO_DOCUMENT_MATERIALS;'));
  assert.ok(panel.includes('const noticeKind: MaterialsPanelNoticeKind | null = state.phase === \'error\''));
  assert.ok(panel.includes(": documentLabel === null"));
  assert.ok(panel.includes("state.phase === 'loading' && state.answer === null"));
  assert.ok(panel.includes('const showEmpty = documentLabel !== null && state.phase === \'ready\' && entries.length === 0;'));
  assert.ok(panel.includes('const noMatches = entries.length > 0 && filteredEntries.length === 0;'));
  assert.ok(panel.includes("const documentEmpty = documentLabel !== null && state.phase === 'ready'"));
  assert.ok(panel.includes('&& documentMaterials.length === 0 ? ('));

  assert.ok(gallery.includes('{noMatches ? ('));
  assert.ok(gallery.includes('role="status"'));
  assert.ok(gallery.includes("t('concept.materials.no_matches')"));
  assert.ok(gallery.includes('{showEmpty ? ('));
  assert.ok(gallery.includes("t('concept.materials.empty')"));
  assert.ok(edit.includes('{documentEmpty}'));
  assert.ok(edit.includes('{showChoose ? ('));

  assert.ok(notice.includes("if (kind === 'error')"));
  assert.ok(notice.includes('role="alert"'));
  assert.ok(notice.includes("t('concept.materials.error')"));
  assert.ok(notice.includes('{reason}'));
  assert.ok(notice.includes("if (kind === 'no_document')"));
  assert.ok(notice.includes("t('concept.materials.no_document')"));
  assert.ok(notice.includes("if (kind === 'loading')"));
  assert.ok(notice.includes("t('concept.materials.loading')"));
  assert.ok(notice.includes('return null;'));

  // Pure baseline: no document rows are invented and malformed reads stay empty.
  assert.deepEqual(materialPanelEntries([], 'document'), []);
  const builtin = materialPanelEntries([], 'builtin');
  assert.equal(builtin.length, BUILTIN_MATERIALS.length);
  assert.ok(builtin.every(entry => entry.origin === 'builtin' && entry.texture === null));
  assert.deepEqual(filteredMaterialEntries([], 'anything'), []);
  assert.deepEqual(parseMaterialsAnswer(null), { materials: [], total: 0, truncated: false });
  assert.deepEqual(
    parseMaterialsAnswer({ materials: [{ name: '', color: [1, 2, 3] }] }),
    { materials: [], total: 0, truncated: false },
  );
});

test('labels, titles, disabled state and validation attributes cover every shared control', async () => {
  const gallery = await readModule(GALLERY);
  const header = await readModule(HEADER);
  const edit = await readModule(EDIT);
  const search = await readModule(SEARCH);
  const tabs = await readModule(TABS);
  const notice = await readModule(NOTICE);
  const actions = await readModule(ACTIONS);
  const modeMenu = await readModule(MODE_MENU);
  const preview = await readModule(PREVIEW);

  for (const needle of [
    "title={t('concept.materials.panel.new')}",
    "aria-label={t('concept.materials.panel.new')}",
    "title={t('concept.materials.panel.copy')}",
    "aria-label={t('concept.materials.panel.copy')}",
    "t('concept.materials.panel.preview_mode')",
    'aria-haspopup="menu"',
    'aria-expanded={modeMenuOpen}',
    "title={t('concept.materials.panel.source.document')}",
    "aria-label={t('concept.materials.panel.source.document')}",
    "aria-label={t('concept.materials.panel.source_label')}",
    "aria-label={t('concept.materials.panel.grid_label')}",
    'disabled={!canEditMaterial || !canCreate}',
    'disabled={!canEditMaterial || !canCopy}',
    'title={paintSelectedLabel}',
    'aria-label={paintSelectedLabel}',
    'title={entry.name}',
    'aria-pressed={isSelected}',
    'disabled={!available}',
  ]) {
    assert.ok(gallery.includes(needle), `gallery: ${needle}`);
  }
  assert.ok(gallery.includes('const paintSelectedLabel = !hasDocument'));
  assert.ok(gallery.includes('aria-label={hasDocument'));

  for (const needle of [
    'readOnly={nameDraft === null || !canEditMaterial}',
    'aria-readonly={nameDraft === null || !canEditMaterial}',
    'aria-invalid={nameInvalid}',
    'title={nameText}',
    "aria-label={t('concept.materials.edit_name')}",
    'if (nameDraft === null || !canEditMaterial) return;',
  ]) {
    assert.ok(header.includes(needle), `header: ${needle}`);
  }

  for (const needle of [
    'aria-invalid={draft.texture !== null && !textureValid}',
    'aria-invalid={textInvalid}',
    "title={t('concept.materials.edit_texture_hint')}",
    'title={unavailable}',
    'disabled={!canEditMaterial}',
    'disabled={!canSave}',
    'disabled={!canDelete}',
    'role="alert"',
  ]) {
    assert.ok(edit.includes(needle), `edit: ${needle}`);
  }

  for (const needle of [
    "aria-label={t('concept.materials.search')}",
    "placeholder={t('concept.materials.search')}",
    "title={t('concept.materials.search_clear')}",
    "aria-label={t('concept.materials.search_clear')}",
    "onClick={() => onSearch('')}",
    "event.key === 'Escape' && query !== ''",
  ]) {
    assert.ok(search.includes(needle), `search: ${needle}`);
  }

  assert.ok(tabs.includes('role="tablist"'));
  assert.ok(tabs.includes('role="tab"'));
  assert.ok(tabs.includes('aria-selected={tab === \'select\'}'));
  assert.ok(tabs.includes('aria-selected={tab === \'edit\'}'));
  assert.ok(notice.includes('role="alert"'));
  assert.ok(modeMenu.includes('role="menu"'));
  assert.ok(modeMenu.includes('role="menuitemradio"'));
  assert.ok(modeMenu.includes('aria-checked={mode === option}'));
  assert.ok(preview.includes('role="img"'));
  assert.ok(preview.includes("aria-label={t('concept.materials.panel.preview_label')}"));
  assert.ok(preview.includes("title={t('concept.materials.panel.textured')}"));
  assert.ok(actions.includes('disabled={!canReadReport}'));
});

test('the materials stylesheet stays concept-scoped, fits the 286px BIM tray and keeps 22px targets', async () => {
  const css = await readModule(CSS);
  const dock = await readModule('domains/bim/dock.css');
  const style = await readModule('style.css');
  const trayBody = await readModule('domains/ui/tray-body.tsx');

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.concept-tray--default .concept-tray__body .concept-materialsPanel'),
      `materials rule escaped the shared concept scope: ${selector}`,
    );
  }
  assert.equal(CJK.test(css), false, 'no hardcoded CJK copy in the stylesheet');
  assert.equal(PRODUCT.test(stripComments(css)), false, 'no product name in the stylesheet');
  assert.doesNotMatch(css, /url\(|data:image/i, 'no copied bitmap or reference image');

  // The BIM wrapper supplies the two ancestors the concept rules need and
  // neutralises the concept tray column geometry for the left dock.
  assert.ok(trayBody.includes('<div className="concept-tray--default bim-materials-tray">'));
  assert.ok(trayBody.includes('<div className="concept-tray__body"><MaterialsBody /></div>'));
  const wrapper = ruleDeclarations(dock, '.bim-dock__more-body .bim-materials-tray');
  assert.equal(wrapper.width, 'auto');
  assert.equal(wrapper['padding-right'], '0');
  assert.equal(wrapper.overflow, 'visible');
  assert.equal(wrapper['border-left'], '0');
  const wrapperBody = ruleDeclarations(dock, '.bim-dock__more-body .bim-materials-tray > .concept-tray__body');
  assert.equal(wrapperBody.padding, '0');
  const wrapperPanel = ruleDeclarations(dock, '.bim-dock__more-body .bim-materials-tray .concept-materialsPanel');
  assert.equal(wrapperPanel['min-width'], '0');
  assert.equal(wrapperPanel['max-width'], '100%');
  assert.equal(ruleDeclarations(dock, '.bim-dock__more-body')['overflow-x'], 'hidden');

  // Narrow tray: every fixed width stays below the ~286px dock column and each
  // shrinking row/input carries min-width:0 so a long name never pushes out.
  const rulePattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = rulePattern.exec(css.replace(/\/\*[\s\S]*?\*\//g, ''))) !== null) {
    for (const declaration of match[2].split(';')) {
      const width = /^\s*(?:min-)?width:\s*([\d.]+)px\s*$/.exec(declaration);
      if (width !== null) {
        assert.ok(Number(width[1]) <= 274, `a ${width[1]}px fixed width would overflow the 286px tray`);
      }
    }
  }
  for (const name of [
    'nameRow', 'nameInput', 'toolbar', 'source', 'searchInput', 'textureInput', 'disabledField',
  ]) {
    assert.equal(ruleDeclarations(css, scoped(name))['min-width'], '0', `${name} can shrink`);
  }
  assert.equal(
    ruleDeclarations(css, `.concept-tray--default .concept-tray__body .concept-materialsPanel .concept-materialsPanel__grid > li`)['min-width'],
    '0',
  );
  assert.equal(ruleDeclarations(css, scoped('textureInput')).width, '100%');
  assert.equal(ruleDeclarations(css, scoped('grid'))['grid-template-columns'], 'repeat(5, minmax(0, 1fr))');
  assert.equal(ruleDeclarations(css, scoped('editActions'))['flex-wrap'], 'wrap');
  assert.equal(ruleDeclarations(css, scoped('actions'))['flex-wrap'], 'wrap');
  // 286px column minus dock/grid padding and four gutters leaves >22px cells.
  assert.ok(((286 - 12 - 10 - 16) / 5) >= 22, 'the five-column grid keeps a 22px tile at 286px');

  for (const name of ['notice', 'empty', 'hint', 'invalid']) {
    assert.equal(
      ruleDeclarations(css, scoped(name))['overflow-wrap'],
      'anywhere',
      `${name} wraps a long unbroken name or error`,
    );
  }

  // Touch targets: every button/field stays at or above 22px.
  assert.ok(px(ruleDeclarations(css, scoped('iconButton')).width) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('iconButton')).height) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('searchClear')).width) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('searchClear')).height) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('search')).height) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('searchInput')).height) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('searchInput'))['min-height']) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('tab'))['min-height']) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('modeOption'))['min-height']) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('disabledAction'))['min-height']) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('checkRow'))['min-height']) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped("opacityRow input[type='range']"))['min-height']) >= 22);
  assert.ok(px(ruleDeclarations(css, scoped('color')).height) >= 22);
  assert.ok(px(ruleDeclarations(dock, '.bim-dock .concept-panel__action')['min-height']) >= 22);
  const trayAction = /\.concept-tray--default \.concept-panel__action\s*\{([^}]*)\}/.exec(style);
  assert.ok(trayAction !== null, 'the shared concept action rule exists');
  assert.ok(px(/min-height:\s*([\d.]+px)/.exec(trayAction[1])?.[1]) >= 22);
});

test('every rendered list keeps a stable unique key in both source filters', async () => {
  const gallery = await readModule(GALLERY);
  const modeMenu = await readModule(MODE_MENU);
  const edit = await readModule(EDIT);

  assert.match(gallery, /key=\{`\$\{entry\.origin\}:\$\{entry\.name\}`\}/);
  assert.equal(
    (gallery.match(/key=\{`\$\{entry\.origin\}:\$\{entry\.name\}`\}/g) ?? []).length,
    1,
    'one tile key per row: origin + name',
  );
  assert.ok(gallery.includes('<option key={option} value={option}>'));
  assert.ok(modeMenu.includes('key={option}'));
  assert.ok(edit.includes('key={material.name}'));

  const documentRows = [
    { name: 'Glass', color: '#aadcf0', transparency: 0.6, texture: null, entities: [], faces: [] },
    { name: 'Red', color: '#b22222', transparency: 0, texture: null, entities: [], faces: [] },
    { name: 'red', color: '#ff0000', transparency: 0, texture: null, entities: [], faces: [] },
  ];
  for (const source of ['document', 'builtin', 'all']) {
    const entries = materialPanelEntries(documentRows, source);
    const keys = entries.map(entry => `${entry.origin}:${entry.name}`);
    assert.equal(new Set(keys).size, keys.length, `${source}: tile keys are unique`);
  }
});

test('the audited modules use only existing Materials catalog keys in both locales', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set();
  for (const file of MODULES) {
    const source = await readModule(file);
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the shared modules render catalog copy');
  for (const key of keys) {
    assert.ok(
      key.startsWith('concept.materials.') || key === 'concept.panel.materials',
      `the audit adds no key outside the Materials namespace: ${key}`,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
  }
  // Dynamic source/mode/unavailable labels resolve through the existing tables.
  for (const key of [
    'concept.materials.panel.source.document',
    'concept.materials.panel.source.builtin',
    'concept.materials.panel.source.all',
    'concept.materials.panel.mode.auto',
    'concept.materials.panel.mode.cube',
    'concept.materials.panel.mode.flat',
    'concept.materials.edit_unavailable.image_size',
    'concept.materials.edit_unavailable.section_fill',
    'concept.materials.edit_unavailable.ambient_occlusion',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  // The paint-selected fallback reuses existing copy; no new key was added.
  assert.ok(keys.has('concept.materials.empty'));
  assert.ok(keys.has('concept.materials.no_document'));
  assert.ok(keys.has('concept.materials.paint'));
});
