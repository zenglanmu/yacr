// System Variables dialog model + bare SYSVDLG selector + modelled status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { systemVariablesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { isSysvdlgArgument } from '../src/commands/argument-command-predicates.ts';
import {
  filterSystemVariables,
  isSystemVariableMonitorDialogCommand,
  isSystemVariablesDialogCommand,
  SYSTEM_VARIABLE_METADATA,
  systemVariableMetadata,
  systemVariableReferenceSavedInKey,
  systemVariableSavedInLabel,
  systemVariableSavedInKey,
  systemVariableRows,
  systemVariableSetCommand,
  systemVariableValueErrorKey,
  systemVariableWatchCommand,
  watchedSystemVariableRows,
} from '../src/cad/system-variables.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const live = { name: 'PDMODE', value: '3', kind: 'integer', absent: null, watched: true };
const absent = {
  name: 'CVPORT', value: null, kind: null,
  absent: 'setvar.not_stored: CVPORT is modelled but model space has no viewport', watched: false,
};
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

// The 13 drawing-saved variables that were previously reported as
// host session state and are now persisted with the drawing in .ymodel.
const PERSISTED_DRAWING_VARIABLES = [
  'SNAPUNIT', 'GRID', 'SNAP', 'ORTHO', 'TEXTSIZE', 'WIPEOUTFRAME', 'CVPORT',
  'ELEV', 'CECOLOR', 'CELTYPE', 'CELWEIGHT', 'CETRANSPARENCY', 'TEXTSTYLE',
];

test('bare SYSVDLG opens the dialog while typed forms stay argument commands', () => {
  assert.equal(isSystemVariablesDialogCommand('SYSVDLG'), true);
  assert.equal(isSystemVariablesDialogCommand(' sysvdlg '), true);
  assert.equal(isSystemVariablesDialogCommand('SYSVDLG PDMODE'), false);
  assert.equal(isSystemVariablesDialogCommand('SYSVDLG PDMODE 3'), false);
  assert.deepEqual(localSelectorFor('SYSVDLG', 'desktop'), { kind: 'systemVariables' });
  assert.deepEqual(localSelectorFor(' sysvdlg ', 'mobile'), { kind: 'systemVariables' });
  assert.equal(localSelectorFor('SYSVDLG PDMODE 3', 'desktop'), null);
  assert.equal(localSelectorFor('SYSVARMONITOR LIST', 'desktop'), null);
});

test('bare SYSVARMONITOR opens the monitor surface over watched rows', () => {
  assert.equal(isSystemVariableMonitorDialogCommand('SYSVARMONITOR'), true);
  assert.equal(isSystemVariableMonitorDialogCommand(' sysvarmonitor '), true);
  assert.equal(isSystemVariableMonitorDialogCommand('SYSVARMONITOR ADD PDMODE'), false);
  assert.equal(isSystemVariableMonitorDialogCommand('SYSVARMONITOR LIST'), false);
  assert.deepEqual(localSelectorFor('SYSVARMONITOR', 'desktop'), { kind: 'systemVariableMonitor' });
  assert.deepEqual(localSelectorFor(' sysvarmonitor ', 'mobile'), { kind: 'systemVariableMonitor' });
  assert.equal(localSelectorFor('SYSVARMONITOR ADD PDMODE', 'desktop'), null);
  assert.deepEqual(watchedSystemVariableRows([live, absent]), [live]);
});

test('the metadata table mirrors the host 53-variable set in report order', async () => {
  assert.equal(SYSTEM_VARIABLE_METADATA.length, 53);
  const rust = await readFile(
    new URL('../../../crates/cad-app/src/app_extended_sysvar.rs', import.meta.url),
    'utf8',
  );
  const block = rust.match(
    /pub const MODELLED_SYSTEM_VARIABLES: \[&str; 53\] = \[([\s\S]*?)\];/,
  );
  assert.ok(block, 'host modelled variable table exists');
  const hostNames = [...block[1].matchAll(/"([A-Z0-9]+)"/g)].map(match => match[1]);
  assert.equal(hostNames.length, 53);
  assert.deepEqual(SYSTEM_VARIABLE_METADATA.map(metadata => metadata.name), hostNames);
  assert.equal(new Set(hostNames).size, 53);
});

