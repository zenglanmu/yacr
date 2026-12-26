// The mechanical Weldment tray panel (round 103; profile list read in round 106;
// CSV cut-list export entry in round 107; two-step inline row delete in round
// 108; inline row rename entry in round 113).
//
// Seven already-typed host command families share one chrome-local tray panel:
// `STRUCTURALMEMBER <size>`, `ENDCAP <thickness>`, `GUSSET <height> <thickness>`,
// `WELDBEAD <leg> <length>`, `ENDTRIM <angle>`,
// `WELDPROFILE ADD|RENAME|DELETE` and the read-only `WELDCUTLISTEXPORT
// <path.csv>` export. The pure builders stay in `weldment.ts`; the panel owns
// the fields and sends the line on the one `cad_command` funnel.
// The host validates the document, the current selection and the numeric
// ranges, and its refusal is shown verbatim. The profile section lists the
// document's real catalog read from `cad_status.weldProfiles[]` (the round-106
// status read), selecting a row only pre-fills the rename/delete fields, each
// row carries an inline rename entry that pre-fills the current name, clears
// the new name, focuses the new-name input and dispatches nothing, and each
// row carries a two-step inline delete that dispatches only on the second
// click. No model result is fabricated.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { weldProfilesOf } from '../src/cad/cad-status-shape.ts';
import {
  endCapCommand,
  endTrimCommand,
  gussetCommand,
  structuralMemberCommand,
  weldBeadCommand,
  weldCutListExportCommand,
  weldProfileAddCommand,
  weldProfileDeleteCommand,
  weldProfileRenameCommand,
  weldProfileSummary,
  weldmentPanelInvalidKey,
} from '../src/domains/mechanical/weldment.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
} from '../src/domains/mechanical/mechanical-help.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels)
  .flatMap(panel => [...panel.items]);

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('structural-member, end-cap, gusset and weld-bead builders are exact and host-bounded', () => {
  assert.equal(structuralMemberCommand(5), 'STRUCTURALMEMBER 5');
  assert.equal(structuralMemberCommand('12.5'), 'STRUCTURALMEMBER 12.5');
  assert.equal(structuralMemberCommand(' 12.5 '), 'STRUCTURALMEMBER 12.5');
  assert.equal(structuralMemberCommand(1), 'STRUCTURALMEMBER 1');
  assert.equal(structuralMemberCommand(200), 'STRUCTURALMEMBER 200');
  for (const size of [0, 0.5, 201, -1, NaN, Infinity, -Infinity, 'x', '']) {
    assert.equal(structuralMemberCommand(size), null, `size=${String(size)}`);
  }

  assert.equal(endCapCommand(3), 'ENDCAP 3');
  assert.equal(endCapCommand('0.5'), 'ENDCAP 0.5');
  assert.equal(endCapCommand(50), 'ENDCAP 50');
  for (const thickness of [0, 0.4, 51, -1, NaN, Infinity, 'x', '']) {
    assert.equal(endCapCommand(thickness), null, `thickness=${String(thickness)}`);
  }

  assert.equal(gussetCommand(40, 4), 'GUSSET 40 4');
  assert.equal(gussetCommand('40', '0.5'), 'GUSSET 40 0.5');
  assert.equal(gussetCommand(1, 50), 'GUSSET 1 50');
  assert.equal(gussetCommand(500, 0.5), 'GUSSET 500 0.5');
  for (const height of [0, 0.5, 501, -1, NaN, Infinity, 'x', '']) {
    assert.equal(gussetCommand(height, 4), null, `height=${String(height)}`);
  }
  for (const thickness of [0, 0.4, 51, -1, NaN, Infinity, 'x', '']) {
    assert.equal(gussetCommand(40, thickness), null, `thickness=${String(thickness)}`);
  }

  assert.equal(weldBeadCommand(6, 40), 'WELDBEAD 6 40');
  assert.equal(weldBeadCommand('1', '0.1'), 'WELDBEAD 1 0.1');
  assert.equal(weldBeadCommand(50, 1000), 'WELDBEAD 50 1000');
  for (const leg of [0, 0.5, 51, -1, NaN, Infinity, 'x', '']) {
    assert.equal(weldBeadCommand(leg, 40), null, `leg=${String(leg)}`);
  }
  for (const length of [0, -1, NaN, Infinity, 'x', '']) {
    assert.equal(weldBeadCommand(6, length), null, `length=${String(length)}`);
  }
});

test('the end-trim builder follows the syntax layer and leaves the 1..=60 range to the host', () => {
  assert.equal(endTrimCommand(20), 'ENDTRIM 20');
  assert.equal(endTrimCommand('1'), 'ENDTRIM 1');
  assert.equal(endTrimCommand('0.5'), 'ENDTRIM 0.5');
  assert.equal(endTrimCommand(61), 'ENDTRIM 61');
  for (const angle of [0, -1, NaN, Infinity, -Infinity, 'x', '']) {
    assert.equal(endTrimCommand(angle), null, `angle=${String(angle)}`);
  }
});

