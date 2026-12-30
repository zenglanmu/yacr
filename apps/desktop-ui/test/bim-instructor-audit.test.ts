// BIM Instructor ("操作提示") panel audit.
//
// BIM registers the shared `kind: 'instructor'` tray panel and renders it
// through the shared Instructor body inside the left dock's bounded More
// strip. These tests read the real wiring and the pure tool projection, and
// pin the state matrix (no document, idle, active, unknown, missing catalog),
// the real catalog keys/step resolver, the disabled reasons, the accessibility
// attributes, the narrow-dock wrapping/touch rules, and the no-new-key /
// no-I/O / no-CJK / no-product-name / no-status-write boundaries. Node tests
// have no DOM or CSS engine, so component and stylesheet checks are structural.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  INSTRUCTOR_DEFAULT_ICON,
  INSTRUCTOR_TOOL_ICONS,
  instructorHelpCommand,
  instructorToolIcon,
  instructorToolModel,
} from '../src/domains/concept/instructor-panel.ts';
import { toolStepPromptKey } from '../src/cad/cad.ts';
import { toolCommandForKey } from '../src/commands/commands.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const hasKey = key => Object.prototype.hasOwnProperty.call(en, key)
  && Object.prototype.hasOwnProperty.call(zh, key);

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD|SketchUp|Trimble)\b/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

function tool(key, points = 0, ready = false, extra = {}) {
  return { key, points, ready, ...extra };
}

function stripCodeComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function cssRules(css) {
  const out = [];
  for (const chunk of stripCssComments(css).split('}')) {
    const open = chunk.indexOf('{');
    if (open < 0) continue;
    const selector = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selector === '' || selector.startsWith('@')) continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

/** Merged declarations of every rule whose selector list contains `target`. */
function declarations(css, target) {
  const out = {};
  for (const rule of cssRules(css)) {
    const parts = rule.selector.split(',').map(part => part.trim());
    if (!parts.includes(target)) continue;
    for (const part of rule.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function allSelectors(css) {
  const out = [];
  for (const rule of cssRules(css)) {
    for (const part of rule.selector.split(',')) {
      const selector = part.trim();
      if (selector !== '') out.push(selector);
    }
  }
  return out;
}

test('BIM registers and renders the shared Instructor panel inside the dock More strip', async () => {
  const entries = BIM_TRAY.filter(panel => panel.id === 'bim.instructor');
  assert.equal(entries.length, 1, 'bim.instructor appears once in BIM_TRAY');
  const panel = entries[0];
  assert.equal(panel.kind, 'instructor', 'BIM reuses the shared instructor body');
  assert.equal(panel.titleKey, 'bim.panel.instructor', 'the title is the existing 操作提示/Instructor key');
  assert.equal(panel.pendingKey, undefined, 'the instructor panel is live');
  assert.equal(en['bim.panel.instructor'], 'Instructor');
  assert.equal(zh['bim.panel.instructor'], '操作提示');
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.ok(ids.indexOf('bim.sheets') < ids.indexOf('bim.instructor'));
  assert.ok(ids.indexOf('bim.title_fields') < ids.indexOf('bim.instructor'));

  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("case 'instructor': return <InstructorBody />;"));
  const bodies = await readModule('domains/ui/tray-bodies.tsx');
  assert.ok(bodies.includes("import { InstructorPanel } from '../concept/InstructorPanel.tsx';"));
  assert.match(bodies, /export function InstructorBody\(\) \{\n  return <InstructorPanel \/>;\n\}/);

  const tray = await readModule('domains/ui/DomainTray.tsx');
  assert.ok(tray.includes("panel.kind !== 'bimProperties' && panel.kind !== 'bimBrowser'"));
  assert.ok(tray.includes('renderPanel={panel => <Body panel={panel} />}'));

  const dock = await readModule('domains/bim/BimDock.tsx');
  assert.match(dock, /<summary\s+className="bim-dock__more-summary"\s+aria-expanded=\{open\}\s+title=\{title\}\s*>/);
  assert.match(dock, /\{open \? <div className="bim-dock__more-body">\{renderPanel\(panel\)\}<\/div> : null\}/);
  assert.match(dock, /\{panels\.map\(panel => \(\s*<MorePanel key=\{panel\.id\} panel=\{panel\} renderPanel=\{renderPanel\} \/>\s*\)\)\}/);
});

test('the Instructor model covers idle, no-document tool, unknown and missing-catalog states', () => {
  for (const emptyTool of [null, undefined, tool(''), tool('   ')]) {
    assert.deepEqual(instructorToolModel(emptyTool, hasKey), { kind: 'idle' });
  }
  assert.deepEqual(instructorToolModel(tool('draw.not_a_tool'), hasKey), { kind: 'empty' });
  assert.deepEqual(instructorToolModel(tool(' DRAW.NOT_A_TOOL '), hasKey), { kind: 'empty' });
  assert.deepEqual(
    instructorToolModel(tool('draw.line'), () => false),
    { kind: 'empty' },
    'a known tool with no catalog entries is the unknown state, not a fabricated label/step',
  );
});

test('the Instructor model uses only the real shared catalog and step resolver for BIM tools', () => {
  const line0 = instructorToolModel(tool('draw.line'), hasKey);
  assert.deepEqual(line0, {
    kind: 'active',
    nameKey: 'tool.draw.line',
    stepKey: 'tool.prompt.line.first',
    hintKey: 'concept.status.hint.line',
    icon: 'line',
  });
  assert.equal(en[line0.nameKey], 'Line');
  assert.equal(en[line0.stepKey], 'Specify first point');

  assert.equal(instructorToolModel(tool('draw.line', 1), hasKey).stepKey, 'tool.prompt.line.next');
  assert.equal(instructorToolModel(tool('draw.line', 2, true), hasKey).stepKey, 'tool.prompt.line.ready');
  assert.equal(instructorToolModel(tool('draw.rectang'), hasKey).hintKey, 'concept.status.hint.rectangle');
  assert.equal(instructorToolModel(tool('draw.circle', 1), hasKey).stepKey, 'tool.prompt.circle.radius');

  // BIM datum/massing tools have real steps even where the catalog has no
  // short tool label or concept hint: the panel keeps the unnamed state and
  // shows the resolver's real step instead of inventing copy.
  for (const [key, stepKey, icon] of [
    ['draw.datumplane', 'tool.prompt.datumplane.plane', 'bimReferencePlane'],
    ['draw.revolve', 'tool.prompt.revolve.profile', 'bimRevolve'],
    ['draw.sweep', 'tool.prompt.sweep.profile', 'bimSweep'],
    ['draw.loft', 'tool.prompt.loft.profiles', 'bimLoft'],
  ]) {
    const model = instructorToolModel(tool(key), hasKey);
    assert.equal(model.kind, 'active', key);
    assert.equal(model.nameKey, null, `${key} has no catalog tool label`);
    assert.equal(model.stepKey, stepKey, key);
    assert.equal(model.hintKey, null, `${key} has no concept hint`);
    assert.equal(model.icon, icon, key);
    assert.equal(model.stepKey, toolStepPromptKey(tool(key)), key);
    for (const lang of [en, zh]) {
      assert.equal(typeof lang[stepKey], 'string', `${key} step key exists`);
      assert.ok(lang[stepKey].trim().length > 0, `${key} step text is not empty`);
    }
  }

  // A tool with only a hint (no catalog label/step) stays active without
  // fabricating a name or next step.
  const freehand = instructorToolModel(tool('draw.freehand'), hasKey);
  assert.equal(freehand.kind, 'active');
  assert.equal(freehand.nameKey, null);
  assert.equal(freehand.stepKey, null);
  assert.equal(freehand.hintKey, 'concept.status.hint.freehand');
  assert.equal(freehand.icon, 'spline');
});

test('the model normalizes whitespace/case consistently for label, step, hint and help', () => {
  const canonical = instructorToolModel(tool('draw.line', 1), hasKey);
  const padded = instructorToolModel(tool(' DRAW.LINE ', 1), hasKey);
  assert.deepEqual(padded, canonical);
  assert.deepEqual(instructorToolModel(tool('Draw.Line', 1), hasKey), canonical);
  assert.equal(instructorHelpCommand(tool(' DRAW.LINE ')), 'LINE');
  assert.equal(instructorToolIcon(' DRAW.LOFT '), 'bimLoft');

  const frozen = Object.freeze(tool(' DRAW.LINE ', 1));
  const frozenModel = instructorToolModel(frozen, hasKey);
  assert.deepEqual(frozenModel, canonical);
  assert.equal(frozen.key, ' DRAW.LINE ', 'the host snapshot is not mutated');
});

test('the Instructor links only real help rows and uses real Enter/Esc tool keys', () => {
  for (const emptyTool of [
    null,
    undefined,
    tool(''),
    tool('   '),
    tool('draw.not_a_tool'),
    tool('draw.datumplane'),
    tool('select'),
  ]) {
    assert.equal(instructorHelpCommand(emptyTool), null);
  }
  assert.equal(instructorHelpCommand(tool('draw.line')), 'LINE');
  assert.equal(instructorHelpCommand(tool('draw.freehand')), 'SKETCH');
  assert.equal(instructorHelpCommand(tool('draw.positioncamera')), 'CAMERA');
  assert.equal(instructorHelpCommand(tool('measure.distance')), 'DIST');

  // The Keys section names the shell's real active-tool bindings.
  assert.equal(toolCommandForKey('Enter', { toolActive: true }), 'CONFIRM');
  assert.equal(toolCommandForKey('Escape', { toolActive: true }), 'CANCEL');
  assert.equal(toolCommandForKey('Enter', { toolActive: false }), null);
  assert.equal(toolCommandForKey('Escape', { toolActive: false }), null);
});

test('every glyph mapped by the Instructor is a real shared icon name', async () => {
  const iconsSource = await readModule('icons.tsx');
  const map = iconsSource.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map);
  const iconNames = new Set(
    [...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]),
  );
  assert.ok(iconNames.has(INSTRUCTOR_DEFAULT_ICON));
  for (const [key, icon] of Object.entries(INSTRUCTOR_TOOL_ICONS)) {
    assert.ok(iconNames.has(icon), `${key} -> ${icon}`);
  }
  for (const key of ['draw.datumplane', 'draw.revolve', 'draw.sweep', 'draw.loft']) {
    assert.ok(key in INSTRUCTOR_TOOL_ICONS, `${key} maps to an existing BIM glyph`);
  }
  assert.equal(instructorToolIcon('draw.not_a_tool'), INSTRUCTOR_DEFAULT_ICON);
  assert.equal(instructorToolIcon(null), INSTRUCTOR_DEFAULT_ICON);
});

test('the Instructor component keeps the real state/keys/aria/title contract and no writes', async () => {
  const source = await readModule('domains/concept/InstructorPanel.tsx');
  const model = await readModule('domains/concept/instructor-panel.ts');
  const code = stripCodeComments(source);

  assert.match(source, /import '\.\/concept-utility-panels\.css';/);
  assert.ok(source.includes("import { openConceptHelpDialog } from './help-dialog.ts';"));
  assert.ok(source.includes(
    "import { instructorHelpCommand, instructorToolModel } from './instructor-panel.ts';",
  ));
  assert.match(source, /const documentLabel = shell\.status\?\.documentLabel \?\? null;/);
  assert.match(source, /const tool = shell\.status\?\.tool \?\? null;/);
  assert.match(source, /instructorToolModel\(tool, key => t\(key\) !== key\)/);
  assert.ok(source.includes('const helpCommand = instructorHelpCommand(tool);'));

  // State branches: no document, idle, unknown, active.
  assert.match(source, /if \(documentLabel === null\)/);
  assert.match(source, /if \(model\.kind === 'idle'\)/);
  assert.match(source, /if \(model\.kind === 'empty'\)/);
  assert.match(source, /data-state="empty"/);
  assert.match(source, /data-state="idle"/);
  assert.match(source, /data-state="active"/);
  assert.match(source, /t\('concept\.panels\.no_document'\)/);
  assert.match(source, /t\('concept\.instructor\.idle'\)/);
  assert.match(source, /t\('concept\.instructor\.unknown'\)/);
  assert.match(source, /t\('concept\.instructor\.unnamed'\)/);
  assert.match(source, /t\('concept\.instructor\.operation'\)/);
  assert.match(source, /t\('concept\.instructor\.next_step'\)/);
  assert.match(source, /t\('concept\.instructor\.keys'\)/);
  assert.match(source, /t\('concept\.instructor\.active'\)/);
  assert.match(source, /t\('concept\.instructor\.media_unavailable'\)/);

  // Live next-step output and fallback are status regions.
  assert.match(source, /className="concept-utility__step-text" role="status"/);
  assert.match(source, /className="concept-utility__hint" role="status"/);

  // Disabled controls carry their honest reason; only learn-more is clickable.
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
  const nav = source.slice(source.indexOf('concept-utility__nav'), source.indexOf('concept-utility__link'));
  assert.doesNotMatch(nav, /onClick=/);

  // No local tool state, fake media or host I/O; the panel is read-only.
  assert.doesNotMatch(code, /\buseState\b|\buseEffect\b|\buseReducer\b|\buseId\b/);
  assert.doesNotMatch(code, /<video|<iframe|<img|https?:\/\//);
  assert.doesNotMatch(code, /invoke\(|cad_command|runCommand\(|runAction\(|href=/);
  assert.doesNotMatch(code, IO);
  assert.doesNotMatch(code, STATUS_WRITE);
  assert.equal(CJK.test(source), false, 'no hard-coded CJK in the component');
  assert.doesNotMatch(code, PRODUCT, 'no product name in the component');
  assert.doesNotMatch(model, /\buseState\b|\buseEffect\b|\buseReducer\b|invoke\(|runCommand\(|cad_command/);
  assert.doesNotMatch(stripCodeComments(model), IO);
  assert.doesNotMatch(stripCodeComments(model), STATUS_WRITE);
  assert.equal(CJK.test(model), false, 'no hard-coded CJK in the model');
  assert.doesNotMatch(stripCodeComments(model), PRODUCT, 'no product name in the model');

  // Key closure: every literal key rendered by the component already exists in
  // both catalogs and the component adds no new key.
  const literalKeys = [...new Set([...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(literalKeys, [
    'concept.instructor.active',
    'concept.instructor.idle',
    'concept.instructor.keys',
    'concept.instructor.learn_more',
    'concept.instructor.learn_more_unavailable',
    'concept.instructor.media_unavailable',
    'concept.instructor.nav_unavailable',
    'concept.instructor.next',
    'concept.instructor.next_step',
    'concept.instructor.operation',
    'concept.instructor.previous',
    'concept.instructor.unknown',
    'concept.instructor.unnamed',
    'concept.panels.no_document',
    'tool.prompt.cancel',
    'tool.prompt.confirm',
  ].sort());
  for (const key of literalKeys) {
    assert.equal(typeof zh[key], 'string', `zh has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
  }
});

test('the Instructor stylesheet is scoped, wraps in the narrow dock and keeps 24px touch targets', async () => {
  const css = await readModule('domains/concept/concept-utility-panels.css');
  const rules = stripCssComments(css);

  // Every selector stays inside the shared utility BEM block (or its explicit
  // default-tray variant); no global element/class rule leaks into BIM.
  for (const selector of allSelectors(css)) {
    assert.ok(
      selector === '.concept-utility'
        || selector.startsWith('.concept-utility__')
        || selector.startsWith('.concept-tray--default .concept-utility'),
      `unscoped selector: ${selector}`,
    );
  }
  assert.doesNotMatch(rules, /url\(|data:image|SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027/i);
  assert.equal(CJK.test(css), false, 'no hard-coded CJK in the stylesheet');

  const root = declarations(css, '.concept-utility');
  assert.equal(root.display, 'flex');
  assert.equal(root['flex-direction'], 'column');
  assert.equal(root['min-width'], '0');

  for (const selector of [
    '.concept-utility__heading',
    '.concept-utility__section',
    '.concept-utility__step',
    '.concept-utility__step-text',
    '.concept-utility__title',
  ]) {
    assert.equal(declarations(css, selector)['min-width'], '0', selector);
  }
  for (const selector of [
    '.concept-utility__title',
    '.concept-utility__hint',
    '.concept-utility__section-title',
    '.concept-utility__step-text',
    '.concept-utility__step-badge',
    '.concept-utility__keys',
    '.concept-utility__media',
    '.concept-utility__empty',
    '.concept-utility__idle',
    '.concept-utility__link',
  ]) {
    assert.equal(
      declarations(css, selector)['overflow-wrap'],
      'anywhere',
      `${selector} wraps long tokens instead of clipping in the narrow dock`,
    );
  }

  const step = declarations(css, '.concept-utility__step');
  assert.equal(step['flex-wrap'], 'wrap', 'the next-step badge and text wrap in a narrow dock');
  const badge = declarations(css, '.concept-utility__step-badge');
  assert.equal(badge['max-width'], '100%');
  assert.equal(badge['white-space'], 'normal');
  assert.equal(badge['overflow-wrap'], 'anywhere');

  const nav = declarations(css, '.concept-utility__nav');
  assert.equal(nav['flex-wrap'], 'wrap');
  const navButton = declarations(css, '.concept-utility__nav-button');
  assert.equal(navButton['min-width'], '0');
  assert.equal(navButton['max-width'], '100%');
  assert.equal(navButton['touch-action'], 'manipulation');

  const link = declarations(css, '.concept-utility__link');
  assert.equal(link.display, 'inline-flex');
  assert.equal(link['max-width'], '100%');
  assert.ok(parseFloat(link['min-height'] ?? '0') >= 24, 'learn-more keeps a 24px touch target');
  assert.equal(link['touch-action'], 'manipulation');
  assert.equal(link['overflow-wrap'], 'anywhere');
  const linkFocus = declarations(css, '.concept-utility__link:focus-visible');
  assert.equal(linkFocus.outline, '2px solid var(--focus)');
  assert.equal(linkFocus['outline-offset'], '-1px');
});
