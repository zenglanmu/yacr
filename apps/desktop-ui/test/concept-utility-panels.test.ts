// Instructor plus the utility tray panels (Match Photo, Overlays, Make 2D):
// the pure active-tool projection, the real content sources (never invented),
// the preserved capability reads/refusals, the measured stylesheet values and
// the bilingual copy. Node tests have no DOM, so component assertions are
// structural scans of the source text.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  INSTRUCTOR_DEFAULT_ICON,
  INSTRUCTOR_TOOL_ICONS,
  instructorHelpCommand,
  instructorToolIcon,
  instructorToolModel,
} from '../src/domains/concept/instructor-panel.ts';
import { toolStepPromptKey } from '../src/cad/cad.ts';
import { CONCEPT_COMMAND_TOOL_KEYS } from '../src/domains/concept/toolbar.ts';
import { conceptHelpEntryForCommand } from '../src/domains/concept/help.ts';
import { createTranslator } from '../src/i18n.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'en');
const hasKey = key => Object.prototype.hasOwnProperty.call(en, key);

const FIXTURE = new URL('./fixtures/sketchup-2026-utility-panels.json', import.meta.url);

test('the Instructor helper reports idle when no usable tool is active', () => {
  assert.deepEqual(instructorToolModel(null, hasKey), { kind: 'idle' });
  assert.deepEqual(instructorToolModel(undefined, hasKey), { kind: 'idle' });
  assert.deepEqual(instructorToolModel({ key: '', points: 0, ready: false }, hasKey), { kind: 'idle' });
  assert.deepEqual(instructorToolModel({ key: '   ', points: 0, ready: false }, hasKey), { kind: 'idle' });
});

test('the Instructor helper maps the real tool name and shared step prompt', () => {
  const line = instructorToolModel({ key: 'draw.line', points: 0, ready: false }, hasKey);
  assert.deepEqual(line, {
    kind: 'active',
    nameKey: 'tool.draw.line',
    stepKey: 'tool.prompt.line.first',
    hintKey: 'concept.status.hint.line',
    icon: 'line',
  });
  assert.equal(t(line.nameKey), en['tool.draw.line']);
  assert.equal(t(line.stepKey), en['tool.prompt.line.first']);

  const next = instructorToolModel({ key: 'draw.line', points: 1, ready: false }, hasKey);
  assert.equal(next.stepKey, 'tool.prompt.line.next');
  const ready = instructorToolModel({ key: 'draw.line', points: 2, ready: true }, hasKey);
  assert.equal(ready.stepKey, 'tool.prompt.line.ready');

  const circle = instructorToolModel({ key: 'draw.circle', points: 1, ready: false }, hasKey);
  assert.equal(circle.nameKey, 'tool.draw.circle');
  assert.equal(circle.stepKey, 'tool.prompt.circle.radius');
  assert.equal(circle.icon, 'circle');

  const rect = instructorToolModel({ key: 'draw.rectang', points: 0, ready: false }, hasKey);
  assert.equal(rect.nameKey, 'tool.draw.rectang');
  assert.equal(rect.stepKey, 'tool.prompt.rectang.first');
  assert.equal(rect.hintKey, 'concept.status.hint.rectangle');
  assert.equal(rect.icon, 'rectang');

  const pushPull = instructorToolModel({ key: 'draw.presspull', points: 0, ready: false }, hasKey);
  assert.equal(pushPull.stepKey, 'tool.prompt.presspull.pick_face');
  assert.equal(pushPull.icon, 'pushPull');

  // The helper never derives a step of its own: it matches the shared resolver.
  for (const tool of [
    { key: 'draw.line', points: 0, ready: false },
    { key: 'draw.line', points: 3, ready: true },
    { key: 'draw.arc', points: 1, ready: false },
    { key: 'draw.rectang', points: 1, ready: false },
  ]) {
    assert.equal(instructorToolModel(tool, hasKey).stepKey, toolStepPromptKey(tool));
  }
});