test('weld-profile ADD normalizes RECT/TUBE and enforces the host name and size rules', () => {
  assert.equal(
    weldProfileAddCommand('R20x30', 'RECT', 20, 30),
    'WELDPROFILE ADD R20x30 RECT 20 30',
  );
  assert.equal(
    weldProfileAddCommand('  R20x30  ', 'rect', '20', '30'),
    'WELDPROFILE ADD R20x30 RECT 20 30',
    'the name is trimmed and the kind is normalized to uppercase',
  );
  assert.equal(
    weldProfileAddCommand('T40x4', 'Tube', 40, 4),
    'WELDPROFILE ADD T40x4 TUBE 40 4',
  );
  assert.equal(
    weldProfileAddCommand('T40x4', ' TUBE ', 40, 19.9),
    'WELDPROFILE ADD T40x4 TUBE 40 19.9',
  );
  for (const kind of ['PLATE', '', 'R', 'TUBE2', 'RECTX']) {
    assert.equal(weldProfileAddCommand('P1', kind, 20, 30), null, `kind=${kind}`);
  }
  for (const name of [
    '', ' ', 'bad name', 'bad\tname', 'bad\nname', 'bad\u0000name', 'é', 'A/B', 'A+B',
    'A'.repeat(33),
  ]) {
    assert.equal(weldProfileAddCommand(name, 'RECT', 20, 30), null, `name=${JSON.stringify(name)}`);
  }
  assert.equal(
    weldProfileAddCommand('A'.repeat(32), 'RECT', 20, 30),
    `WELDPROFILE ADD ${'A'.repeat(32)} RECT 20 30`,
    'the host cap is 32 characters',
  );
  assert.equal(
    weldProfileAddCommand('A_B-C.1', 'RECT', 20, 30),
    'WELDPROFILE ADD A_B-C.1 RECT 20 30',
  );
  for (const [first, second] of [
    [0, 30], [501, 30], [NaN, 30], [Infinity, 30], ['', 30],
    [20, 0], [20, 501], [20, NaN], [20, Infinity], [20, ''],
  ] as const) {
    assert.equal(
      weldProfileAddCommand('R1', 'RECT', first, second),
      null,
      `RECT ${String(first)} ${String(second)}`,
    );
  }
  for (const [size, wall] of [
    [0, 4], [501, 4], [NaN, 4], [40, 0], [40, -1], [40, NaN],
    [40, 20], [40, 21],
  ] as const) {
    assert.equal(
      weldProfileAddCommand('T1', 'TUBE', size, wall),
      null,
      `TUBE ${String(size)} ${String(wall)}`,
    );
  }
});

test('weld-profile rename and delete use the same single-token name rule', () => {
  assert.equal(weldProfileRenameCommand('A', 'B'), 'WELDPROFILE RENAME A B');
  assert.equal(
    weldProfileRenameCommand('  old  ', ' new_1 '),
    'WELDPROFILE RENAME old new_1',
  );
  assert.equal(
    weldProfileRenameCommand('A'.repeat(32), 'B'),
    `WELDPROFILE RENAME ${'A'.repeat(32)} B`,
  );
  for (const [from, to] of [
    ['', 'B'], ['A', ''], ['bad name', 'B'], ['A', 'bad name'],
    ['bad\nname', 'B'], ['A', 'bad\tname'], ['é', 'B'], ['A', 'B/C'],
    ['A'.repeat(33), 'B'], ['A', 'B'.repeat(33)],
  ]) {
    assert.equal(
      weldProfileRenameCommand(from, to),
      null,
      `${JSON.stringify(from)} -> ${JSON.stringify(to)}`,
    );
  }
  assert.equal(weldProfileDeleteCommand('A'), 'WELDPROFILE DELETE A');
  assert.equal(weldProfileDeleteCommand('  T40x4  '), 'WELDPROFILE DELETE T40x4');
  for (const name of ['', ' ', 'bad name', 'bad\nname', 'bad\u0000name', 'é', 'A/B', 'A'.repeat(33)]) {
    assert.equal(weldProfileDeleteCommand(name), null, JSON.stringify(name));
  }
});

test('weldCutListExportCommand keeps the typed path and mirrors the host .csv grammar', () => {
  assert.equal(
    weldCutListExportCommand('/tmp/Cut List.csv'),
    'WELDCUTLISTEXPORT /tmp/Cut List.csv',
  );
  assert.equal(
    weldCutListExportCommand('  C:\\Work\\Plan.CSV  '),
    'WELDCUTLISTEXPORT C:\\Work\\Plan.CSV',
  );
  assert.equal(weldCutListExportCommand('cut.csv'), 'WELDCUTLISTEXPORT cut.csv');
  for (const bad of [
    '', '   ', 'cut.txt', 'cut', '.csv.bak', 'cut.csv.bak',
    'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007',
  ]) {
    assert.equal(weldCutListExportCommand(bad), null, JSON.stringify(bad));
  }
});

