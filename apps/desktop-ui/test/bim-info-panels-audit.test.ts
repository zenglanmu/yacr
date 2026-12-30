// BIM information/preset panels audit.
//
// These panels are thin views over host-owned document tables or host reads:
// `PHASING`/`COLORSCHEME`/`WORKSETS`/`LINK*`/`COVER`/`LEVEL*` dispatch ordinary
// command lines on the shell funnel, while the System Browser reads
// `cad_bim_query`, Add-ins reads the plugin registry and the BIM Browse panel
// reads/selects through the one host seam. This suite pins the visible state
// contracts (empty/no-document/error), the input gates that mirror the host,
// accessibility attributes, stable list keys, catalog-key closure, and the
// scoped CSS/overflow/touch conventions. It reads source and runs the pure
// models only (no DOM mount, no build/test command).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule, readCatalog } from './helpers.ts';
import {
  PHASING_NAME_MAX_CHARS,
  normalizedPhasingName,
  phasingCommand,
} from '../src/domains/bim/phasing-model.ts';
import {
  COLOR_SCHEME_LABEL_MAX_CHARS,
  colorSchemeCommand,
  colorSchemeInputError,
  normalizedColorSchemeColor,
  normalizedColorSchemeLabel,
} from '../src/domains/bim/color-scheme-model.ts';
import {
  WORKSETS_NAME_MAX_CHARS,
  normalizedWorksetsName,
  worksetsCommand,
  worksetsNameError,
  worksetsReloadCommand,
  worksetsSyncCommand,
} from '../src/domains/bim/worksets-model.ts';
import {
  linkCommand,
  linkIfcCommand,
  linkPathError,
  linkRevitCommand,
  normalizedLinkPath,
} from '../src/domains/bim/link-model.ts';
import {
  COVER_MAX_DISTANCE,
  COVER_NAME_MAX_CHARS,
  coverCommand,
  coverInputError,
  parseCoverDistance,
} from '../src/domains/bim/cover-model.ts';
import {
  levelAddCommand,
  levelDeleteCommand,
  levelElevationCommand,
  levelRenameCommand,
  levelRows,
  parseElevation,
} from '../src/domains/bim/level-model.ts';
import { levelsOf } from '../src/cad/cad-status-shape.ts';
import {
  SYSTEM_BROWSER_CATEGORIES,
  systemBrowserGroups,
} from '../src/domains/bim/system-browser-model.ts';
import {
  MAX_SYSTEM_BROWSER_ROWS,
  loadSystemBrowserRows,
} from '../src/domains/bim/system-browser-load.ts';
import {
  addinKindLabelKey,
  addinListPhase,
  addinRows,
  addinStatusLabelKey,
  addinSummary,
} from '../src/domains/bim/addins-model.ts';
import { BIM_UNSUPPORTED_MARKER } from '../src/bim/bim-query.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD)\b/i;
const FILE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\bTODO\b|\bFIXME\b|\bXXX\b/;

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Declarations of every rule whose selector starts its own line. */
function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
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

/** Every comma-separated selector in a stylesheet. */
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