test('metadata separates host storage from the reference column', () => {
  const drawing = SYSTEM_VARIABLE_METADATA
    .filter(metadata => metadata.savedIn === 'drawing')
    .map(metadata => metadata.name);
  assert.deepEqual(drawing, [
    'PDMODE', 'PDSIZE', 'SNAPUNIT', 'LTSCALE', 'CANNOSCALE', 'MAXACTVP', 'GRID', 'SNAP', 'ORTHO', 'TEXTSIZE',
    'WIPEOUTFRAME', 'CVPORT', 'INSBASE', 'LIMMIN', 'LIMMAX', 'ELEV', 'CECOLOR',
    'CELTYPE', 'CELWEIGHT', 'CETRANSPARENCY', 'TEXTSTYLE',
    'LAYEREVAL', 'LAYERNOTIFY', 'VISRETAIN', 'XREFOVERRIDE',
  ]);
  assert.deepEqual(
    SYSTEM_VARIABLE_METADATA.filter(metadata => metadata.savedIn === 'session')
      .map(metadata => metadata.name),
    [
      'FSMODE', 'EXPLMODE', 'EXPMODE', 'OSMODE', 'QPMODE', 'QPLOCATION',
      'SELECTIONCYCLING', 'PICKADD', 'AUTOSNAP', 'POLARANG', 'POLARADDANG', 'POLARMODE',
      'POLARDIST', 'SNAPTYPE',
      'DYNPIVIS', 'DYNPICOORDS', 'DYNPIFORMAT', 'DYNDIGRIP', 'DYNDIVIS',
      'DYNTOOLTIPS', 'DYNINFOTIPS', 'HPASSOC',
      'VPLAYEROVERRIDESMODE', 'VPLAYEROVERRIDES', 'ZOOMWHEEL',
      'LAYEREVALCTL', 'SHOWLAYERUSAGE', 'VISRETAINMODE',
    ],
  );
  // `ZOOMWHEEL`: registry-scoped mouse-wheel zoom direction, initial 0,
  // persisted in this build's preference file and mirrored in the session.
  assert.equal(systemVariableMetadata('ZOOMWHEEL')?.initial, '0');
  assert.equal(systemVariableMetadata('ZOOMWHEEL')?.savedIn, 'session');
  assert.equal(systemVariableMetadata('ZOOMWHEEL')?.referenceSavedIn, 'registry');
  assert.equal(
    systemVariableMetadata('ZOOMWHEEL')?.descriptionKey,
    'system_variables.desc.zoomwheel',
  );
  assert.match(en[systemVariableMetadata('ZOOMWHEEL')!.descriptionKey], /user preferences/i);
  assert.match(zh[systemVariableMetadata('ZOOMWHEEL')!.descriptionKey], /用户偏好/);
  // Layer settings: four drawing-saved variables (stored only) and three
  // session-scoped user preferences (VISRETAINMODE drives the xref property
  // reload mask). Their descriptions are short, neutral
  // user copy with no product or development wording.
  for (const [name, initial, savedIn, referenceSavedIn] of [
    ['LAYEREVAL', '0', 'drawing', 'drawing'],
    ['LAYERNOTIFY', '0', 'drawing', 'drawing'],
    ['VISRETAIN', '1', 'drawing', 'drawing'],
    ['XREFOVERRIDE', '0', 'drawing', 'drawing'],
    ['LAYEREVALCTL', '1', 'session', 'user-settings'],
    ['SHOWLAYERUSAGE', '0', 'session', 'registry'],
    ['VISRETAINMODE', '0', 'session', 'registry'],
  ] as const) {
    const metadata = systemVariableMetadata(name);
    assert.equal(metadata?.initial, initial, name);
    assert.equal(metadata?.savedIn, savedIn, name);
    assert.equal(metadata?.referenceSavedIn, referenceSavedIn, name);
    assert.equal(metadata?.descriptionKey, `system_variables.desc.${name.toLowerCase()}`, name);
    const enCopy = en[metadata!.descriptionKey];
    const zhCopy = zh[metadata!.descriptionKey];
    assert.equal(typeof enCopy, 'string', name);
    assert.equal(typeof zhCopy, 'string', name);
    assert.equal(/AutoCAD|2024|reference implementation|this build/i.test(enCopy), false, name);
    assert.equal(/AutoCAD|2024|参考实现|本构建/.test(zhCopy), false, name);
    assert.equal(zhCopy.replaceAll('外部参照', '').includes('参照'), false, `${name} zh bare 参照`);
  }
  // `VISRETAINMODE`: registry-scoped bitcode, initial 0, persisted in this
  // build's preference file and mirrored in the session.
  assert.equal(systemVariableMetadata('VISRETAINMODE')?.initial, '0');
  assert.equal(systemVariableMetadata('VISRETAINMODE')?.savedIn, 'session');
  assert.equal(systemVariableMetadata('VISRETAINMODE')?.referenceSavedIn, 'registry');
  assert.equal(
    systemVariableMetadata('VISRETAINMODE')?.descriptionKey,
    'system_variables.desc.visretainmode',
  );
  assert.match(en[systemVariableMetadata('VISRETAINMODE')!.descriptionKey], /user preferences/i);
  assert.match(zh[systemVariableMetadata('VISRETAINMODE')!.descriptionKey], /用户偏好/);
  assert.match(en[systemVariableMetadata('VISRETAINMODE')!.descriptionKey], /0 to 2047/);
  assert.match(zh[systemVariableMetadata('VISRETAINMODE')!.descriptionKey], /0 至 2047/);
  assert.match(en[systemVariableMetadata('VISRETAINMODE')!.descriptionKey], /Description/);
  assert.match(zh[systemVariableMetadata('VISRETAINMODE')!.descriptionKey], /说明/);
  for (const name of PERSISTED_DRAWING_VARIABLES) {
    const metadata = systemVariableMetadata(name);
    assert.equal(metadata?.savedIn, 'drawing', `${name} is saved with the drawing`);
    assert.equal(metadata?.referenceSavedIn, 'drawing', `${name} reference column is unchanged`);
    assert.match(en[metadata.descriptionKey], /\.ymodel/, `${name} English description names .ymodel`);
    assert.match(zh[metadata.descriptionKey], /\.ymodel/, `${name} Chinese description names .ymodel`);
  }
  for (const metadata of SYSTEM_VARIABLE_METADATA) {
    assert.ok(metadata.initial === null || metadata.initial.trim().length > 0, metadata.name);
    assert.ok(metadata.descriptionKey.startsWith('system_variables.desc.'), metadata.name);
    assert.equal(typeof en[metadata.descriptionKey], 'string', metadata.name);
    assert.equal(typeof zh[metadata.descriptionKey], 'string', metadata.name);
    assert.match(zh[metadata.descriptionKey], /[\u3400-\u9fff]/, metadata.name);
    assert.equal(
      /[\u3400-\u9fff]/.test(en[metadata.descriptionKey]),
      false,
      `${metadata.name} English description has no CJK`,
    );
  }
  assert.equal(systemVariableMetadata('pdmode')?.initial, '0');
  assert.equal(systemVariableMetadata(' PDSIZE ')?.initial, '0.0000');
  assert.equal(systemVariableMetadata('LTSCALE')?.initial, '1.0000');
  assert.equal(systemVariableMetadata('CANNOSCALE')?.initial, '1:1');
  assert.equal(systemVariableMetadata('CANNOSCALE')?.savedIn, 'drawing');
  assert.equal(systemVariableMetadata('CANNOSCALE')?.referenceSavedIn, 'drawing');
  assert.match(en[systemVariableMetadata('CANNOSCALE').descriptionKey], /\.ymodel/);
  assert.match(zh[systemVariableMetadata('CANNOSCALE').descriptionKey], /\.ymodel/);
  assert.equal(systemVariableMetadata('OSMODE')?.initial, '4133');
  assert.equal(systemVariableMetadata('OSMODE')?.savedIn, 'session');
  assert.equal(systemVariableMetadata('OSMODE')?.referenceSavedIn, 'registry');
  assert.match(zh[systemVariableMetadata('OSMODE').descriptionKey], /会话/);
  assert.match(en[systemVariableMetadata('OSMODE').descriptionKey], /session/i);
  assert.equal(systemVariableMetadata('QPMODE')?.initial, '-1');
  assert.equal(systemVariableMetadata('QPLOCATION')?.initial, '0');
  assert.match(systemVariableMetadata('TEXTSIZE')?.initial ?? '', /2\.5000/);
  assert.match(systemVariableMetadata('LIMMAX')?.initial ?? '', /420\.0000/);
  assert.equal(systemVariableMetadata('CETRANSPARENCY')?.initial, '-1 (ByLayer)');
  assert.equal(systemVariableMetadata('GRID')?.referenceName, 'GRIDMODE');
  assert.equal(systemVariableMetadata('SNAP')?.referenceName, 'SNAPMODE');
  assert.equal(systemVariableMetadata('ORTHO')?.referenceName, 'ORTHOMODE');
  assert.equal(systemVariableMetadata('ELEV')?.referenceName, 'ELEVATION');
  assert.equal(systemVariableMetadata('EXPMODE')?.aliasOf, 'EXPLMODE');
  assert.equal(systemVariableMetadata('EXPMODE')?.savedIn, 'session');
  assert.equal(systemVariableMetadata('FSMODE')?.initial, 'OFF');
  assert.equal(systemVariableMetadata('FSMODE')?.savedIn, 'session');
  assert.equal(systemVariableMetadata('FSMODE')?.referenceSavedIn, null);
  // `PICKADD`: initial 2; the reference column is User-settings (distinct from
  // the Registry-scoped session tokens) while this build keeps it in-session.
  assert.equal(systemVariableMetadata('PICKADD')?.initial, '2');
  assert.equal(systemVariableMetadata('PICKADD')?.savedIn, 'session');
  assert.equal(systemVariableMetadata('PICKADD')?.referenceSavedIn, 'user-settings');
  // The seven dynamic-input preference tokens: official initial values, stored
  // in this build's preference file (session wire) with the registry reference.
  for (const [name, initial] of [
    ['DYNPIVIS', '1'], ['DYNPICOORDS', '0'], ['DYNPIFORMAT', '0'], ['DYNDIGRIP', '31'],
    ['DYNDIVIS', '1'], ['DYNTOOLTIPS', '1'], ['DYNINFOTIPS', '1'],
  ] as const) {
    assert.equal(systemVariableMetadata(name)?.initial, initial, name);
    assert.equal(systemVariableMetadata(name)?.savedIn, 'session', name);
    assert.equal(systemVariableMetadata(name)?.referenceSavedIn, 'registry', name);
    assert.match(en[systemVariableMetadata(name)!.descriptionKey], /user preferences/i, name);
    assert.match(zh[systemVariableMetadata(name)!.descriptionKey], /用户偏好/, name);
  }
  assert.equal(systemVariableMetadata('UNKNOWN'), null);
  assert.equal(systemVariableMetadata(''), null);
  assert.equal(systemVariableMetadata(null), null);
  assert.equal(systemVariableSavedInKey('drawing'), 'system_variables.saved_in.drawing');
  assert.equal(systemVariableSavedInKey('session'), 'system_variables.saved_in.session');
  assert.equal(systemVariableReferenceSavedInKey('drawing'), 'system_variables.reference.drawing');
  assert.equal(systemVariableReferenceSavedInKey('registry'), 'system_variables.reference.registry');
  assert.equal(
    systemVariableReferenceSavedInKey('not-saved'),
    'system_variables.reference.not_saved',
  );
  for (const key of [
    'system_variables.initial_value', 'system_variables.saved_in',
    'system_variables.description', 'system_variables.reference_note',
    'system_variables.saved_in_with_reference',
    systemVariableSavedInKey('drawing'), systemVariableSavedInKey('session'),
    systemVariableReferenceSavedInKey('drawing'), systemVariableReferenceSavedInKey('registry'),
    systemVariableReferenceSavedInKey('not-saved'),
    systemVariableReferenceSavedInKey('user-settings'),
  ]) {
    assert.equal(typeof en[key], 'string', key);
    assert.equal(typeof zh[key], 'string', key);
    assert.ok(en[key].trim().length > 0, key);
    assert.ok(zh[key].trim().length > 0, key);
  }
  assert.match(en['system_variables.reference_note'], /read-only/i);
});