test('cad_status.weldProfiles is optional, defaults to empty and rejects malformed rows', () => {
  const base = {
    documentLabel: null, entityCount: null, loading: false, importProgress: null,
    error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
    snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false,
    canFit: false, backend: null, adapter: null, camera: null, importCount: 0,
    frameCount: 0, cursorWorld: null,
    selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
  };
  const older = { ...base };
  assert.equal(parseCadStatus(older), older, 'an older host payload parses unchanged');
  assert.deepEqual(weldProfilesOf(parseCadStatus(older)), []);
  assert.deepEqual(weldProfilesOf(null), []);
  assert.deepEqual(weldProfilesOf(undefined), []);

  const rows = [
    { name: 'R40x60', kind: 'rect', width: 40, height: 60 },
    { name: 'T40x4', kind: 'tube', width: 40, height: 40, wall: 4 },
  ];
  const withRows = { ...base, weldProfiles: rows };
  assert.deepEqual(parseCadStatus(withRows).weldProfiles, rows);
  assert.deepEqual(weldProfilesOf(parseCadStatus(withRows)), rows);

  for (const bad of [
    {},
    { name: '', kind: 'rect', width: 10, height: 10 },
    { name: 'X', kind: 'circle', width: 10, height: 10 },
    { name: 'X', kind: 'rect', width: 0, height: 10 },
    { name: 'X', kind: 'rect', width: 10, height: -1 },
    { name: 'X', kind: 'rect', width: '10', height: 10 },
    { name: 'X', kind: 'tube', width: 10, height: 10 },
    { name: 'X', kind: 'tube', width: 10, height: 20, wall: 2 },
    { name: 'X', kind: 'tube', width: 10, height: 10, wall: 0 },
    { name: 'X', kind: 'rect', width: 10, height: 10, wall: -2 },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...base, weldProfiles: [bad] }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(bad),
    );
  }
  assert.throws(
    () => parseCadStatus({ ...base, weldProfiles: 'none' }),
    /CAD_STATUS_INVALID/,
  );
});

test('weldProfileSummary renders the stored kind and real dimensions from the catalogs', async () => {
  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const tEn = createTranslator({ en }, 'en');
  const tZh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
  assert.equal(
    weldProfileSummary({ name: 'R40x60', kind: 'rect', width: 40, height: 60 }, tEn),
    'Rectangle (RECT) 40×60',
  );
  assert.equal(
    weldProfileSummary({ name: 'T40x4', kind: 'tube', width: 40, height: 40, wall: 4 }, tEn),
    'Square tube (TUBE) 40×40×4',
  );
  assert.equal(
    weldProfileSummary({ name: 'R40x60', kind: 'rect', width: 40, height: 60 }, tZh),
    '矩形（RECT） 40×60',
  );
  assert.equal(
    weldProfileSummary({ name: 'T40x4', kind: 'tube', width: 40, height: 40, wall: 4 }, tZh),
    '方管（TUBE） 40×40×4',
  );
  assert.equal(
    weldProfileSummary({ name: 'T40', kind: 'tube', width: 40, height: 40, wall: null }, tEn),
    'Square tube (TUBE) 40×40',
    'a hand-built tube row without a wall invents no thickness',
  );
});

test('the panel invalid-key mapping names each builder family', () => {
  assert.equal(weldmentPanelInvalidKey('member'), 'weldment.panel.invalid.member');
  assert.equal(weldmentPanelInvalidKey('endCap'), 'weldment.panel.invalid.endcap');
  assert.equal(weldmentPanelInvalidKey('gusset'), 'weldment.panel.invalid.gusset');
  assert.equal(weldmentPanelInvalidKey('weldBead'), 'weldment.panel.invalid.weld');
  assert.equal(weldmentPanelInvalidKey('endTrim'), 'weldment.panel.invalid.trim');
  assert.equal(weldmentPanelInvalidKey('profileAdd'), 'weldment.panel.invalid.profile');
  assert.equal(weldmentPanelInvalidKey('profileName'), 'weldment.panel.invalid.profile_name');
});

test('the weldment tray panel is a real weldmentPanel body appended before the sketch-fillet, sketch-chamfer and mirror-component rows', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'assembly.weldment');
  assert.ok(panel, 'the weldment panel is in the mechanical tray');
  assert.equal(panel.kind, 'weldmentPanel');
  assert.equal(panel.titleKey, 'weldment.panel.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 4]?.id, 'assembly.weldment');
});

