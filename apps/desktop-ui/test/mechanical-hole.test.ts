// The mechanical simple vertical Hole surface contract.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>]` (or `HOLE POINT ...` when the centre comes from
// the selected sketch point, or `HOLE FACE ...` when it comes from the selected
// planar face) is the already-typed host command. The builder
// only refuses inputs the grammar cannot carry (non-finite centre in the
// explicit form, non-positive diameter/depth, non-positive counterbore values,
// a non-positive countersink diameter or an angle outside (0, 180), and CBORE
// + CSINK together); the tray row and ribbon entry are chrome-local and open
// the panel, which owns the typed values and sends the line through the one
// `cad_command` funnel. This is the simple vertical hole slice, not a full
// Hole Wizard.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { holeCommand } from '../src/domains/mechanical/hole.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the hole line is the exact four-value typed form with depth or THROUGH and optional CBORE', () => {
  assert.equal(holeCommand(0, 0, 10, 5, false), 'HOLE 0 0 10 5');
  assert.equal(holeCommand('1.5', '-2', '3.5', '0.25', false), 'HOLE 1.5 -2 3.5 0.25');
  assert.equal(holeCommand(0, 0, 10, '', true), 'HOLE 0 0 10 THROUGH');
  assert.equal(holeCommand('0', '0', '4', 'ignored', true), 'HOLE 0 0 4 THROUGH');
  assert.equal(holeCommand(0, 0, 10, 5, false, null), 'HOLE 0 0 10 5');
  assert.equal(holeCommand(0, 0, 10, 5, false, undefined), 'HOLE 0 0 10 5');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }),
    'HOLE 0 0 10 5 CBORE 16 2',
  );
  assert.equal(
    holeCommand('1.5', '-2', '3.5', '0.25', false, { diameter: '6', depth: '0.1' }),
    'HOLE 1.5 -2 3.5 0.25 CBORE 6 0.1',
  );
  assert.equal(
    holeCommand(0, 0, 10, '', true, { diameter: 16, depth: 2 }),
    'HOLE 0 0 10 THROUGH CBORE 16 2',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 16, angle: 90 }),
    'HOLE 0 0 10 5 CSINK 16 90',
  );
  assert.equal(
    holeCommand('1.5', '-2', '3.5', '0.25', false, undefined, { diameter: '6', angle: '118.5' }),
    'HOLE 1.5 -2 3.5 0.25 CSINK 6 118.5',
  );
  assert.equal(
    holeCommand(0, 0, 10, '', true, null, { diameter: 16, angle: 90 }),
    'HOLE 0 0 10 THROUGH CSINK 16 90',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, { diameter: 20, angle: 90 }),
    null,
    'CBORE and CSINK are mutually exclusive',
  );
});

test('the hole builder refuses non-finite input and non-positive sizes', () => {
  for (const [x, y, diameter, depth, through] of [
    [NaN, 0, 10, 5, false],
    [0, Infinity, 10, 5, false],
    ['x', 0, 10, 5, false],
    [0, '', 10, 5, false],
    [0, 0, 0, 5, false],
    [0, 0, -1, 5, false],
    [0, 0, 'x', 5, false],
    [0, 0, NaN, 5, false],
    [0, 0, 10, 0, false],
    [0, 0, 10, -2, false],
    [0, 0, 10, '', false],
    [0, 0, 10, 'x', false],
    [0, 0, 10, NaN, false],
  ]) {
    assert.equal(
      holeCommand(x, y, diameter, depth, through),
      null,
      `${String(x)},${String(y)} d=${String(diameter)} z=${String(depth)} through=${String(through)}`,
    );
  }
});

test('the hole builder refuses non-finite and non-positive counterbore values', () => {
  for (const counterbore of [
    { diameter: 0, depth: 2 },
    { diameter: -1, depth: 2 },
    { diameter: NaN, depth: 2 },
    { diameter: Infinity, depth: 2 },
    { diameter: '', depth: 2 },
    { diameter: 'x', depth: 2 },
    { diameter: 16, depth: 0 },
    { diameter: 16, depth: -2 },
    { diameter: 16, depth: NaN },
    { diameter: 16, depth: Infinity },
    { diameter: 16, depth: '' },
    { diameter: 16, depth: 'x' },
  ]) {
    assert.equal(
      holeCommand(0, 0, 10, 5, false, counterbore),
      null,
      `${String(counterbore.diameter)},${String(counterbore.depth)}`,
    );
  }
});