test('Saved In shows the storage class without development wording', () => {
  const tr = (key, params) => (en[key] ?? '')
    .replace(/\{(\w+)\}/g, (_, name) => String(params?.[name] ?? ''));
  const zhTr = (key, params) => (zh[key] ?? '')
    .replace(/\{(\w+)\}/g, (_, name) => String(params?.[name] ?? ''));
  // drawing/drawing: one label.
  assert.equal(systemVariableSavedInLabel(systemVariableMetadata('GRID'), tr), 'Drawing');
  assert.equal(systemVariableSavedInLabel(systemVariableMetadata('GRID'), zhTr), '图纸');
  assert.equal(systemVariableSavedInLabel(systemVariableMetadata('SNAPUNIT'), tr), 'Drawing');
  assert.equal(systemVariableSavedInLabel(systemVariableMetadata('SNAPUNIT'), zhTr), '图纸');
  // session/drawing still shows the session label only.
  assert.equal(
    systemVariableSavedInLabel({ savedIn: 'session', referenceSavedIn: 'drawing' }, tr),
    'Session',
  );
  // session/registry (OSMODE) and session/not-saved (EXPLMODE).
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('OSMODE'), tr),
    'Session',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('OSMODE'), zhTr),
    '会话',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('EXPLMODE'), tr),
    'Session',
  );
  // `PICKADD` is session state.
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('PICKADD'), tr),
    'Session',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('PICKADD'), zhTr),
    '会话',
  );
  // The two layer-settings session preferences use the same session label.
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('LAYEREVALCTL'), tr),
    'Session',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('LAYEREVALCTL'), zhTr),
    '会话',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('SHOWLAYERUSAGE'), tr),
    'Session',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('SHOWLAYERUSAGE'), zhTr),
    '会话',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('VISRETAINMODE'), tr),
    'Session',
  );
  assert.equal(
    systemVariableSavedInLabel(systemVariableMetadata('VISRETAINMODE'), zhTr),
    '会话',
  );
  // No reference class (FSMODE): the storage class only.
  assert.equal(systemVariableSavedInLabel(systemVariableMetadata('FSMODE'), tr), 'Session');
  assert.equal(systemVariableSavedInLabel(systemVariableMetadata('FSMODE'), zhTr), '会话');
});