/** Literal `t('key')` calls plus model key literals, for key closure checks. */
function keyClosure(text) {
  return [...new Set([...text.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
}

function modelKeyLiterals(text) {
  return [...new Set(
    [...text.matchAll(/'((?:bim|domain|tool|plot|host)\.[A-Za-z0-9_.]+)'/g)]
      .map(match => match[1]),
  )].sort();
}

const SIMPLE_FORM_PANELS = [
  {
    label: 'phasing',
    tsx: 'domains/bim/BimPhasing.tsx',
    model: 'domains/bim/phasing-model.ts',
    css: 'domains/bim/phasing.css',
    block: 'bim-phasing',
    inputLabels: ['bim.phasing.name'],
    componentKeys: ['bim.phasing.apply', 'bim.phasing.hint', 'bim.phasing.name'],
    modelKeys: ['bim.phasing.invalid'],
    commandChecks: [/disabled=\{command === null\}/, /shell\.runCommand\(command\)/],
  },
  {
    label: 'color scheme',
    tsx: 'domains/bim/BimColorScheme.tsx',
    model: 'domains/bim/color-scheme-model.ts',
    css: 'domains/bim/color-scheme.css',
    block: 'bim-colorscheme',
    inputLabels: [
      'bim.colorscheme.label',
      'bim.colorscheme.min',
      'bim.colorscheme.max',
      'bim.colorscheme.color',
    ],
    componentKeys: [
      'bim.colorscheme.apply', 'bim.colorscheme.color', 'bim.colorscheme.hint',
      'bim.colorscheme.label', 'bim.colorscheme.max', 'bim.colorscheme.min',
    ],
    modelKeys: ['bim.colorscheme.invalid'],
    commandChecks: [/disabled=\{command === null\}/, /shell\.runCommand\(command\)/],
  },
  {
    label: 'worksets',
    tsx: 'domains/bim/BimWorksets.tsx',
    model: 'domains/bim/worksets-model.ts',
    css: 'domains/bim/worksets.css',
    block: 'bim-worksets',
    inputLabels: ['bim.worksets.name', 'bim.worksets.assign'],
    componentKeys: [
      'bim.worksets.apply', 'bim.worksets.assign', 'bim.worksets.hint',
      'bim.worksets.name', 'bim.worksets.reload', 'bim.worksets.sync',
    ],
    modelKeys: ['bim.worksets.invalid'],
    commandChecks: [
      /disabled=\{command === null\}/,
      /shell\.runCommand\(command\)/,
      /shell\.runCommand\(worksetsSyncCommand\(\)\)/,
      /shell\.runCommand\(worksetsReloadCommand\(\)\)/,
    ],
  },
  {
    label: 'cover',
    tsx: 'domains/bim/BimCover.tsx',
    model: 'domains/bim/cover-model.ts',
    css: 'domains/bim/cover.css',
    block: 'bim-cover',
    inputLabels: ['bim.cover.distance', 'bim.cover.name'],
    componentKeys: [
      'bim.cover.apply', 'bim.cover.distance', 'bim.cover.hint', 'bim.cover.name',
    ],
    modelKeys: ['bim.cover.invalid'],
    commandChecks: [/disabled=\{command === null\}/, /shell\.runCommand\(command\)/],
  },
];

test('simple form panels keep local drafts, gate their dispatch and show the validation alert', async () => {
  for (const panel of SIMPLE_FORM_PANELS) {
    const source = await readModule(panel.tsx);
    const model = await readModule(panel.model);
    assert.match(source, /export function Bim\w+Body\(\)/, panel.label);
    assert.match(source, /useI18n\(\)/, panel.label);
    assert.match(source, /useShell\(\)/, panel.label);
    assert.match(source, /role="alert"/, `${panel.label}: validation alert`);
    assert.match(source, /t\(error\)/, `${panel.label}: model key rendered through t`);
    for (const check of panel.commandChecks) {
      assert.match(source, check, `${panel.label}: ${check}`);
    }
    for (const key of panel.inputLabels) {
      assert.match(
        source,
        new RegExp(`aria-label=\\{t\\('${escapeRegExp(key)}'\\)\\}`),
        `${panel.label}: input ${key} has an accessible name`,
      );
    }
    // The model is pure (no imports/I/O) and the component uses the shell's
    // command funnel instead of inventing a local write or success state.
    assert.doesNotMatch(model, /from ['"]|require\s*\(|invoke\(|fetch\(/, panel.label);
    assert.doesNotMatch(source, /invoke\(|fetch\(|shell\.status/, panel.label);
    for (const text of [source, model]) {
      assert.equal(CJK.test(text), false, `${panel.label}: hard-coded CJK`);
      assert.equal(DEV_NOTE.test(text), false, `${panel.label}: developer note in shipped copy`);
      assert.doesNotMatch(stripComments(text), PRODUCT, `${panel.label}: product name`);
    }
    // Key closure: the exact literal keys stay the contracted ones.
    assert.deepEqual(keyClosure(source), panel.componentKeys, `${panel.label}: component keys`);
    assert.deepEqual(modelKeyLiterals(model), panel.modelKeys, `${panel.label}: model keys`);
  }
});

test('the link panel shows no alert for an empty path, disables the mismatched action and caps its field', async () => {
  const source = await readModule('domains/bim/BimLink.tsx');
  assert.match(source, /export function BimLinkBody\(\)/);
  assert.match(source, /linkCommand\(path, 'ifc'\)/);
  assert.match(source, /linkCommand\(path, 'rvt'\)/);
  assert.match(source, /disabled=\{ifcCommand === null\}/);
  assert.match(source, /disabled=\{rvtCommand === null\}/);
  assert.match(source, /shell\.runCommand\(ifcCommand\)/);
  assert.match(source, /shell\.runCommand\(rvtCommand\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\(error\)/);
  assert.match(source, /aria-label=\{t\('bim\.link\.path'\)\}/);
  assert.match(source, /placeholder="\.ifc \/ \.rvt"/);
  assert.equal(CJK.test(source), false);
  assert.doesNotMatch(stripComments(source), /\bRevit\b/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.deepEqual(
    keyClosure(source),
    ['bim.link.hint', 'bim.link.ifc', 'bim.link.path', 'bim.link.rvt'],
  );
  const model = await readModule('domains/bim/link-model.ts');
  assert.doesNotMatch(model, /from ['"]|require\s*\(|invoke\(|fetch\(|node:fs/);
  assert.deepEqual(modelKeyLiterals(model), ['bim.link.invalid']);

  // Empty stays quiet; a path only matching one format leaves exactly that
  // button enabled; an unknown extension surfaces the shared invalid key once.
  assert.equal(linkPathError('', 'ifc'), null);
  assert.equal(linkPathError('', 'rvt'), null);
  assert.equal(linkIfcCommand('model.ifc'), 'LINKIFC model.ifc');
  assert.equal(linkRevitCommand('model.ifc'), null);
  assert.equal(linkPathError('model.dwg', 'ifc'), 'bim.link.invalid');
  assert.equal(linkPathError('model.dwg', 'rvt'), 'bim.link.invalid');
});

test('input validation mirrors the host Unicode-control and character-count rules', () => {
  for (const bad of ['bad\u007fname', 'bad\u0080name', 'bad\u009fname']) {
    assert.equal(normalizedPhasingName(bad), null, `phasing ${JSON.stringify(bad)}`);
    assert.equal(phasingCommand(bad), null, `phasing command ${JSON.stringify(bad)}`);
    assert.equal(normalizedColorSchemeLabel(bad), null, `color label ${JSON.stringify(bad)}`);
    assert.equal(normalizedWorksetsName(bad), null, `worksets ${JSON.stringify(bad)}`);
    assert.equal(normalizedLinkPath(`${bad}.ifc`, 'ifc'), null, `link ${JSON.stringify(bad)}`);
    assert.equal(
      coverCommand({ distance: 30, name: bad }),
      null,
      `cover name ${JSON.stringify(bad)}`,
    );
  }
  // The host counts Unicode characters (not UTF-16 code units): 64 emoji fit.
  assert.equal(normalizedPhasingName('\u{1F600}'.repeat(PHASING_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(PHASING_NAME_MAX_CHARS));
  assert.equal(
    normalizedColorSchemeLabel('\u{1F600}'.repeat(COLOR_SCHEME_LABEL_MAX_CHARS)),
    '\u{1F600}'.repeat(COLOR_SCHEME_LABEL_MAX_CHARS),
  );
  assert.equal(normalizedWorksetsName('\u{1F600}'.repeat(WORKSETS_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(WORKSETS_NAME_MAX_CHARS));
  assert.equal(
    coverCommand({ distance: 30, name: '\u{1F600}'.repeat(COVER_NAME_MAX_CHARS) }),
    `COVER 30 ${'\u{1F600}'.repeat(COVER_NAME_MAX_CHARS)}`,
  );

  const scheme = { label: 'Small', min: '0', max: '10', color: '#3c6e9a' };
  assert.equal(colorSchemeCommand(scheme), 'COLORSCHEME Small 0 10 #3C6E9A');
  assert.equal(colorSchemeInputError(scheme), null);
  assert.equal(normalizedColorSchemeColor(scheme.color), '#3C6E9A');
  for (const bad of [
    { ...scheme, label: '' },
    { ...scheme, min: '-1' },
    { ...scheme, min: '10', max: '10' },
    { ...scheme, max: String(1_000_000_001) },
    { ...scheme, color: '#12345' },
  ]) {
    assert.equal(colorSchemeCommand(bad), null);
    assert.equal(colorSchemeInputError(bad), 'bim.colorscheme.invalid');
  }

  assert.equal(parseCoverDistance(String(COVER_MAX_DISTANCE)), COVER_MAX_DISTANCE);
  assert.equal(parseCoverDistance('0'), null);
  assert.equal(parseCoverDistance('1e999'), null);
  assert.equal(coverInputError({ distance: 30, name: 'Concrete' }), null);
  assert.equal(coverInputError({ distance: 0 }), 'bim.cover.invalid');

  // The worksets name grammar is ambiguous for a trailing ASSIGN token while
  // the box is unticked: the host would read the name's own word as the flag.
  assert.equal(worksetsCommand({ name: 'Team ASSIGN', assign: false }), null);
  assert.equal(worksetsNameError('Team ASSIGN'), 'bim.worksets.invalid');
  assert.equal(
    worksetsCommand({ name: 'Team ASSIGN', assign: true }),
    'WORKSETS Team ASSIGN ASSIGN',
  );
  assert.equal(worksetsNameError('Team ASSIGN', true), null);
  assert.equal(worksetsCommand({ name: 'Architecture', assign: false }), 'WORKSETS Architecture');
  assert.equal(worksetsSyncCommand(), 'SYNC');
  assert.equal(worksetsReloadCommand(), 'RELOADLATEST');
  assert.equal(linkCommand('model.rvt', 'rvt'), 'LINKREVIT model.rvt');
});

test('the level manager reads the host projection and distinguishes no document, empty and read-only rows', async () => {
  const rows = levelRows(levelsOf({
    levels: [
      { name: 'Roof', elevation: 9, source: 'native', editable: true },
      { name: 'A-1F', elevation: 0, source: 'ifc', editable: false },
    ],
  }));
  assert.deepEqual(rows.map(row => row.name), ['A-1F', 'Roof']);
  assert.deepEqual(rows.map(row => row.editable), [false, true]);
  assert.deepEqual(levelsOf(null), []);
  assert.deepEqual(levelsOf({}), []);
  assert.equal(levelAddCommand(0, ''), 'LEVEL 0');
  assert.equal(levelAddCommand(3.5, ' Level 2 '), 'LEVEL 3.5 Level 2');
  assert.equal(levelElevationCommand('Level 1', 4), 'LEVELEDIT Level 1 ELEVATION 4');
  assert.equal(levelRenameCommand('Level 1', 'Ground Floor'), 'LEVELEDIT Level 1 NAME Ground Floor');
  assert.equal(levelDeleteCommand('Level 1'), 'LEVELEDIT Level 1 DELETE');
  assert.equal(parseElevation(''), null);
  assert.equal(parseElevation('NaN'), null);

  const source = await readModule('domains/bim/BimLevels.tsx');
  // Real projection only; no local level store.
  assert.match(source, /const levels = levelRows\(levelsOf\(shell\.status\)\);/);
  assert.match(source, /const hasDocument = typeof shell\.status\?\.documentLabel === 'string'/);
  // Empty and no-document are distinct states (the no-document sentence reuses
  // the existing generic key; no new i18n key was added for it).
  assert.match(source, /!hasDocument && levels\.length === 0 \?[\s\S]*?bim\.dock\.browser\.no_document/);
  assert.match(source, /levels\.length === 0 \?[\s\S]*?bim\.levels\.empty/);
  // Imported rows stay read-only and say so; editable rows gate each action.
  assert.match(source, /disabled=\{!editable\}/);
  assert.match(source, /bim\.levels\.imported/);
  assert.match(source, /disabled=\{apply === null\}/);
  assert.match(source, /disabled=\{rename === null\}/);
  assert.match(source, /disabled=\{remove === null\}/);
  assert.match(source, /disabled=\{add === null\}/);
  // Row actions name their level so repeated "Apply"/"Rename"/"Delete"
  // buttons are distinguishable to assistive technology and on hover.
  for (const key of ['bim.levels.apply', 'bim.levels.rename', 'bim.levels.delete']) {
    assert.ok(
      source.includes(`title={\`\${t('${key}')} \${level.name}\`}`),
      `level row action ${key} carries the level name in its title`,
    );
    assert.ok(
      source.includes(`aria-label={\`\${t('${key}')} \${level.name}\`}`),
      `level row action ${key} carries the level name in its aria-label`,
    );
  }
  // Duplicate host level names are possible (`leveledit.ambiguous`), so the
  // key carries the source, name and current elevation — still host-derived
  // identity, never the array index or a generated key — keeping every row
  // unique while a host update remounts it onto the authoritative draft.
  assert.ok(source.includes('key={`${level.source}:${level.name}:${level.elevation}`}'));
  assert.doesNotMatch(source, /key=\{index\}|key=\{i\}/);
  assert.match(source, /shell\.runCommand\(add\)/);
  assert.match(source, /shell\.runCommand\(apply\)/);
  assert.match(source, /shell\.runCommand\(rename\)/);
  assert.match(source, /shell\.runCommand\(remove\)/);
  assert.equal(CJK.test(source), false);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|writeFile|node:fs|localStorage/);
  assert.doesNotMatch(source, STATUS_WRITE);
  assert.deepEqual(keyClosure(source), [
    'bim.dock.browser.no_document', 'bim.levels.add', 'bim.levels.apply',
    'bim.levels.delete', 'bim.levels.elevation', 'bim.levels.empty',
    'bim.levels.hint', 'bim.levels.imported', 'bim.levels.name',
    'bim.levels.new_name', 'bim.levels.rename',
  ]);
});

test('the system browser separates loading, no-document, unsupported, error, stale and empty states', async () => {
  const ductRow = {
    object: { kind: 'entity', entityId: 10 },
    category: 'duct', name: 'D-1', entityIds: [10],
  };
  const groups = systemBrowserGroups([ductRow]);
  assert.equal(groups.length, 3);
  assert.equal(groups[0].count, 1);
  assert.equal(groups[0].categories[0].labelKey, 'bim.item.duct');
  assert.equal(systemBrowserGroups([]).every(group => group.count === 0), true);
  assert.ok(SYSTEM_BROWSER_CATEGORIES.includes('duct'));
  assert.equal(MAX_SYSTEM_BROWSER_ROWS, 1000);
  const failed = await loadSystemBrowserRows(async () => {
    throw new Error('unsupported-runtime: bimQuery');
  });
  assert.equal(failed.phase, 'unsupported');
  assert.ok(failed.reason && failed.reason.includes('bimQuery'));

  const source = await readModule('domains/bim/BimSystemBrowser.tsx');
  for (const branch of [
    "state.phase === 'no-document'",
    "state.phase === 'unsupported'",
    "state.phase === 'error'",
    "state.phase === 'stale'",
    "state.phase === 'empty'",
    "state.phase === 'ready'",
  ]) assert.ok(source.includes(branch), `missing state branch ${branch}`);
  assert.match(source, /disabled=\{documentLabel === null \|\| state\.phase === 'loading'\}/);
  assert.match(source, /bim\.dock\.browser\.no_document/);
  assert.match(source, /bim\.system_browser\.empty/);
  assert.match(source, /bim\.system_browser\.truncated/);
  assert.match(source, /bim\.read_failed/);
  assert.match(source, /bim\.select_failed/);
  assert.match(source, /role="alert"/);
  assert.match(source, /disabled=\{selecting \|\| row\.entityIds\.length === 0\}/);
  assert.match(source, /key=\{row\.key\}/);
  assert.match(source, /key=\{group\.id\}/);
  assert.match(source, /key=\{category\.category\}/);
  // Stable host row identity plus an accessible/tooltip row name.
  assert.match(source, /title=\{row\.name \?\? t\(BIM_UNSET_KEY\)\}/);
  assert.match(source, /aria-label=\{`\$\{t\('bim\.schedule\.select'\)\} \$\{row\.name \?\? t\(BIM_UNSET_KEY\)\}`\}/);
  assert.match(source, /title=\{t\('bim\.row\.select_hint'\)\}/);
  // Host reads stay on the query/selection seams; no status writes or file I/O.
  assert.match(source, /loadSystemBrowserRows\(invoke,/);
  assert.match(source, /selectBimEntities\(invoke, row\.entityIds\)/);
  assert.doesNotMatch(source, FILE_IO);
  assert.doesNotMatch(source, STATUS_WRITE);
  assert.equal(CJK.test(source), false);
  assert.doesNotMatch(stripComments(source), PRODUCT);
  assert.deepEqual(keyClosure(source), [
    'bim.dock.browser.no_document', 'bim.read_failed', 'bim.refresh',
    'bim.row.select_hint', 'bim.schedule.select', 'bim.schedule.unsupported',
    'bim.schedule.waiting', 'bim.select_failed', 'bim.stale',
    'bim.summary.total', 'bim.system_browser.empty', 'bim.system_browser.hint',
    'bim.system_browser.truncated',
  ]);
});

test('the add-ins panel keeps unsupported, error, loading, empty and ready as distinct states', async () => {
  const plugin = (overrides = {}) => ({
    id: 'p1', name: 'Plugin One', version: '1.2.3', abi: 1, source: 'user',
    enabled: true, sessionActive: true, status: 'ok', ...overrides,
  });
  const frame = (overrides = {}) => ({
    supported: true, carrier: 'tauri', plugins: [], activeDecoder: null,
    sessionActiveDecoder: null, restartRequired: false, diagnostics: [],
    ...overrides,
  });
  assert.equal(addinListPhase(frame()), 'empty');
  assert.equal(addinListPhase(frame({ plugins: [plugin()] })), 'ready');
  assert.equal(addinListPhase(frame({ supported: false, carrier: 'unsupported' })), 'unsupported');
  assert.equal(addinListPhase(frame({ plugins: [plugin()], uiPlugins: [plugin({ id: 'ui' })] })), 'ready');
  assert.equal(addinRows(frame({ plugins: [plugin()] }))[0].key, 'decoder:p1');
  assert.equal(addinKindLabelKey('decoder'), 'bim.addins.kind.decoder');
  assert.equal(addinStatusLabelKey({ status: 'ok' }), 'bim.addins.status.ok');
  assert.equal(addinSummary(frame({ plugins: [plugin()] })).loaded, 1);

  const source = await readModule('domains/bim/BimAddins.tsx');
  for (const phase of ["'loading'", "'ready'", "'error'", "'unsupported'", "'empty'"]) {
    assert.ok(source.includes(phase), `missing addins phase ${phase}`);
  }
  assert.match(source, /readPluginStatus\(pluginInvoke\)/);
  assert.match(source, /disabled=\{state\.phase === 'loading'\}/);
  assert.match(source, /role="alert"/);
  assert.match(source, /role="status"/);
  assert.match(source, /bim\.addins\.error/);
  assert.match(source, /bim\.addins\.unsupported/);
  assert.match(source, /bim\.addins\.empty/);
  assert.match(source, /frame\.carrier/);
  assert.match(source, /frame\.diagnostics/);
  assert.match(source, /key=\{row\.key\}/);
  assert.match(source, /data-addin-id=\{row\.id\}/);
  assert.match(source, /row\.status === 'ok'/);
  assert.match(source, /import '\.\/addins\.css';/);
  assert.doesNotMatch(source, FILE_IO);
  assert.doesNotMatch(source, STATUS_WRITE);
  assert.doesNotMatch(source, /shell\.status/);
  assert.equal(CJK.test(source), false);
  assert.doesNotMatch(stripComments(source), PRODUCT);
  assert.deepEqual(keyClosure(source), [
    'bim.addins.empty', 'bim.addins.error', 'bim.addins.hint',
    'bim.addins.unsupported', 'bim.schedule.waiting', 'bim.stale_refresh',
  ]);
  const model = await readModule('domains/bim/addins-model.ts');
  assert.deepEqual(modelKeyLiterals(model), [
    'bim.addins.kind.decoder', 'bim.addins.kind.ui',
    'bim.addins.status.failed', 'bim.addins.status.ok',
  ]);
});

test('the BIM query/browse panels expose the host states and dispatch through the shell', async () => {
  const bodies = await readModule('domains/ui/tray-bodies.tsx');
  assert.match(bodies, /export function BimQueryBody\(\)/);
  assert.match(
    bodies,
    /export function BimQueryBody\(\)[\s\S]*?bim\.tray\.query_hint[\s\S]*?shell\.runAction\(BIM_ACTION\)/,
  );

  const panel = await readModule('components/BimPanel.tsx');
  assert.match(panel, /aria-label=\{t\('bim\.panel'\)\}/);
  assert.match(panel, /state\.phase === 'unsupported'/);
  assert.match(panel, /BIM_UNSUPPORTED_MARKER/);
  assert.match(panel, /state\.phase === 'waiting'/);
  assert.match(panel, /state\.phase === 'error'/);
  assert.match(panel, /role="alert"/);
  assert.match(panel, /bim\.select_failed/);
  assert.match(panel, /bim\.read_failed/);
  assert.match(panel, /bim\.summary_failed/);
  assert.match(panel, /aria-pressed=\{active\}/);
  assert.match(panel, /key=\{view\.key\}/);
  assert.equal(BIM_UNSUPPORTED_MARKER, 'unsupported-runtime: bimQuery');
  assert.doesNotMatch(panel, STATUS_WRITE);
  assert.doesNotMatch(panel, FILE_IO);
  assert.equal(CJK.test(panel), false);
  assert.match(panel, /BIM_UNSUPPORTED_MARKER/);
  assert.equal(
    keyClosure(panel).every(key => key.startsWith('bim.') || key.startsWith('plot.') || key.startsWith('host.')),
    true,
  );

  const filter = await readModule('components/BimPanelFilter.tsx');
  assert.match(filter, /aria-expanded=\{propertyOpen\}/);
  assert.match(filter, /aria-invalid=\{draftError \? true : undefined\}/);
  assert.match(filter, /role="alert"/);
  assert.match(filter, /aria-label=\{t\('bim\.property\.title'\)\}/);
  assert.equal(CJK.test(filter), false);

  const browser = await readModule('domains/bim/project-browser.tsx');
  assert.match(browser, /aria-label=\{t\('bim\.dock\.browser\.search'\)\}/);
  assert.match(browser, /bim\.dock\.browser\.no_document/);
  assert.match(browser, /bim\.dock\.browser\.no_match/);
  assert.match(browser, /role="tree"/);
  assert.match(browser, /role="menu"/);
  assert.match(browser, /aria-activedescendant=\{activeId\}/);
  assert.match(browser, /key=\{section\.key\}/);
  assert.match(browser, /rowIds\.set\(row\.key,/);
  assert.match(browser, /role="alert"/);
  assert.match(browser, /bim\.select_failed|setSelectError/);
  assert.doesNotMatch(browser, STATUS_WRITE);
  assert.doesNotMatch(browser, FILE_IO);
  assert.equal(CJK.test(browser), false);

  const rows = await readModule('domains/bim/project-browser-rows.tsx');
  assert.match(rows, /aria-label=\{label\}/);
  assert.match(rows, /title=\{label\}/);
  assert.match(rows, /aria-expanded=\{open\}/);
  assert.match(rows, /aria-selected=\{active\}/);
  assert.match(rows, /role="treeitem"/);
  assert.match(rows, /key=\{child\.key\}/);
  assert.equal(CJK.test(rows), false);
});

test('every literal catalog key used by the audited panels exists in both catalogs', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const files = [
    ...SIMPLE_FORM_PANELS.flatMap(panel => [panel.tsx, panel.model]),
    'domains/bim/BimLink.tsx', 'domains/bim/link-model.ts',
    'domains/bim/BimLevels.tsx',
    'domains/bim/BimSystemBrowser.tsx', 'domains/bim/system-browser-model.ts',
    'domains/bim/BimAddins.tsx', 'domains/bim/addins-model.ts',
    'domains/bim/system-browser-load.ts',
  ];
  for (const file of files) {
    const source = await readModule(file);
    const keys = new Set([
      ...keyClosure(source),
      ...modelKeyLiterals(source),
    ]);
    for (const key of keys) {
      assert.equal(typeof en[key], 'string', `${file}: missing en ${key}`);
      assert.equal(typeof zh[key], 'string', `${file}: missing zh-CN ${key}`);
      assert.ok(en[key].trim().length > 0, `${file}: empty en ${key}`);
      assert.ok(zh[key].trim().length > 0, `${file}: empty zh-CN ${key}`);
    }
  }
  // The new state copy on the level manager reuses an existing generic key;
  // no new catalog key was introduced for this audit.
  assert.equal(en['bim.dock.browser.no_document'], 'No document is open.');
});

test('panel stylesheets are block-scoped, narrow-tray safe and keep touch targets at least 22px', async () => {
  const styles = [
    ['domains/bim/phasing.css', 'bim-phasing'],
    ['domains/bim/color-scheme.css', 'bim-colorscheme'],
    ['domains/bim/worksets.css', 'bim-worksets'],
    ['domains/bim/link.css', 'bim-link'],
    ['domains/bim/cover.css', 'bim-cover'],
    ['domains/bim/addins.css', 'bim-addins'],
  ];
  for (const [file, block] of styles) {
    const css = await readModule(file);
    assert.equal(CJK.test(css), false, `${file}: CJK`);
    assert.doesNotMatch(css, PRODUCT, `${file}: product name`);
    const selectors = selectorsOf(css);
    assert.ok(selectors.length > 0, `${file}: has rules`);
    for (const selector of selectors) {
      assert.ok(
        selector.startsWith(`.${block}`),
        `${file}: selector ${selector} is not scoped to .${block}`,
      );
    }
    // No fixed input/list width may exceed the ~274px inner width of the
    // 286px BIM dock column unless the rule also caps it at 100%.
    const widthPattern = /[^{}]*\{([^}]*)\}/g;
    let rule;
    while ((rule = widthPattern.exec(css.replace(/\/\*[\s\S]*?\*\//g, ''))) !== null) {
      const width = /(?:^|;)\s*width:\s*([\d.]+)rem/.exec(rule[1]);
      if (width === null) continue;
      const rem = Number(width[1]);
      if (rem * 16 <= 274) continue;
      assert.match(rule[1], /max-width:\s*100%/, `${file}: ${rem}rem width needs max-width:100%`);
    }
  }

  const linkCss = await readModule('domains/bim/link.css');
  const linkPath = declarations(linkCss, '.bim-link__path');
  assert.equal(linkPath.width, '18rem');
  assert.equal(linkPath['max-width'], '100%');
  assert.equal(linkPath['min-width'], '0');
  assert.equal(declarations(linkCss, '.bim-link__field')['min-width'], '0');

  const worksetsCss = await readModule('domains/bim/worksets.css');
  assert.ok(px(declarations(worksetsCss, '.bim-worksets__assign')['min-height']) >= 22);

  const addinsCss = await readModule('domains/bim/addins.css');
  assert.match(addinsCss, /\.bim-addins__head\b/);
  assert.match(addinsCss, /overflow-wrap:\s*anywhere/);
  assert.match(addinsCss, /text-overflow:\s*ellipsis/);
  assert.match(addinsCss, /\.bim-addins__rows li\s*\{\s*min-width:\s*0;/);
  assert.match(addinsCss, /\.bim-addins__rows \.concept-rows__label\s*\{[^}]*min-width:\s*0;/);

  // The shared dock rules these panels sit in keep action buttons >=22px and
  // give the project-browser menu 22px items; 21px compact inputs are the
  // existing pinned dock contract (bim-dock-style.test.ts), not new controls.
  const dockCss = await readModule('domains/bim/dock.css');
  assert.ok(px(declarations(dockCss, '.bim-dock .concept-panel__action')['min-height']) >= 22);
  assert.ok(px(declarations(dockCss, '.bim-dock__menu-item')['min-height']) >= 22);
  assert.ok(px(declarations(dockCss, '.bim-dock__more-summary')['min-height']) >= 22);
});