test('the hole builder refuses non-positive countersink values and angles outside (0, 180)', () => {
  for (const countersink of [
    { diameter: 0, angle: 90 },
    { diameter: -1, angle: 90 },
    { diameter: NaN, angle: 90 },
    { diameter: Infinity, angle: 90 },
    { diameter: '', angle: 90 },
    { diameter: 'x', angle: 90 },
    { diameter: 16, angle: 0 },
    { diameter: 16, angle: -10 },
    { diameter: 16, angle: 180 },
    { diameter: 16, angle: 200 },
    { diameter: 16, angle: NaN },
    { diameter: 16, angle: Infinity },
    { diameter: 16, angle: '' },
    { diameter: 16, angle: 'x' },
  ]) {
    assert.equal(
      holeCommand(0, 0, 10, 5, false, null, countersink),
      null,
      `${String(countersink.diameter)},${String(countersink.angle)}`,
    );
  }
});

test('the hole builder appends an optional THREAD nominal after the base options', () => {
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, false, false, 12),
    'HOLE 0 0 10 5 THREAD 12',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, false, false, ''),
    'HOLE 0 0 10 5',
    'an empty thread input writes no THREAD',
  );
  assert.equal(holeCommand(0, 0, 10, 5, false, null, null, false, false, null), 'HOLE 0 0 10 5');
  assert.equal(holeCommand(0, 0, 10, 5, false, null, null, false, false, undefined), 'HOLE 0 0 10 5');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, false, false, 12),
    'HOLE 0 0 10 5 CBORE 16 2 THREAD 12',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 16, angle: 90 }, false, false, 12),
    'HOLE 0 0 10 5 CSINK 16 90 THREAD 12',
  );
  assert.equal(
    holeCommand(0, 0, 8, '', true, null, null, true, false, 10),
    'HOLE POINT 8 THROUGH THREAD 10',
  );
  assert.equal(
    holeCommand(0, 0, 8, 6, false, { diameter: 14, depth: 2 }, null, true, false, 10),
    'HOLE POINT 8 6 CBORE 14 2 THREAD 10',
  );
  assert.equal(
    holeCommand(0, 0, 8, 6, false, null, { diameter: 14, angle: 90 }, false, true, 10),
    'HOLE FACE 8 6 CSINK 14 90 THREAD 10',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 8),
    null,
    'a nominal equal to the main hole diameter is refused',
  );
  for (const bad of [0, -1, 8, 5, NaN, Infinity, 'x']) {
    assert.equal(
      holeCommand(0, 0, 8, 5, false, null, null, false, false, bad),
      null,
      `thread ${String(bad)}`,
    );
  }
});

test('the hole builder uses the selected sketch point form without reading x/y', () => {
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, true),
    'HOLE POINT 10 5',
  );
  assert.equal(
    holeCommand('x', 'y', 8, '6', false, null, null, true),
    'HOLE POINT 8 6',
    'invalid X/Y must not block a point-mode command',
  );
  assert.equal(
    holeCommand(NaN, Infinity, 8, '', true, null, null, true),
    'HOLE POINT 8 THROUGH',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, true),
    'HOLE POINT 10 5 CBORE 16 2',
  );
  assert.equal(
    holeCommand('bad', 'bad', 10, '', true, null, { diameter: 14, angle: 90 }, true),
    'HOLE POINT 10 THROUGH CSINK 14 90',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, { diameter: 20, angle: 90 }, true),
    null,
    'CBORE and CSINK stay mutually exclusive in point mode',
  );
  assert.equal(holeCommand(0, 0, 0, 5, false, null, null, true), null, 'diameter is still checked');
  assert.equal(holeCommand(0, 0, 10, 0, false, null, null, true), null, 'depth is still checked');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 0, depth: 2 }, null, true),
    null,
    'counterbore values are still checked',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 14, angle: 180 }, true),
    null,
    'countersink values are still checked',
  );
});