test('filterSystemVariables also matches description, saved-in and initial metadata', () => {
  const rows = [
    { name: 'PDMODE', value: '0', kind: 'integer', absent: null, watched: false },
    { name: 'OSMODE', value: '4133', kind: 'integer', absent: null, watched: false },
    { name: 'LTSCALE', value: '1', kind: 'real', absent: null, watched: false },
  ];
  const tr = key => en[key] ?? '';
  const zhTr = key => zh[key] ?? '';
  assert.deepEqual(filterSystemVariables(rows, 'object-snap', tr).map(row => row.name), ['OSMODE']);
  assert.deepEqual(filterSystemVariables(rows, 'bitcode', tr).map(row => row.name), ['OSMODE']);
  assert.deepEqual(
    filterSystemVariables(rows, 'global linetype', tr).map(row => row.name),
    ['LTSCALE'],
  );
  assert.deepEqual(filterSystemVariables(rows, '1.0000', tr).map(row => row.name), ['LTSCALE']);
  assert.deepEqual(filterSystemVariables(rows, 'session', tr).map(row => row.name), ['OSMODE']);
  assert.deepEqual(filterSystemVariables(rows, 'registry', tr).map(row => row.name), ['OSMODE']);
  assert.deepEqual(filterSystemVariables(rows, '会话', zhTr).map(row => row.name), ['OSMODE']);
  assert.deepEqual(filterSystemVariables(rows, '注册表', zhTr).map(row => row.name), ['OSMODE']);
  assert.deepEqual(
    filterSystemVariables(rows, 'drawing', tr).map(row => row.name),
    ['PDMODE', 'LTSCALE'],
  );
  assert.deepEqual(
    filterSystemVariables(rows, '图纸', zhTr).map(row => row.name),
    ['PDMODE', 'LTSCALE'],
  );
  const persistedRows = [
    { name: 'SNAPUNIT', value: '10', kind: 'real', absent: null, watched: false },
    { name: 'FSMODE', value: 'OFF', kind: 'string', absent: null, watched: false },
  ];
  assert.deepEqual(
    filterSystemVariables(persistedRows, '.ymodel', tr).map(row => row.name),
    ['SNAPUNIT'],
  );
  assert.deepEqual(
    filterSystemVariables(persistedRows, 'document header variables', tr).map(row => row.name),
    ['SNAPUNIT'],
  );
  assert.deepEqual(
    filterSystemVariables(persistedRows, '随图形', zhTr).map(row => row.name),
    ['SNAPUNIT'],
  );
  assert.deepEqual(
    filterSystemVariables(rows, '运行对象捕捉', zhTr).map(row => row.name),
    ['OSMODE'],
  );
  assert.deepEqual(filterSystemVariables(rows, '4133').map(row => row.name), ['OSMODE']);
  const unknown = { name: 'CUSTOMVAR', value: 'x', kind: 'string', absent: null, watched: false };
  assert.deepEqual(
    filterSystemVariables([...rows, unknown], 'custom', tr).map(row => row.name),
    ['CUSTOMVAR'],
  );
});