test('the Features row opens the weldment panel through the shell action', () => {
  assert.equal(SHELL_ACTIONS.weldmentPanel, 'weldmentPanel');
  const item = items.find(entry => entry.id === 'mechanical.weldment');
  assert.ok(item, 'the weldment row exists');
  assert.equal(item.action, SHELL_ACTIONS.weldmentPanel);
  assert.equal(item.labelKey, 'weldment.item.tab');
  assert.equal(item.icon, 'hatch');
  assert.equal(item.command, undefined, 'the panel owns every typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.hintKey, undefined, 'the row adds no explicit hint');
  const help = mechanicalHelpEntryFor('action', SHELL_ACTIONS.weldmentPanel);
  assert.ok(help && help.kind === 'action');
  assert.equal(help.id, 'mechanical.weldment');
  assert.equal(help.labelKey, 'weldment.item.tab');
  assert.equal(help.icon, 'hatch');
  assert.equal(help.category, 'mechanical.tab.features');
  assert.equal(help.hintKey, 'weldment.item.tab.hint');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(
      entry => entry.kind === 'action' && entry.action === SHELL_ACTIONS.weldmentPanel,
    ).length,
    1,
    'the action appears once in the real Help Center catalog',
  );
});

test('the action table, tray body, slots and registry register the weldmentPanel kind', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /weldmentPanel: \(\) => focusTrayPanel\('assembly\.weldment'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ WeldmentPanel \} from '\.\.\/mechanical\/WeldmentPanel\.tsx';/);
  assert.match(body, /case 'weldmentPanel': return <WeldmentPanel \/>;/);
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\| 'weldmentPanel'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'assemblyInsert', 'weldmentPanel', 'configurations'/);
  const shell = await readModule('shell/shell-value.ts');
  assert.ok(shell.includes('else if (PANEL_ACTIONS[action]) PANEL_ACTIONS[action]();'));
});

test('the panel builds every line through the weldment helpers on one cad_command funnel', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes('useI18n'));
  assert.ok(source.includes('useShell'));
  assert.ok(source.includes('const hasDocument = (shell.status?.documentLabel ?? null) !== null;'));
  assert.ok(source.includes("import { weldProfilesOf } from '../../cad/cad-status-shape.ts';"));
  assert.ok(source.includes('const profiles = weldProfilesOf(shell.status);'));
  assert.ok(source.includes('weldProfileSummary,'));
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command IPC');
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /\.accepted !== true/);
  assert.match(source, /throw new Error\(refusalText\(answer, command\)\)/);
  assert.match(source, /role="alert"/);
  assert.ok(source.includes('function refusalText(answer: unknown, command: string): string {'));
  assert.ok(source.includes('setError(reason instanceof Error ? reason.message : String(reason));'));

  for (const builderCall of [
    'structuralMemberCommand(memberSize)',
    'endCapCommand(capThickness)',
    'gussetCommand(gussetHeight, gussetThickness)',
    'weldBeadCommand(weldLeg, weldLength)',
    'endTrimCommand(trimAngle)',
    'weldProfileAddCommand(profileName, profileKind, profileFirst, profileSecond)',
    'weldProfileRenameCommand(renameFrom, renameTo)',
    'weldProfileDeleteCommand(deleteName)',
    'weldProfileDeleteCommand(profile.name)',
    'weldCutListExportCommand(exportPath)',
  ]) {
    assert.ok(source.includes(builderCall), `missing ${builderCall}`);
  }
  assert.equal((source.match(/weldmentPanelInvalidKey\(/g) ?? []).length, 9);
  for (const [commandVar, field] of [
    ['member', 'member'], ['cap', 'endCap'], ['gusset', 'gusset'], ['weld', 'weldBead'],
    ['trim', 'endTrim'], ['profileAdd', 'profileAdd'],
  ] as const) {
    assert.ok(source.includes(`run(${commandVar}, weldmentPanelInvalidKey('${field}'))`));
  }
  assert.ok(source.includes("run(cutExport, 'weldment.panel.cutexport.invalid')"));
  assert.equal(
    (source.match(/weldmentPanelInvalidKey\('profileName'\)/g) ?? []).length,
    3,
    'rename, the delete form and the inline row confirm share the same key',
  );

  assert.ok(source.includes("const run = async (command: string | null, invalidKey = 'weldment.panel.invalid') => {"));
  assert.ok(source.includes('if (!hasDocument) {'));
  assert.ok(source.includes("setError(t('weldment.panel.no_document'));"));
  assert.ok(source.includes('if (command === null) {'));
  assert.ok(source.includes('setError(t(invalidKey));'));
  const runAt = source.indexOf('const run = async');
  const guardAt = source.indexOf('if (command === null)');
  const invokeAt = source.indexOf("invoke('cad_command'");
  assert.ok(runAt > 0 && guardAt > runAt && invokeAt > guardAt, 'local validation precedes IPC');

  for (const [state, setter] of [
    ['memberSize', 'setMemberSize'], ['capThickness', 'setCapThickness'],
    ['gussetHeight', 'setGussetHeight'], ['gussetThickness', 'setGussetThickness'],
    ['weldLeg', 'setWeldLeg'], ['weldLength', 'setWeldLength'],
    ['trimAngle', 'setTrimAngle'], ['profileName', 'setProfileName'],
    ['profileFirst', 'setProfileFirst'], ['profileSecond', 'setProfileSecond'],
    ['renameFrom', 'setRenameFrom'], ['renameTo', 'setRenameTo'],
    ['deleteName', 'setDeleteName'],
    ['exportPath', 'setExportPath'],
  ]) {
    assert.ok(
      source.includes(`const [${state}, ${setter}] = useState('');`),
      `${state} has no prefilled fabricated value`,
    );
  }
  assert.ok(source.includes("const [profileKind, setProfileKind] = useState<WeldProfileKind>('RECT');"));
  assert.ok(source.includes('const locked = !hasDocument || busy;'));
  assert.equal((source.match(/disabled=\{locked\}/g) ?? []).length, 7, 'seven disabled sections');
  assert.match(source, /role="status">\{t\('weldment\.panel\.no_document'\)\}/);
});

