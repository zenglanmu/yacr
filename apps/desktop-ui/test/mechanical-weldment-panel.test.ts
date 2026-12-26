// The mechanical Weldment tray panel (round 103).
//
// Six already-typed host command families share one chrome-local tray panel:
// `STRUCTURALMEMBER <size>`, `ENDCAP <thickness>`, `GUSSET <height> <thickness>`,
// `WELDBEAD <leg> <length>`, `ENDTRIM <angle>` and
// `WELDPROFILE ADD|RENAME|DELETE`. The pure builders stay in `weldment.ts`; the
// panel owns the fields and sends the line on the one `cad_command` funnel.
// The host validates the document, the current selection and the numeric
// ranges, and its refusal is shown verbatim. The panel never lists existing
// profiles (no read channel) and never fabricates a model result.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  endCapCommand,
  endTrimCommand,
  gussetCommand,
  structuralMemberCommand,
  weldBeadCommand,
  weldProfileAddCommand,
  weldProfileDeleteCommand,
  weldProfileRenameCommand,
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

test('the panel invalid-key mapping names each builder family', () => {
  assert.equal(weldmentPanelInvalidKey('member'), 'weldment.panel.invalid.member');
  assert.equal(weldmentPanelInvalidKey('endCap'), 'weldment.panel.invalid.endcap');
  assert.equal(weldmentPanelInvalidKey('gusset'), 'weldment.panel.invalid.gusset');
  assert.equal(weldmentPanelInvalidKey('weldBead'), 'weldment.panel.invalid.weld');
  assert.equal(weldmentPanelInvalidKey('endTrim'), 'weldment.panel.invalid.trim');
  assert.equal(weldmentPanelInvalidKey('profileAdd'), 'weldment.panel.invalid.profile');
  assert.equal(weldmentPanelInvalidKey('profileName'), 'weldment.panel.invalid.profile_name');
});

test('the weldment tray panel is a real weldmentPanel body appended before the sketch-fillet and sketch-chamfer rows', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'assembly.weldment');
  assert.ok(panel, 'the weldment panel is in the mechanical tray');
  assert.equal(panel.kind, 'weldmentPanel');
  assert.equal(panel.titleKey, 'weldment.panel.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 3]?.id, 'assembly.weldment');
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
  ]) {
    assert.ok(source.includes(builderCall), `missing ${builderCall}`);
  }
  assert.equal((source.match(/weldmentPanelInvalidKey\(/g) ?? []).length, 8);
  for (const [commandVar, field] of [
    ['member', 'member'], ['cap', 'endCap'], ['gusset', 'gusset'], ['weld', 'weldBead'],
    ['trim', 'endTrim'], ['profileAdd', 'profileAdd'],
  ] as const) {
    assert.ok(source.includes(`run(${commandVar}, weldmentPanelInvalidKey('${field}'))`));
  }
  assert.equal((source.match(/weldmentPanelInvalidKey\('profileName'\)/g) ?? []).length, 2);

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
  ]) {
    assert.ok(
      source.includes(`const [${state}, ${setter}] = useState('');`),
      `${state} has no prefilled fabricated value`,
    );
  }
  assert.ok(source.includes("const [profileKind, setProfileKind] = useState<WeldProfileKind>('RECT');"));
  assert.ok(source.includes('const locked = !hasDocument || busy;'));
  assert.equal((source.match(/disabled=\{locked\}/g) ?? []).length, 6, 'six disabled sections');
  assert.match(source, /role="status">\{t\('weldment\.panel\.no_document'\)\}/);
});

test('the panel sections carry selection hints and switch the profile-size labels by kind', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  for (const section of ['member', 'endcap', 'gusset', 'weld', 'trim', 'profile']) {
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

test('the panel never lists fabricated profiles, never stores data and adds no fake result', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.equal(source.includes('<ul'), false, 'no profile list is rendered');
  assert.equal(source.includes('profiles.map'), false);
  assert.equal(source.includes('setProfiles'), false);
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
  assert.match(en['weldment.panel.profile.hint'], /does not list existing profiles/i);
  assert.match(en['weldment.panel.profile.hint'], /no read channel/i);
  assert.match(zh['weldment.panel.profile.hint'], /不列出已有型材/);
  assert.match(zh['weldment.panel.profile.hint'], /没有读取通道/);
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