test('the Instructor helper keeps a real hint when the catalog has no tool name', () => {
  // FREEHAND's hint sentence exists while its tool label does not; the panel
  // must not invent a name for it.
  const model = instructorToolModel({ key: 'draw.freehand', points: 0, ready: false }, hasKey);
  assert.equal(model.kind, 'active');
  assert.equal(model.nameKey, null);
  assert.equal(model.stepKey, null);
  assert.equal(model.hintKey, 'concept.status.hint.freehand');
  assert.equal(model.icon, 'spline');
  assert.equal(hasKey('tool.draw.freehand'), false);
  assert.equal(typeof t(model.hintKey), 'string');
});

test('a tool with no catalog name, step or hint renders the honest empty state', () => {
  const model = instructorToolModel({ key: 'draw.not_a_tool', points: 0, ready: false }, hasKey);
  assert.deepEqual(model, { kind: 'empty' });
});

test('the Instructor helper links only active tools with a real Help Center row', () => {
  for (const tool of [
    null,
    undefined,
    { key: '', points: 0, ready: false },
    { key: '   ', points: 0, ready: false },
    { key: 'draw.not_a_tool', points: 0, ready: false },
    { key: 'draw.copy', points: 0, ready: false },
    { key: 'select', points: 0, ready: false },
  ]) {
    assert.equal(instructorHelpCommand(tool), null);
  }

  assert.equal(instructorHelpCommand({ key: 'draw.line', points: 0, ready: false }), 'LINE');
  assert.equal(instructorHelpCommand({ key: ' DRAW.LINE ', points: 0, ready: false }), 'LINE');
  assert.equal(instructorHelpCommand({ key: 'draw.freehand', points: 0, ready: false }), 'SKETCH');
  assert.equal(
    instructorHelpCommand({ key: 'draw.positioncamera', points: 0, ready: false }),
    'CAMERA',
  );
  assert.equal(instructorHelpCommand({ key: 'measure.distance', points: 0, ready: false }), 'DIST');

  for (const [command, toolKey] of Object.entries(CONCEPT_COMMAND_TOOL_KEYS)) {
    const entry = conceptHelpEntryForCommand(command);
    assert.ok(entry, `${command} has a real Help Center row`);
    assert.equal(
      instructorHelpCommand({ key: toolKey, points: 0, ready: false }),
      entry.command,
      `${toolKey} links ${command}`,
    );
  }
});

test('every mapped glyph is a real name in the shared icon set', async () => {
  const iconsSource = await readModule('icons.tsx');
  const map = iconsSource.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map);
  const iconNames = new Set(
    [...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]),
  );
  assert.ok(iconNames.has(INSTRUCTOR_DEFAULT_ICON));
  for (const [toolKey, icon] of Object.entries(INSTRUCTOR_TOOL_ICONS)) {
    assert.ok(iconNames.has(icon), `${toolKey} -> ${icon}`);
  }
  assert.equal(instructorToolIcon('draw.line'), 'line');
  assert.equal(instructorToolIcon(' DRAW.LINE '), 'line');
  assert.equal(instructorToolIcon('draw.unknown'), INSTRUCTOR_DEFAULT_ICON);
  assert.equal(instructorToolIcon(null), INSTRUCTOR_DEFAULT_ICON);
});