test('the dialog renders read-only metadata in order and keeps edit/watch paths', async () => {
  const dialog = await readModule('components/SystemVariablesDialog.tsx');
  const initial = dialog.indexOf("t('system_variables.initial_value')");
  const saved = dialog.indexOf("t('system_variables.saved_in')");
  const description = dialog.indexOf("t('system_variables.description')");
  assert.ok(initial > 0, 'Initial Value label');
  assert.ok(saved > initial, 'Saved In follows Initial Value');
  assert.ok(description > saved, 'Description follows Saved In');
  assert.ok(dialog.includes('data-sysvar-meta="initial"'));
  assert.ok(dialog.includes('data-sysvar-meta="saved-in"'));
  assert.ok(dialog.includes('data-sysvar-meta="description"'));
  assert.ok(dialog.includes('systemVariableMetadata(selectedRow.name)'));
  assert.ok(dialog.includes('systemVariableSavedInLabel(metadata, t)'));
  assert.equal(dialog.includes('system_variables.saved_in_with_reference'), false);
  assert.ok(dialog.includes("metadata?.initial ?? '—'"));
  assert.ok(dialog.includes("metadata === null ? '—' : t(metadata.descriptionKey)"));
  assert.ok(dialog.includes("t('system_variables.reference_note')"));
  assert.ok(dialog.includes('filterSystemVariables(candidates, query, t)'));
  assert.equal(dialog.includes('id="sysvar-initial"'), false);
  assert.equal(dialog.includes('id="sysvar-saved-in"'), false);
  assert.equal(dialog.includes('id="sysvar-description"'), false);
  assert.ok(dialog.includes('systemVariableSetCommand(selectedRow.name, draft)'));
  assert.ok(dialog.includes('systemVariableWatchCommand(selectedRow.name, selectedRow.watched)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('systemVariableValueErrorKey(draft'));
  assert.ok(dialog.includes('watchedSystemVariableRows(rows)'));
  assert.ok(dialog.includes('systemVariableRows(shell.status)'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const css = await readModule('components/system-variables.css');
  for (const selector of [
    '.sysvar__description', '.sysvar__description-text', '.sysvar__reference-note',
  ]) {
    assert.ok(css.includes(selector), selector);
  }
});

test('the local SYSVDLG grammar admits reads, edits and case-preserving files', () => {
  for (const ok of [
    'PDMODE', 'PDMODE 3', 'SNAPUNIT 25', 'SAVE MixedCase.json',
    'RESTORE "/tmp/My File.json"', 'INSBASE 1,2,3',
  ]) {
    assert.equal(isSysvdlgArgument(ok), true, ok);
  }
  for (const bad of ['', 'SAVE', 'RESTORE', 'SAVE a b', 'RESTORE ""']) {
    assert.equal(isSysvdlgArgument(bad), false, bad);
  }
  const doc = { documentLabel: 'plan.dwg', loading: false };
  for (const line of ['SYSVDLG PDMODE', 'SYSVDLG PDMODE 3', 'SYSVDLG SAVE MixedCase.json']) {
    assert.equal(admitCommandText(line, { status: doc }).kind, 'admitted', line);
  }
  const save = 'SYSVDLG SAVE MixedCase.json';
  assert.equal(commandTextForHost(splitCommandText(save), save), save, 'file path keeps case');
  assert.equal(systemVariableValueErrorKey(''), 'system_variables.error.value_required');
  assert.equal(systemVariableValueErrorKey('3\n0'), 'system_variables.error.value_invalid');
  assert.equal(systemVariableValueErrorKey(' 3 '), null);
  assert.equal(systemVariableSetCommand('pdmode', '3'), 'SYSVDLG PDMODE 3');
  assert.equal(systemVariableSetCommand('PDMODE', ''), null);
  assert.equal(systemVariableWatchCommand('pdmode', false), 'SYSVARMONITOR ADD PDMODE');
  assert.equal(systemVariableWatchCommand('PDMODE', true), 'SYSVARMONITOR REMOVE PDMODE');
  assert.equal(systemVariableWatchCommand('', false), null);
  assert.deepEqual(filterSystemVariables([live, absent], 'viewport'), [absent]);
  assert.deepEqual(filterSystemVariables([live, absent], 'INTEGER'), [live]);
  assert.deepEqual(filterSystemVariables([live, absent], ''), [live, absent]);
  assert.deepEqual(systemVariableRows({ systemVariables: [live, absent] }), [live, absent]);
  assert.deepEqual(systemVariableRows(null), []);
});

test('systemVariables status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, systemVariables: [live, absent] });
  assert.equal(systemVariablesOf(status).length, 2);
  assert.equal(systemVariablesOf(status)[0].watched, true);
  assert.equal(systemVariablesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...live, name: '' },
    { ...live, value: null },
    { ...live, kind: null },
    { ...live, absent: 'reason' },
    { ...absent, value: '3', kind: 'integer' },
    { ...live, watched: 'yes' },
    { ...live, value: null, kind: 'integer' },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, systemVariables: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the System Variables dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/SystemVariablesDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('systemVariableRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './system-variables.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly systemVariables: boolean'));
  assert.ok(surfaces.includes('export function openSystemVariablesDialog()'));
  assert.ok(surfaces.includes('export function closeSystemVariablesDialog()'));
  assert.ok(surfaces.includes('readonly systemVariableMonitor: boolean'));
  assert.ok(surfaces.includes('export function openSystemVariableMonitor()'));
  assert.ok(surfaces.includes('export function closeSystemVariableMonitor()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.systemVariables ? <SystemVariablesDialog onClose={closeSystemVariablesDialog} /> : null}'));
  assert.ok(chrome.includes('{state.systemVariableMonitor ? <SystemVariablesDialog monitor onClose={closeSystemVariableMonitor} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openSystemVariablesDialog,'));
  assert.ok(app.includes('openSystemVariableMonitor,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'systemVariables': openSystemVariablesDialog(); break;"));
  assert.ok(selectors.includes("case 'systemVariableMonitor': openSystemVariableMonitor(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['system_variables.title', 'system_variables.hint',
      'system_variables.no_document', 'system_variables.variables', 'system_variables.filter',
      'system_variables.filter_placeholder', 'system_variables.empty', 'system_variables.no_match',
      'system_variables.not_stored', 'system_variables.watched',
      'system_variables.selected_section', 'system_variables.kind', 'system_variables.value',
      'system_variables.absent_detail', 'system_variables.edit_section',
      'system_variables.value_label', 'system_variables.apply', 'system_variables.reset',
      'system_variables.watch', 'system_variables.unwatch', 'system_variables.monitor_note',
      'system_variables.error.value_required', 'system_variables.error.value_invalid',
      'system_variables.error.failed', 'system_variables.watched_only',
      'system_variable_monitor.title', 'system_variable_monitor.hint',
      'system_variable_monitor.no_watched', 'draw.kind.sysvdlg', 'draw.kind.sysvdlg.hint',
      'draw.kind.sysvarmonitor', 'draw.kind.sysvarmonitor.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.sysvdlg.hint'], /System Variables dialog/i);
  assert.match(en['draw.kind.sysvdlg.hint'], /never \.svf/i);
  assert.match(en['draw.kind.sysvdlg.hint'], /NOT IMPLEMENTED/i);
  assert.match(en['draw.kind.sysvarmonitor.hint'], /System Variable Monitor surface/i);
  assert.match(en['draw.kind.sysvarmonitor.hint'], /never persisted/i);
});

test('System Variables copy carries no development wording or reference notes', () => {
  const DEV_EN = /not modelled|not modeled|this build|reference implementation|\bhost\b|registry|session-only|modelled|not active yet|本构建|未建模|参考实现|宿主|注册表/i;
  const DEV_ZH = /本构建|未建模|参考实现|宿主|注册表|会话级|仅会话|建模|尚未生效|待实现/;
  for (const [key, value] of Object.entries(en)) {
    if (!key.startsWith('system_variables.') && !key.startsWith('system_variable_monitor.')) continue;
    if (key.startsWith('system_variables.reference.') || key === 'system_variables.saved_in_with_reference') continue;
    assert.equal(DEV_EN.test(value), false, `${key}: ${value}`);
  }
  for (const [key, value] of Object.entries(zh)) {
    if (!key.startsWith('system_variables.') && !key.startsWith('system_variable_monitor.')) continue;
    if (key.startsWith('system_variables.reference.') || key === 'system_variables.saved_in_with_reference') continue;
    assert.equal(DEV_ZH.test(value), false, `${key}: ${value}`);
  }
  assert.equal(en['system_variables.hint'], 'Browse and edit system variables. Apply sets the value; Watch tracks changes.');
  assert.equal(zh['system_variables.hint'], '浏览并编辑系统变量。应用将设置该值；监视将跟踪其变化。');
  assert.equal(en['system_variables.desc.osmode'].includes('reference implementation'), false);
  assert.equal(zh['system_variables.desc.osmode'].includes('参考实现'), false);
  assert.equal(en['system_variables.desc.zoomwheel'].includes('registry'), false);
  assert.equal(zh['system_variables.desc.zoomwheel'].includes('注册表'), false);
});