test('the hole builder uses the selected face normal form and keeps CBORE/CSINK', () => {
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, false, true),
    'HOLE FACE 10 5',
  );
  assert.equal(
    holeCommand('x', 'y', 8, '6', false, null, null, false, true),
    'HOLE FACE 8 6',
    'invalid X/Y must not block a face-mode command',
  );
  assert.equal(
    holeCommand(NaN, Infinity, 8, '', true, null, null, false, true),
    'HOLE FACE 8 THROUGH',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, false, true),
    'HOLE FACE 10 5 CBORE 16 2',
    'CBORE is appended in face mode',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 14, angle: 90 }, false, true),
    'HOLE FACE 10 5 CSINK 14 90',
    'CSINK is appended in face mode',
  );
  assert.equal(
    holeCommand('bad', 'bad', 10, '', true, null, { diameter: 14, angle: 90 }, false, true),
    'HOLE FACE 10 THROUGH CSINK 14 90',
    'invalid X/Y must not block a face-mode THROUGH CSINK',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, { diameter: 20, angle: 90 }, false, true),
    null,
    'CBORE and CSINK stay mutually exclusive in face mode',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 0, depth: 2 }, null, false, true),
    null,
    'counterbore values are checked in face mode',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 14, angle: 180 }, false, true),
    null,
    'countersink values are checked in face mode',
  );
  assert.equal(holeCommand(0, 0, 0, 5, false, null, null, false, true), null, 'diameter is still checked');
  assert.equal(holeCommand(0, 0, 10, 0, false, null, null, false, true), null, 'depth is still checked');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, true, true),
    'HOLE POINT 10 5',
    'the point form wins when both flags are set',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, true, true),
    'HOLE POINT 10 5 CBORE 16 2',
    'the point form keeps its CBORE path',
  );
});

test('the hole tray panel is a real hole body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'feature.hole');
  assert.ok(panel, 'the hole panel is in the mechanical tray');
  assert.equal(panel.kind, 'hole');
  assert.equal(panel.titleKey, 'mechanical.panel.hole');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the hole ribbon row opens the tray panel through the shell action', () => {
  const item = items.find(entry => entry.id === 'mechanical.hole');
  assert.ok(item, 'the Hole row exists');
  assert.equal(item.action, SHELL_ACTIONS.hole);
  assert.equal(item.labelKey, 'draw.kind.hole');
  assert.equal(item.icon, 'circle');
  assert.equal(item.hintKey, 'draw.kind.hole.hint');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
});

test('the tray, action table and body dispatcher register the hole panel', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /hole: \(\) => focusTrayPanel\('feature\.hole'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'hole': return <HolePanel \/>;/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'sketchSlot', 'hole', 'extrudeCut', 'transform3d'/);
});