test('the Instructor panel reads the host tool and links only a real help row', async () => {
  const source = await readModule('domains/concept/InstructorPanel.tsx');
  assert.match(source, /import '\.\/concept-utility-panels\.css';/);
  assert.ok(source.includes("import { openConceptHelpDialog } from './help-dialog.ts';"));
  assert.ok(source.includes(
    "import { instructorHelpCommand, instructorToolModel } from './instructor-panel.ts';",
  ));
  assert.match(source, /shell\.status\?\.documentLabel/);
  assert.match(source, /shell\.status\?\.tool/);
  assert.match(source, /instructorToolModel\(tool, key => t\(key\) !== key\)/);
  assert.ok(source.includes('const helpCommand = instructorHelpCommand(tool);'));
  assert.match(source, /t\('concept\.instructor\.idle'\)/);
  assert.match(source, /t\('concept\.instructor\.unknown'\)/);
  assert.match(source, /t\('concept\.panels\.no_document'\)/);
  assert.match(source, /t\('concept\.instructor\.operation'\)/);
  assert.match(source, /t\('concept\.instructor\.next_step'\)/);
  assert.match(source, /t\('concept\.instructor\.media_unavailable'\)/);
  assert.match(source, /t\('tool\.prompt\.confirm'\)/);
  assert.match(source, /t\('tool\.prompt\.cancel'\)/);
  // Step navigation stays disabled; learn-more is enabled only by a real row.
  assert.match(source, /title=\{t\('concept\.instructor\.nav_unavailable'\)\}/);
  assert.ok(source.includes('disabled={helpCommand === null}'));
  assert.ok(source.includes(
    "title={helpCommand === null ? t('concept.instructor.learn_more_unavailable') : undefined}",
  ));
  assert.ok(source.includes("aria-haspopup={helpCommand === null ? undefined : 'dialog'}"));
  assert.ok(source.includes(
    'onClick={helpCommand === null ? undefined : () => openConceptHelpDialog(helpCommand)}',
  ));
  assert.ok((source.match(/\bdisabled\b/g) ?? []).length >= 3);
  assert.equal((source.match(/onClick=/g) ?? []).length, 1, 'only learn-more is clickable');
  const nav = source.slice(
    source.indexOf('concept-utility__nav'),
    source.indexOf('concept-utility__link'),
  );
  assert.doesNotMatch(nav, /onClick=/);
  // No fake media, link, command or direct host call.
  assert.doesNotMatch(source, /<video|<iframe|<img|https?:\/\//);
  assert.doesNotMatch(source, /invoke\(|cad_command|runCommand\(|runAction\(|href=/);

  const bodies = await readModule('domains/ui/tray-bodies.tsx');
  assert.match(bodies, /import \{ InstructorPanel \} from '\.\.\/concept\/InstructorPanel\.tsx';/);
  assert.match(bodies, /export function InstructorBody\(\) \{\n  return <InstructorPanel \/>;\n\}/);
  assert.doesNotMatch(bodies, /toolStepPromptKey|toolLabelKey/);
});

test('Match Photo keeps its host read, modeled:false reason, refusal and error copy', async () => {
  const source = await readModule('domains/ui/tray-panels.tsx');
  assert.match(source, /import '\.\.\/concept\/concept-utility-panels\.css';/);
  const matchPhoto = source.slice(
    source.indexOf('export function MatchPhotoBody'),
    source.indexOf('export function OverlaysBody'),
  );
  assert.match(matchPhoto, /readMatchPhoto\(invoke\)/);
  assert.match(matchPhoto, /shell\.runCommand\('MATCHPHOTO'\)/);
  assert.match(matchPhoto, /documentLabel === null/);
  assert.match(matchPhoto, /t\('concept\.panels\.no_document'\)/);
  assert.match(matchPhoto, /state\.answer !== null && !state\.answer\.modeled/);
  // The host's reason is shown verbatim in the status role.
  assert.match(matchPhoto, /role="status">\s*\{status\.reason !== '' \? status\.reason : t\('concept\.match_photo\.hint'\)\}/);
  assert.match(matchPhoto, /role="alert">\s*\{t\('concept\.match_photo\.error', \{ reason: state\.reason \}\)\}/);
  assert.match(matchPhoto, /concept-utility__alert/);
  assert.match(matchPhoto, /concept-utility__status/);
  assert.match(matchPhoto, /t\('concept\.panels\.loading'\)/);
  // No fake photo list.
  assert.doesNotMatch(matchPhoto, /<img|<ul|photoList|photos\.map/);
});

test('Overlays keeps the real channel rows read-only and its refusal action', async () => {
  const source = await readModule('domains/ui/tray-panels.tsx');
  const overlays = source.slice(
    source.indexOf('export function OverlaysBody'),
    source.indexOf('export { MaterialsBody }'),
  );
  assert.match(overlays, /readOverlays\(invoke\)/);
  assert.match(overlays, /shell\.runCommand\('OVERLAYS'\)/);
  assert.match(overlays, /documentLabel === null/);
  assert.match(overlays, /t\('concept\.panels\.no_document'\)/);
  assert.match(overlays, /const rows = state\.answer\?\.rows \?\? \[\];/);
  assert.match(overlays, /rows\.map\(row =>/);
  assert.match(overlays, /t\(`concept\.overlays\.row\.\$\{row\.key\}`\)/);
  assert.match(overlays, /t\(row\.active \? 'concept\.overlays\.on' : 'concept\.overlays\.off'\)/);
  assert.match(overlays, /t\('concept\.overlays\.empty'\)/);
  // Read-only rows: no fake channel switches or editable inputs.
  assert.doesNotMatch(overlays, /<input|role="switch"|checkbox|onChange=|onClick=\{\(\) => set/);
  assert.doesNotMatch(overlays, /concept\.overlays\.row\.[a-zA-Z]+'/);
});

test('Make 2D keeps its real command build and only adds the shared container', async () => {
  const source = await readModule('domains/concept/Make2dPanel.tsx');
  assert.match(source, /import '\.\/concept-utility-panels\.css';/);
  assert.match(source, /make2dCommand\(\{ direction, cut, hidden \}\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /shell\.canCommand\('MAKE2D'\)/);
  assert.match(source, /documentLabel === null/);
  assert.match(source, /t\('concept\.panels\.no_document'\)/);
  assert.match(source, /disabled=\{!available\}/);
  assert.match(source, /title=\{available \? undefined : t\('concept\.make2d\.unavailable'\)\}/);
  assert.match(source, /make2dProgressView\(shell\.status\?\.make2dProgress, t\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /role="status"/);
  assert.match(source, /t\('concept\.make2d\.settings'\)/);
  assert.match(source, /MAKE2D_DIRECTIONS\.map\(/);
  assert.doesNotMatch(source, /invoke\(|cad_command|accepted !== true/);
  assert.doesNotMatch(source, /concept\.make2d\.(complete|completed|done|finished|success|succeeded)/);
});

test('the utility panel stylesheet carries the fixture metrics and no copied assets', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readModule('domains/concept/concept-utility-panels.css');
  const rules = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(rules, /url\(|data:image|SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027/i);

  assert.match(css, /\.concept-utility \{/);
  assert.ok(css.includes(`gap: ${fixture.panel.gap}px;`));
  assert.ok(css.includes(`font-size: ${fixture.panel.fontSize}px;`));
  assert.ok(css.includes(`color: ${fixture.panel.text};`));
  assert.ok(css.includes(`color: ${fixture.panel.muted};`));
  assert.ok(css.includes(`color: ${fixture.panel.accent};`));
  assert.match(css, /\.concept-utility__header \{/);
  assert.ok(css.includes(`width: ${fixture.header.iconSize}px;`));
  assert.ok(css.includes(`height: ${fixture.header.iconSize}px;`));
  assert.ok(css.includes(`font-size: ${fixture.header.titleFontSize}px;`));
  assert.ok(css.includes(`padding-bottom: ${fixture.header.paddingBottom}px;`));
  assert.ok(css.includes(`border-bottom-color: ${fixture.header.border};`));
  assert.match(css, /\.concept-utility__step-badge \{/);
  assert.ok(css.includes(`background: ${fixture.step.badgeBackground};`));
  assert.ok(css.includes(`color: ${fixture.step.badgeText};`));
  assert.ok(css.includes(`line-height: ${fixture.step.lineHeight};`));
  assert.match(css, /\.concept-utility__media \{/);
  assert.ok(css.includes(`min-height: ${fixture.media.minHeight}px;`));
  assert.ok(css.includes(`background: ${fixture.media.background};`));
  assert.ok(css.includes(`border-color: ${fixture.media.border};`));
  assert.ok(css.includes(`color: ${fixture.media.text};`));
  assert.ok(css.includes(`padding: ${fixture.empty.paddingY}px ${fixture.empty.paddingX}px;`));
  assert.ok(css.includes(`border-color: ${fixture.empty.border};`));
  assert.ok(css.includes(`background: ${fixture.empty.background};`));
  assert.match(css, /\.concept-utility__status \{/);
  assert.ok(css.includes(`padding: ${fixture.status.paddingY}px ${fixture.status.paddingX}px;`));
  assert.ok(css.includes(`border-color: ${fixture.status.border};`));
  assert.ok(css.includes(`color: ${fixture.status.text};`));
  assert.match(css, /\.concept-utility__alert \{/);
  assert.ok(css.includes(`border-color: ${fixture.alert.border};`));
  assert.ok(css.includes(`background: ${fixture.alert.background};`));
  assert.ok(css.includes(`color: ${fixture.alert.text};`));
  assert.match(css, /\.concept-utility__link \{/);
  assert.ok(css.includes(`color: ${fixture.link.accent};`));
  assert.ok(css.includes(`color: ${fixture.link.disabled};`));
  // The shared empty-state selectors must stay on a single rule.
  assert.match(css, /\.concept-utility__empty,\n\.concept-utility__idle \{/);
});

test('the utility panel copy is bilingual, neutral and free of development wording', async () => {
  const prefixes = [
    'concept.instructor.',
    'concept.match_photo.',
    'concept.overlays.',
    'concept.make2d.',
  ];
  const select = catalog =>
    Object.keys(catalog)
      .filter(key => prefixes.some(prefix => key.startsWith(prefix)))
      .sort();
  const zhKeys = select(zh);
  const enKeys = select(en);
  assert.deepEqual(zhKeys, enKeys);
  assert.ok(zhKeys.length >= 20, 'keeps existing copy and adds the new keys');

  const devCopy = /SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bstub\b|\bADR\b|\bcontract\b|\bpending\b|\bhost\b|宿主/i;
  const placeholder = /\{[A-Za-z_][A-Za-z0-9_]*\}/g;
  for (const key of zhKeys) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
    const zhPlaceholders = (zh[key].match(placeholder) ?? []).sort();
    const enPlaceholders = (en[key].match(placeholder) ?? []).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, `placeholders ${key}`);
  }

  const required = [
    'concept.instructor.idle',
    'concept.instructor.active',
    'concept.instructor.operation',
    'concept.instructor.next_step',
    'concept.instructor.keys',
    'concept.instructor.previous',
    'concept.instructor.next',
    'concept.instructor.nav_unavailable',
    'concept.instructor.learn_more',
    'concept.instructor.learn_more_unavailable',
    'concept.instructor.media_unavailable',
    'concept.instructor.unknown',
    'concept.instructor.unnamed',
    'concept.match_photo.status',
    'concept.overlays.channels',
    'concept.overlays.empty',
    'concept.make2d.settings',
    'concept.make2d.unavailable',
  ];
  for (const key of required) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
  }
  // Preserved capability rows and existing copy stay intact.
  for (const key of [
    'concept.match_photo.hint',
    'concept.match_photo.error',
    'concept.match_photo.action',
    'concept.overlays.hint',
    'concept.overlays.manage',
    'concept.overlays.on',
    'concept.overlays.off',
    'concept.overlays.row.axes',
    'concept.make2d.hint',
    'concept.make2d.create',
    'concept.make2d.started',
  ]) {
    assert.equal(typeof en[key], 'string', key);
    assert.equal(typeof zh[key], 'string', key);
  }
});