test('the panel sections carry selection hints and switch the profile-size labels by kind', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  for (const section of ['member', 'endcap', 'gusset', 'weld', 'trim', 'profile', 'cutexport']) {
    assert.ok(source.includes(`<legend>{t('weldment.panel.${section}.heading')}</legend>`));
    assert.ok(source.includes(`{t('weldment.panel.${section}.hint')}`));
  }
  assert.ok(source.includes("? 'weldment.panel.profile.width'"));
  assert.ok(source.includes(": 'weldment.panel.profile.side';"));
  assert.ok(source.includes("? 'weldment.panel.profile.height'"));
  assert.ok(source.includes(": 'weldment.panel.profile.wall';"));
  assert.ok(source.includes("{t(profileFirstLabel)}"));
  assert.ok(source.includes("{t(profileSecondLabel)}"));
  assert.ok(source.includes('<option value="RECT">{t(\'weldment.panel.profile.kind.rect\')}</option>'));
  assert.ok(source.includes('<option value="TUBE">{t(\'weldment.panel.profile.kind.tube\')}</option>'));
  assert.ok(source.includes("event.currentTarget.value === 'TUBE' ? 'TUBE' : 'RECT'"));
  for (const key of [
    'weldment.panel.member.apply', 'weldment.panel.endcap.apply',
    'weldment.panel.gusset.apply', 'weldment.panel.weld.apply',
    'weldment.panel.trim.apply', 'weldment.panel.profile.add',
    'weldment.panel.profile.rename', 'weldment.panel.profile.delete',
  ]) {
    assert.ok(source.includes(`{t('${key}')}`), key);
  }
});

test('the cut-list export section validates the path locally before the one command funnel', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes('const cutExport = weldCutListExportCommand(exportPath);'));
  assert.ok(source.includes("const [exportPath, setExportPath] = useState('');"));
  assert.ok(source.includes('<span>{t(\'weldment.panel.cutexport.path\')}</span>'));
  assert.ok(source.includes("placeholder={t('weldment.panel.cutexport.placeholder')}"));
  assert.ok(source.includes("aria-label={t('weldment.panel.cutexport.path')}"));
  assert.ok(source.includes("{t('weldment.panel.cutexport.apply')}"));
  assert.ok(source.includes("onClick={() => void run(cutExport, 'weldment.panel.cutexport.invalid')}"));
  assert.ok(source.includes("run(cutExport, 'weldment.panel.cutexport.invalid')"));
  const computedAt = source.indexOf('const cutExport = weldCutListExportCommand(exportPath);');
  const guardAt = source.indexOf('if (command === null)');
  const invokeAt = source.indexOf("invoke('cad_command'");
  assert.ok(
    computedAt > 0 && guardAt > computedAt && invokeAt > guardAt,
    'path validation runs locally before the single IPC funnel',
  );
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'the export reuses the one cad_command IPC');
  assert.doesNotMatch(
    source,
    /type="file"|showOpenFilePicker|showSaveFilePicker/,
    'no file picker is opened; the destination is a typed line',
  );
  assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB|@tauri-apps/);
  assert.equal(
    (source.match(/disabled=\{locked\}/g) ?? []).length,
    7,
    'the export section follows the document lock',
  );

  const model = await readModule('domains/mechanical/weldment.ts');
  assert.equal(model.includes('invoke('), false, 'the path builder stays pure');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hard-coded CJK in the weldment helpers');
});