test('the panel builds the typed line through holeCommand and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(
    source,
    /const command = holeCommand\(\s*x, y, diameter, depth, through,\s*counterbore\s*\?\s*\{ diameter: counterboreDiameter, depth: counterboreDepth \}\s*:\s*null,\s*countersink\s*\?\s*\{ diameter: countersinkDiameter, angle: countersinkAngle \}\s*:\s*null,\s*useSelectedPoint,\s*useSelectedFace,\s*thread,\s*\);/,
    'the panel passes each optional feature pair when ticked in every mode',
  );
  assert.match(
    source,
    /const baseCommand = holeCommand\(\s*x, y, diameter, depth, through, null, null, useSelectedPoint, useSelectedFace,\s*\);/,
  );
  assert.match(source, /const \[useSelectedPoint, setUseSelectedPoint\] = useState\(false\);/, 'point mode is off by default');
  assert.match(source, /const \[useSelectedFace, setUseSelectedFace\] = useState\(false\);/, 'face mode is off by default');
  assert.match(source, /t\('hole\.use_point'\)/, 'the point-mode checkbox label is translated');
  assert.match(source, /t\('hole\.point_hint'\)/, 'the point-mode selection hint is translated');
  assert.match(source, /t\('hole\.use_face'\)/, 'the face-mode checkbox label is translated');
  assert.match(source, /t\('hole\.face_hint'\)/, 'the face-mode selection hint is translated');
  assert.match(source, /if \(checked\) setUseSelectedFace\(false\);/, 'ticking the point mode clears the face mode');
  assert.match(source, /setUseSelectedPoint\(false\);/, 'ticking the face mode clears the point mode');
  assert.equal(
    (source.match(/disabled=\{useSelectedFace\}/g) ?? []).length,
    0,
    'the CBORE and CSINK checkboxes stay enabled in face mode',
  );
  assert.match(
    source,
    /disabled=\{useSelectedPoint \|\| useSelectedFace \? key === 'x' \|\| key === 'y' : false\}/,
    'X/Y are disabled while the selected sketch point or face supplies the centre',
  );
  assert.match(source, /const \[counterbore, setCounterbore\] = useState\(false\);/, 'counterbore is off by default');
  assert.match(source, /const \[counterboreDiameter, setCounterboreDiameter\] = useState\(''\);/, 'no fabricated counterbore diameter');
  assert.match(source, /const \[counterboreDepth, setCounterboreDepth\] = useState\(''\);/, 'no fabricated counterbore depth');
  assert.match(source, /const \[countersink, setCountersink\] = useState\(false\);/, 'countersink is off by default');
  assert.match(source, /const \[countersinkDiameter, setCountersinkDiameter\] = useState\(''\);/, 'no fabricated countersink diameter');
  assert.match(source, /const \[countersinkAngle, setCountersinkAngle\] = useState\(''\);/, 'no fabricated countersink angle');
  assert.match(source, /const \[thread, setThread\] = useState\(''\);/, 'no thread by default');
  assert.match(source, /const \[standardThread, setStandardThread\] = useState\(''\);/, 'custom thread by default');
  assert.match(source, /t\('hole\.thread_label'\)/, 'the thread nominal label is translated');
  assert.match(source, /t\('hole\.standard_thread_label'\)/, 'the standard thread label is translated');
  assert.match(source, /t\('hole\.standard_thread_custom'\)/, 'the custom option is translated');
  assert.match(source, /<select/, 'the standard thread selector is a select');
  assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the five optgroups come from the 76-name group table');
  assert.doesNotMatch(source, /METRIC_THREADS/, 'the panel uses the combined metric and inch table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
  assert.match(source, /setStandardThread\(value\);/, 'the selector writes its own state');
  assert.match(source, /setThread\(standard\.name\);/, 'choosing a standard fills the thread field');
  assert.match(source, /setDiameter\(String\(standard\.tapDrill\)\);/, 'choosing a standard fills the tap-drill diameter');
  assert.match(source, /if \(value === ''\) \{\s*setThread\(''\);/, 'clearing the selector clears the thread field');
  assert.match(source, /threadStandard\(thread\) !== null/, 'a standard-name failure picks the standard invalid hint');
  assert.match(source, /'hole\.thread_standard_invalid'/, 'the standard thread invalid hint is local');
  assert.match(source, /type="text"/, 'the thread field accepts a standard designation as well as a number');
  assert.match(source, /value=\{thread\}/, 'the thread input is bound to its state');
  assert.match(source, /onChange=\{event => setThread\(event\.currentTarget\.value\)\}/, 'the thread input writes its state');
  assert.match(source, /disabled=\{!counterbore\}/, 'the counterbore inputs are enabled only when ticked');
  assert.match(source, /disabled=\{!countersink\}/, 'the countersink inputs are enabled only when ticked');
  assert.match(source, /if \(checked\) setCountersink\(false\);/, 'ticking CBORE clears CSINK');
  assert.match(source, /if \(checked\) setCounterbore\(false\);/, 'ticking CSINK clears CBORE');
  assert.match(source, /t\('hole\.counterbore'\)/);
  assert.match(source, /t\('hole\.counterbore_diameter'\)/);
  assert.match(source, /t\('hole\.counterbore_depth'\)/);
  assert.match(source, /t\('hole\.countersink'\)/);
  assert.match(source, /t\('hole\.countersink_diameter'\)/);
  assert.match(source, /t\('hole\.countersink_angle'\)/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command IPC');
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /\.accepted !== true/);
  assert.match(source, /throw new Error\(refusalText\(answer, command\)\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /'hole\.invalid'/, 'the base unusable input hint is refused locally');
  assert.match(source, /'hole\.invalid\.cbore'/, 'the counterbore unusable input hint is local');
  assert.match(source, /'hole\.invalid\.csink'/, 'the countersink unusable input hint is local');
  assert.match(
    source,
    /const invalidKey = baseCommand === null\s*\? 'hole\.invalid'\s*: counterbore\s*\? 'hole\.invalid\.cbore'\s*: countersink\s*\? 'hole\.invalid\.csink'\s*: thread\.trim\(\) !== ''\s*\? threadStandard\(thread\) !== null\s*\? 'hole\.thread_standard_invalid'\s*: 'hole\.thread_invalid'\s*: 'hole\.invalid';/,
  );
  assert.match(source, /t\(invalidKey\)/);
  assert.match(source, /disabled=\{blank \|\| busy\}/, 'the submit is gated on local validity');
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, /<style/);
  assert.doesNotMatch(source, /\.css['"]/, 'no new CSS scoping is introduced');
  assert.match(source, /className="drawing-fields"/, 'the panel reuses the shared drawing fields');
});

test('HOLE belongs to the mechanical application domain', () => {
  assert.deepEqual([...commandOwnerDomains('HOLE')], ['mechanical']);
  assert.equal(commandAllowedInDomain('HOLE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('HOLE', 'bim'), false);
  assert.equal(commandAllowedInDomain('HOLE', 'concept'), false);
  assert.equal(commandAllowedInDomain('HOLE', 'cad2d'), false);
});

test('the HOLE keys exist in both i18n catalogs and the key sets stay equal', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  const keys = [
    'draw.kind.hole',
    'draw.kind.hole.hint',
    'mechanical.panel.hole',
    'hole.hint',
    'hole.x',
    'hole.y',
    'hole.use_point',
    'hole.point_hint',
    'hole.use_face',
    'hole.face_hint',
    'hole.diameter',
    'hole.depth',
    'hole.through',
    'hole.counterbore',
    'hole.counterbore_diameter',
    'hole.counterbore_depth',
    'hole.countersink',
    'hole.countersink_diameter',
    'hole.countersink_angle',
    'hole.thread_label',
    'hole.thread_invalid',
    'hole.standard_thread_label',
    'hole.standard_thread_custom',
    'hole.thread_standard_invalid',
    'hole.invalid',
    'hole.invalid.cbore',
    'hole.invalid.csink',
    'hole.apply',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
  assert.match(en['hole.face_hint'], /CBORE/, 'the English face hint mentions CBORE');
  assert.match(en['hole.face_hint'], /CSINK/, 'the English face hint mentions CSINK');
  assert.match(zh['hole.face_hint'], /CBORE/, 'the Chinese face hint mentions CBORE');
  assert.match(zh['hole.face_hint'], /CSINK/, 'the Chinese face hint mentions CSINK');
  assert.match(en['hole.hint'], /THREAD/, 'the English hint mentions THREAD');
  assert.match(zh['hole.hint'], /THREAD/, 'the Chinese hint mentions THREAD');
  assert.match(en['hole.face_hint'], /THREAD/, 'the English face hint mentions THREAD');
  assert.match(zh['hole.face_hint'], /THREAD/, 'the Chinese face hint mentions THREAD');
  assert.match(en['hole.hint'], /M20/, 'the English hint lists the standard threads');
  assert.match(zh['hole.hint'], /M20/, 'the Chinese hint lists the standard threads');
  assert.match(en['hole.hint'], /custom metric/, 'the English hint mentions a custom metric thread');
  assert.match(zh['hole.hint'], /自定义公制/, 'the Chinese hint mentions a custom metric thread');
  assert.match(en['hole.hint'], /M8x1/, 'the English hint lists the fine threads');
  assert.match(zh['hole.hint'], /M8x1/, 'the Chinese hint lists the fine threads');
  assert.match(en['hole.hint'], /M20x1\.5/, 'the English hint ends with the largest fine thread');
  assert.match(zh['hole.hint'], /M20x1\.5/, 'the Chinese hint ends with the largest fine thread');
  assert.match(en['hole.hint'], /M3x0\.35/, 'the English hint lists the new small fine thread');
  assert.match(zh['hole.hint'], /M3x0\.35/, 'the Chinese hint lists the new small fine thread');
  assert.match(en['hole.hint'], /M14x1\.5/, 'the English hint lists the new M14 fine thread');
  assert.match(zh['hole.hint'], /M14x1\.5/, 'the Chinese hint lists the new M14 fine thread');
  assert.match(en['hole.hint'], /M18x1\.5/, 'the English hint lists the new M18 fine thread');
  assert.match(zh['hole.hint'], /M18x1\.5/, 'the Chinese hint lists the new M18 fine thread');
  assert.match(en['hole.hint'], /1\/4-20/, 'the English hint lists the unified inch threads');
  assert.match(zh['hole.hint'], /1\/4-20/, 'the Chinese hint lists the unified inch threads');
  assert.match(en['hole.hint'], /5\/8-11/, 'the English hint ends with the largest inch thread');
  assert.match(zh['hole.hint'], /5\/8-11/, 'the Chinese hint ends with the largest inch thread');
  assert.match(en['hole.hint'], /M36x3/, 'the English hint lists the new largest metric thread');
  assert.match(zh['hole.hint'], /M36x3/, 'the Chinese hint lists the new largest metric thread');
  assert.match(en['hole.hint'], /1-1\/4-12/, 'the English hint lists the new largest inch thread');
  assert.match(zh['hole.hint'], /1-1\/4-12/, 'the Chinese hint lists the new largest inch thread');
  assert.ok(
    en['hole.hint'].includes(
      'M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, '
      + 'M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5, M24, M24x2, M30, '
      + 'M30x2, M36, M36x3; unified inch UNC/UNF #4-40, #6-32, #8-32, #10-24, #10-32, '
      + '1/4-20, 1/4-28, 5/16-18, 5/16-24, '
      + '3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, 3/4-16, 7/8-9, '
      + '7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12',
    ),
    'the English hint lists the metric and inch standards in table order',
  );
  assert.ok(
    zh['hole.hint'].includes(
      'M3、M3x0.35、M4、M4x0.5、M5、M5x0.5、M6、M6x0.75、M8、M8x1、M10、M10x1.25、'
      + 'M12、M12x1.25、M14x1.5、M16、M16x1.5、M18x1.5、M20、M20x1.5、M24、M24x2、M30、'
      + 'M30x2、M36、M36x3；统一英制 UNC/UNF #4-40、#6-32、#8-32、#10-24、#10-32、'
      + '1/4-20、1/4-28、5/16-18、5/16-24、'
      + '3/8-16、3/8-24、7/16-14、1/2-13、1/2-20、5/8-11、3/4-10、3/4-16、7/8-9、'
      + '7/8-14、1-8、1-12、1-1/4-7、1-1/4-12',
    ),
    'the Chinese hint lists the metric and inch standards in table order',
  );
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});

test('the new hole files stay under the 1000-line code ceiling', async () => {
  for (const [label, text] of [
    ['hole.ts', await readModule('domains/mechanical/hole.ts')],
    ['HolePanel.tsx', await readModule('domains/mechanical/HolePanel.tsx')],
    ['app_hole.rs', await readFile(new URL('../../../crates/cad-app/src/app_hole.rs', import.meta.url), 'utf8')],
    ['hole.rs', await readFile(new URL('../../../crates/cad-app/src/tests/drawing/hole.rs', import.meta.url), 'utf8')],
  ] as const) {
    assert.ok(physicalLines(text) <= 1000, `${label} is ${physicalLines(text)} lines`);
  }
});