test('the panel lists the status profiles, keeps no local copy and fabricates no result', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes('<ul className="weldment-panel__profile-list">'));
  assert.ok(source.includes('profiles.map(profile => {'));
  assert.ok(source.includes('<li key={profile.name} className="weldment-panel__profile-row">'));
  assert.ok(source.includes('const summary = weldProfileSummary(profile, t);'));
  assert.ok(source.includes('title={profile.name}'));
  assert.ok(source.includes('title={summary}'));
  assert.equal((source.match(/weldProfilesOf\(/g) ?? []).length, 1, 'one real status read');
  assert.equal(source.includes('setProfiles'), false, 'no local list state mirrors the catalog');
  assert.equal(source.includes('setResult'), false);
  assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB|@tauri-apps/);
  assert.doesNotMatch(source, /<style/);
  assert.ok(source.includes("import './mechanical-weldment-panel.css';"));
  const css = await readModule('domains/mechanical/mechanical-weldment-panel.css');
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const match of clean.matchAll(/([^{}]+)\{/g)) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector === '') continue;
      assert.ok(
        selector.startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${selector}`,
      );
    }
  }
});

test('the panel lists real profiles with an empty state and selects a row by pre-filling the name fields', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes('{hasDocument ? ('));
  assert.ok(source.includes('profiles.length === 0 ? ('));
  assert.ok(source.includes("{t('weldment.panel.profile.empty')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.list_label')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.select')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.select_hint')}"));
  assert.ok(source.includes('const selectProfile = (name: string) => {'));
  assert.ok(source.includes('setRenameFrom(name);'));
  assert.ok(source.includes('setDeleteName(name);'));
  assert.ok(source.includes('onClick={() => selectProfile(profile.name)}'));
  const selectAt = source.indexOf('const selectProfile =');
  const runAt = source.indexOf('const run = async');
  assert.ok(selectAt > 0 && runAt > selectAt);
  assert.equal(
    source.slice(selectAt, runAt).includes('invoke('),
    false,
    'selecting a row only pre-fills local fields and dispatches nothing',
  );
  const listAt = source.indexOf('<ul className="weldment-panel__profile-list">');
  const addAt = source.indexOf("{t('weldment.panel.profile.add')}");
  assert.ok(listAt > 0 && addAt > listAt, 'the profile list precedes the add form');
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'selection adds no IPC funnel');
  assert.ok(source.includes('role="alert"'));
  assert.equal((source.match(/disabled=\{locked\}/g) ?? []).length, 7, 'seven disabled sections');
});

test('each profile row arms a pending delete first and dispatches only on confirm', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(
    source.includes('const [pendingDelete, setPendingDelete] = useState<string | null>(null);'),
    'the pending row starts empty so no row is pre-armed',
  );
  assert.ok(
    source.includes('pendingDelete === profile.name ? ('),
    'only the armed row renders the confirm pair',
  );
  assert.equal(
    source.split('onClick={() => setPendingDelete(profile.name)}').length - 1,
    1,
    'the first click only arms the row',
  );
  const armAt = source.indexOf('onClick={() => setPendingDelete(profile.name)}');
  const armBlock = source.slice(
    source.lastIndexOf('<button', armAt),
    source.indexOf('</button>', armAt),
  );
  assert.equal(armBlock.includes('run('), false, 'arming the row dispatches no command');
  assert.equal(armBlock.includes('invoke('), false, 'arming the row makes no IPC');
  assert.ok(
    source.includes("void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));"),
    'confirmation dispatches the real WELDPROFILE DELETE line on the one funnel',
  );
  const armedAt = source.indexOf('pendingDelete === profile.name');
  const confirmAt = source.indexOf("{t('weldment.panel.profile.delete_confirm')}", armedAt);
  assert.ok(armedAt > 0 && confirmAt > armedAt);
  const confirmBlock = source.slice(
    source.lastIndexOf('<button', confirmAt),
    source.indexOf('</button>', confirmAt),
  );
  assert.ok(confirmBlock.includes('setPendingDelete(null);'), 'confirm clears the armed row immediately');
  assert.ok(
    confirmBlock.includes("void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));"),
    'confirm goes through the shared run funnel',
  );
  const cancelAt = source.indexOf("{t('weldment.panel.profile.delete_cancel')}", armedAt);
  assert.ok(cancelAt > armedAt);
  const cancelBlock = source.slice(
    source.lastIndexOf('<button', cancelAt),
    source.indexOf('</button>', cancelAt),
  );
  assert.ok(cancelBlock.includes('onClick={() => setPendingDelete(null)}'));
  assert.equal(cancelBlock.includes('run('), false, 'cancelling dispatches nothing');
  assert.equal(cancelBlock.includes('invoke('), false, 'cancelling makes no IPC');

  assert.ok(source.includes("{t('weldment.panel.profile.delete_row')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.delete_confirm')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.delete_cancel')}"));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.delete_row')} ${profile.name}`}"));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.delete_confirm')} ${profile.name}`}"));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.delete_cancel')} ${profile.name}`}"));

  assert.equal(
    source.match(/setPendingDelete\(null\)/g)?.length ?? 0,
    4,
    'select, begin rename, confirm and cancel each clear the armed row',
  );
  const selectAt = source.indexOf('const selectProfile =');
  const runAt = source.indexOf('const run = async');
  assert.ok(selectAt > 0 && runAt > selectAt);
  assert.ok(
    source.slice(selectAt, runAt).includes('setPendingDelete(null);'),
    'selecting a row clears any armed delete',
  );

  assert.doesNotMatch(
    source,
    /window\.confirm|\bconfirm\(|\bsetTimeout\b|\bsetInterval\b/,
    'no modal dialog or timer confirms the delete',
  );
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'the inline delete reuses the one cad_command funnel');
  assert.match(source, /role="alert"/);
  assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB|@tauri-apps/);
});

test('each profile row offers an inline rename entry that pre-fills the current name, clears the new name and focuses it', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes("import React, { useRef, useState } from 'react';"));
  assert.ok(source.includes('const renameToRef = useRef<HTMLInputElement | null>(null);'));
  assert.ok(source.includes('const beginRenameRow = (name: string) => {'));
  const beginAt = source.indexOf('const beginRenameRow =');
  const runAt = source.indexOf('const run = async');
  assert.ok(beginAt > 0 && runAt > beginAt, 'beginRenameRow precedes the command funnel');
  const beginBlock = source.slice(beginAt, runAt);
  for (const line of [
    'setRenameFrom(name);',
    "setRenameTo('');",
    "setError('');",
    'setPendingDelete(null);',
    'renameToRef.current?.focus();',
  ]) {
    assert.ok(beginBlock.includes(line), `beginRenameRow missing ${line}`);
  }
  assert.equal(beginBlock.includes('selectProfile('), false, 'rename entry does not reuse selectProfile');
  assert.equal(beginBlock.includes('setDeleteName('), false, 'rename entry leaves the delete name alone');
  assert.equal(beginBlock.includes('invoke('), false, 'rename entry dispatches no command');
  assert.equal(beginBlock.includes('run('), false, 'rename entry never enters the command funnel');
  assert.equal(beginBlock.includes('weldProfileRenameCommand('), false, 'the rename line is not built on click');

  const selectAt = source.indexOf('onClick={() => selectProfile(profile.name)}');
  const renameAt = source.indexOf('onClick={() => beginRenameRow(profile.name)}');
  const deleteAt = source.indexOf("aria-label={`${t('weldment.panel.profile.delete_row')} ${profile.name}`}");
  assert.ok(selectAt > 0 && renameAt > selectAt && deleteAt > renameAt,
    'row action order: select, rename, delete');
  assert.ok(source.includes('className="assembly-mates__apply-button weldment-panel__profile-rename"'));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.rename_row')} ${profile.name}`}"));
  assert.ok(source.includes("{t('weldment.panel.profile.rename_row')}"));

  assert.equal(
    source.split('ref={renameToRef}').length - 1,
    1,
    'the focus ref is bound to exactly one input',
  );
  const renameToAt = source.indexOf('value={renameTo}');
  assert.ok(renameToAt > 0);
  const renameInput = source.slice(source.lastIndexOf('<input', renameToAt), source.indexOf('/>', renameToAt));
  assert.ok(
    renameInput.includes('ref={renameToRef}'),
    'the focus ref sits on the new-name input, not another field',
  );

  assert.equal((source.match(/disabled=\{locked\}/g) ?? []).length, 7,
    'the row rename button inherits the fieldset lock without its own disabled prop');
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'the inline rename adds no IPC funnel');
});

test('the weldment panel copy is bilingual, complete and adds no Help Center hint text', async () => {
  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
  const sources = await Promise.all([
    readModule('domains/mechanical/WeldmentPanel.tsx'),
    readModule('domains/mechanical/weldment.ts'),
    readModule('domains/mechanical/tray.ts'),
    readModule('domains/mechanical/ribbon.ts'),
  ]);
  const referenced = new Set<string>();
  for (const text of sources) {
    for (const match of text.matchAll(/weldment\.panel\.[a-z0-9_.]+/g)) referenced.add(match[0]);
  }
  referenced.add('weldment.item.tab');
  const catalogPanelKeys = Object.keys(en).filter(key => key.startsWith('weldment.panel.'));
  assert.deepEqual(
    [...catalogPanelKeys].sort(),
    [...referenced].filter(key => key.startsWith('weldment.panel.')).sort(),
    'every panel key is used and every used panel key exists',
  );
  for (const key of referenced) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `${key} en is empty`);
    assert.ok(zh[key].trim().length > 0, `${key} zh-CN is empty`);
    assert.notEqual(en[key], key);
    assert.notEqual(zh[key], key);
    assert.doesNotMatch(en[key], /[\u3400-\u9fff\uf900-\ufaff]/, `${key} en has CJK`);
  }
  assert.equal(en['weldment.item.tab'], 'Weldment');
  assert.equal(zh['weldment.item.tab'], '焊件');
  assert.equal(en['weldment.panel.title'], 'Weldment');
  assert.equal(zh['weldment.panel.title'], '焊件');
  assert.equal(en['weldment.item.tab.hint'], undefined, 'no hint text keeps the Help Center candidate-only');
  for (const section of ['member', 'endcap', 'gusset', 'weld', 'trim']) {
    assert.match(en[`weldment.panel.${section}.hint`], /Select/);
    assert.match(zh[`weldment.panel.${section}.hint`], /请先选择/);
  }
  assert.match(en['weldment.panel.profile.hint'], /lists the profiles defined/i);
  assert.match(en['weldment.panel.profile.hint'], /document status/i);
  assert.match(en['weldment.panel.profile.hint'], /Select, Rename and Delete/);
  assert.doesNotMatch(en['weldment.panel.profile.hint'], /does not list existing profiles/i);
  assert.match(zh['weldment.panel.profile.hint'], /列出本文档已定义的型材/);
  assert.match(zh['weldment.panel.profile.hint'], /选择、重命名、删除/);
  assert.doesNotMatch(zh['weldment.panel.profile.hint'], /不列出已有型材/);
  assert.equal(en['weldment.panel.profile.list_label'], 'Defined profiles');
  assert.equal(zh['weldment.panel.profile.list_label'], '已定义的型材');
  assert.equal(en['weldment.panel.profile.empty'], 'No profiles are defined yet.');
  assert.equal(zh['weldment.panel.profile.empty'], '还没有定义型材。');
  assert.equal(en['weldment.panel.profile.select'], 'Select');
  assert.equal(zh['weldment.panel.profile.select'], '选择');
  assert.equal(en['weldment.panel.profile.rename_row'], 'Rename');
  assert.equal(zh['weldment.panel.profile.rename_row'], '重命名');
  assert.match(en['weldment.panel.profile.select_hint'], /fills its name/i);
  assert.match(en['weldment.panel.profile.select_hint'], /Rename button/);
  assert.match(zh['weldment.panel.profile.select_hint'], /填入下方/);
  assert.match(zh['weldment.panel.profile.select_hint'], /行内“重命名”/);
  assert.equal(en['weldment.panel.profile.delete_row'], 'Delete');
  assert.equal(zh['weldment.panel.profile.delete_row'], '删除');
  assert.equal(en['weldment.panel.profile.delete_confirm'], 'Confirm delete');
  assert.equal(zh['weldment.panel.profile.delete_confirm'], '确认删除');
  assert.equal(en['weldment.panel.profile.delete_cancel'], 'Cancel');
  assert.equal(zh['weldment.panel.profile.delete_cancel'], '取消');
  assert.equal(en['weldment.panel.profile.summary.rect'], '{kind} {width}×{height}');
  assert.equal(zh['weldment.panel.profile.summary.rect'], '{kind} {width}×{height}');
  assert.equal(en['weldment.panel.profile.summary.tube'], '{kind} {size}×{size}×{wall}');
  assert.equal(zh['weldment.panel.profile.summary.tube'], '{kind} {size}×{size}×{wall}');
  assert.equal(en['weldment.panel.cutexport.heading'], 'Export cut list (CSV)');
  assert.equal(zh['weldment.panel.cutexport.heading'], '导出切割清单（CSV）');
  assert.equal(en['weldment.panel.cutexport.apply'], 'Export cut list');
  assert.equal(zh['weldment.panel.cutexport.apply'], '导出切割清单');
  assert.equal(en['weldment.panel.cutexport.path'], 'CSV destination');
  assert.equal(zh['weldment.panel.cutexport.path'], 'CSV 目标路径');
  assert.equal(en['weldment.panel.cutexport.placeholder'], '/tmp/cutlist.csv');
  assert.equal(zh['weldment.panel.cutexport.placeholder'], '/tmp/cutlist.csv');
  assert.match(en['weldment.panel.cutexport.invalid'], /ending in \.csv/);
  assert.match(zh['weldment.panel.cutexport.invalid'], /以 \.csv 结尾/);
  assert.match(en['weldment.panel.cutexport.hint'], /WELDCUTLISTEXPORT <path\.csv>/);
  assert.match(zh['weldment.panel.cutexport.hint'], /WELDCUTLISTEXPORT <路径\.csv>/);
});

test('the weldment panel files and touched contracts stay under the 1000-line ceiling', async () => {
  for (const file of [
    'domains/mechanical/weldment.ts',
    'domains/mechanical/WeldmentPanel.tsx',
    'domains/mechanical/mechanical-weldment-panel.css',
    'domains/mechanical/tray.ts',
    'domains/mechanical/ribbon.ts',
    'domains/ui/slots.ts',
    'domains/ui/tray-body.tsx',
    'domains/ui/registry.ts',
    'chrome/panel-actions.ts',
    'ribbon/actions.ts',
  ]) {
    const source = await readModule(file);
    assert.ok(physicalLines(source) <= 1000, `${file} has ${physicalLines(source)} lines`);
  }
  for (const file of [
    'mechanical-weldment-panel.test.ts', 'mechanical-help-center.test.ts',
    'mechanical-help-simplified.test.ts', 'mechanical-simplified-commandmanager.test.ts',
    'mechanical-domain.test.ts',
  ]) {
    const source = await readFile(new URL(`./${file}`, import.meta.url), 'utf8');
    assert.ok(physicalLines(source) <= 1000, `${file} has ${physicalLines(source)} lines`);
  }
});
