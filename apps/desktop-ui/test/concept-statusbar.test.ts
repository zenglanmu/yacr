// The concept profile's status bar: the pure hint resolver, the Measurements
// value projection, the component contract, the measured CSS metrics and the
// official default keyboard table.
//
// The layout fixture records values measured from the official full-window
// screenshot (2x device pixels divided down to CSS pixels): a 34px white row
// with a #e3e4e6 top hairline, 13px #454b53 hint text, a 200 x 28px
// Measurements field (#f1f1f7 fill, #acacb0 border, 4px radius) and a 1 x 22px
// #e0e1e6 separator. These are layout facts, not a screenshot copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_SELECT_HINT_KEY,
  CONCEPT_TOOL_HINTS,
  conceptStatusHintKey,
} from '../src/domains/concept/status-hints.ts';
import { toolParameterViews } from '../src/tools/tool-parameters.ts';
import { CONCEPT_SHORTCUTS, conceptShortcut } from '../src/domains/concept/shortcuts.ts';

const METRICS = JSON.parse(
  await readFile(new URL('./fixtures/concept-statusbar-metrics.json', import.meta.url), 'utf8'),
);

const DEV_COPY = /SketchUp|Trimble|pending|not implemented|not modelled|ADR|contract|reference|宿主|未建模|尚未建模/i;

function cssRule(css, selector) {
  const start = css.indexOf(`${selector} {`);
  assert.ok(start >= 0, `${selector} must be styled`);
  return css.slice(start, css.indexOf('}', start));
}

test('the hint resolves step prompt first, then the tool default, then Select', () => {
  assert.equal(conceptStatusHintKey(null, null), 'concept.status.hint.select');
  assert.equal(conceptStatusHintKey(undefined, null), CONCEPT_SELECT_HINT_KEY);
  assert.equal(conceptStatusHintKey({}, null), CONCEPT_SELECT_HINT_KEY);
  assert.equal(conceptStatusHintKey({ key: 'draw.line' }, 'tool.prompt.line.first'), 'tool.prompt.line.first');
  assert.equal(conceptStatusHintKey({ key: 'draw.move' }, null), 'concept.status.hint.move');
  assert.equal(conceptStatusHintKey({ key: 'draw.move' }, 'tool.prompt.move.base'), 'tool.prompt.move.base');
  assert.equal(conceptStatusHintKey({ key: 'draw.unknown' }, null), null, 'an unknown active tool does not borrow the Select copy');
});

test('the concept defaults cover the real interactive capture tools', () => {
  for (const tool of [
    'draw.line', 'draw.rectang', 'draw.circle', 'draw.arc', 'draw.presspull',
    'draw.move', 'draw.rotate', 'draw.scale', 'draw.offset', 'draw.followme',
    'draw.freehand', 'draw.rectangrotated', 'draw.pie', 'draw.walk',
    'draw.lookaround', 'draw.positioncamera', 'draw.text',
    'measure.distance', 'measure.protractor',
  ]) {
    assert.equal(typeof CONCEPT_TOOL_HINTS[tool], 'string', `${tool} needs a default hint`);
  }
});

test('every concept status key exists in both catalogs with user-facing copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set([CONCEPT_SELECT_HINT_KEY, ...Object.values(CONCEPT_TOOL_HINTS), 'concept.status.aria', 'concept.status.measurements']);
  for (const key of keys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], DEV_COPY, `${locale} ${key} keeps development copy`);
    }
  }
  // The old concept-only measurements keys were development copy; the profile
  // now owns concept.status.* instead.
  for (const key of ['concept.measurements', 'concept.measurements.idle', 'concept.measurements.prompt']) {
    assert.equal(zh[key], undefined, `${key} must be gone from zh-CN`);
    assert.equal(en[key], undefined, `${key} must be gone from en`);
  }
  // The shared CIRCLE side-count hint is user-facing in the Measurements title.
  for (const catalog of [zh, en]) {
    const hint = catalog['status.tool_parameter.circle_sides.hint'];
    assert.equal(typeof hint, 'string');
    assert.doesNotMatch(hint, /SketchUp|analytic|解析圆/i);
  }
});

test('the Measurements field renders the active tool real typed parameters', () => {
  const admitted = () => true;
  const line = toolParameterViews(
    { tool: { key: 'draw.line', points: 0, params: { lineLength: 12, lineAngle: 30 } } },
    admitted,
    null,
  );
  assert.deepEqual(line.map(view => view.key), ['lineLength', 'lineAngle']);
  assert.ok(line.every(view => view.kind === 'number' && view.typed === true));
  assert.deepEqual(line.map(view => view.text), ['12', '30']);

  const circle = toolParameterViews(
    { tool: { key: 'draw.circle', points: 0, params: { circleRadius: 4, circleSides: 24 } } },
    admitted,
    null,
  );
  assert.deepEqual(circle.map(view => view.key), ['circleRadius', 'circleSides']);

  const move = toolParameterViews(
    { tool: { key: 'draw.move', params: { moveDistance: 5, moveArrayCount: 3, moveArrayMode: 1 } } },
    admitted,
    null,
  );
  assert.deepEqual(move.map(view => view.key), ['moveDistance', 'moveArrayCount', 'moveArrayMode']);

  // No projected parameter = an empty field, never an invented input.
  assert.deepEqual(toolParameterViews({ tool: { key: 'draw.line', params: {} } }, admitted, null), []);
  assert.deepEqual(toolParameterViews({ tool: { key: 'draw.select', params: {} } }, admitted, null), []);
  assert.deepEqual(toolParameterViews(null, admitted, null), []);
});

test('ConceptStatusBar reuses the shared projection and keeps real status information', async () => {
  const source = await readModule('components/ConceptStatusBar.tsx');
  assert.match(source, /className="region region--status statusbar concept-statusbar app-region"/);
  assert.ok(source.includes('role="contentinfo"'));
  assert.ok(source.includes("t('concept.status.aria')"));
  assert.ok(source.includes('conceptStatusHintKey('));
  assert.ok(source.includes('toolStepPromptKey('));
  assert.ok(source.includes('toolParameterViews('));
  for (const control of ['ParameterStepper', 'ParameterChoices', 'ParameterGridChoices', 'ParameterSwatch', 'ParameterFlag']) {
    assert.ok(source.includes(control), `${control} must be the shared control`);
  }
  assert.ok(source.includes('shell.stepToolParameter'));
  assert.ok(source.includes('shell.toggleToolParameter'));
  assert.ok(source.includes('shell.errorText'));
  assert.ok(source.includes('reportError('));
  for (const progress of ['importProgressView(', 'make2dProgressView(', 'pointCloudAttachProgressView(', 'recoveryProgressView(', 'sceneLoadView(']) {
    assert.ok(source.includes(progress), `${progress} keeps real progress visible`);
  }
  assert.ok(source.includes("role=\"group\""));
  assert.ok(source.includes("t('concept.status.measurements')"));
  assert.ok(source.includes("import './ConceptStatusBar.css'"));
  assert.ok(source.includes('data-typed='));
  // No second parameter state and no direct IPC: values stay host-projected.
  assert.ok(!source.includes('useState'));
  assert.ok(!source.includes('cad_set_tool_parameter'));
  // No visible "Measurements" label and no leftover development prompt copy.
  assert.ok(!source.includes('concept-measurements'));
  assert.ok(!source.includes('concept.measurements'));
  assert.ok(!source.includes('>Measurements<'));

  const region = await readModule('components/StatusBarRegion.tsx');
  assert.match(region, /domain === 'concept'/);
  assert.ok(region.includes('<ConceptStatusBar />'));
  assert.ok(region.includes('<DomainStatusBar spec={layout.statusBar} />'));
  assert.ok(region.includes('<StatusBar />'));

  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(!statusbar.includes('concept-measurements'));
  assert.ok(!statusbar.includes("=== 'concept'"));
  assert.ok(!statusbar.includes("!== 'concept'"));
});

test('the concept stylesheet matches the measured reference metrics', async () => {
  const css = await readModule('components/ConceptStatusBar.css');
  const bar = cssRule(css, '.statusbar.concept-statusbar');
  assert.ok(bar.includes(`height: ${METRICS.statusBar.heightPx}px;`));
  assert.ok(bar.includes(`background: ${METRICS.statusBar.background};`));
  assert.ok(bar.includes(`border-top: 1px solid ${METRICS.statusBar.borderTop};`));
  assert.ok(bar.includes(`font-size: ${METRICS.statusBar.fontSizePx}px;`));
  assert.ok(bar.includes(`color: ${METRICS.statusBar.color};`));

  const hint = cssRule(css, '.concept-statusbar__hint');
  assert.ok(hint.includes('overflow: hidden;'));
  assert.ok(hint.includes('text-overflow: ellipsis;'));
  assert.ok(hint.includes('white-space: nowrap;'));
  assert.ok(hint.includes(`color: ${METRICS.statusBar.color};`));

  const measure = cssRule(css, '.concept-statusbar__measure');
  assert.ok(measure.includes(`width: ${METRICS.measurements.widthPx}px;`));
  assert.ok(measure.includes(`height: ${METRICS.measurements.heightPx}px;`));
  assert.ok(measure.includes(`border: 1px solid ${METRICS.measurements.border};`));
  assert.ok(measure.includes(`border-radius: ${METRICS.measurements.radiusPx}px;`));
  assert.ok(measure.includes(`background: ${METRICS.measurements.background};`));
  assert.ok(measure.includes(`margin-right: ${METRICS.measurements.marginRightPx}px;`));

  const divider = cssRule(css, '.concept-statusbar__divider');
  assert.ok(divider.includes(`width: ${METRICS.divider.widthPx}px;`));
  assert.ok(divider.includes(`height: ${METRICS.divider.heightPx}px;`));
  assert.ok(divider.includes(`background: ${METRICS.divider.background};`));

  // The hint, progress chips and banner each truncate inside their own bounds.
  for (const selector of ['.concept-statusbar__progress', '.concept-statusbar__banner-text']) {
    const rule = cssRule(css, selector);
    assert.ok(rule.includes('overflow: hidden;'), `${selector} clips`);
    assert.ok(rule.includes('text-overflow: ellipsis;'), `${selector} ellipsizes`);
    assert.ok(rule.includes('white-space: nowrap;'), `${selector} stays on one line`);
  }
  // The old concept measurements block is gone from the shared stylesheet.
  const shared = await readCss();
  assert.ok(!shared.includes('.concept-measurements'));
});

test('the concept keyboard table is the official 2026 default set for real commands', () => {
  const official = {
    e: 'ERASE',
    l: 'LINE',
    r: 'RECTANG',
    c: 'CIRCLE',
    a: 'ARC2POINT',
    m: 'MOVE',
    p: 'PRESSPULL',
    q: 'ROTATE',
    s: 'SCALE',
    f: 'OFFSET',
    t: 'DIST',
    o: 'ORBIT',
    h: 'PAN',
    z: 'ZOOMIN',
    b: 'MATERIALS',
    g: 'BLOCK',
  };
  assert.deepEqual({ ...CONCEPT_SHORTCUTS }, official);
  assert.deepEqual(conceptShortcut({ key: ' ' }), { kind: 'select' });
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });
  assert.equal(conceptShortcut({ key: ' ', shiftKey: true }).kind, 'select');
  // Official defaults with no real command in this build stay unbound.
  for (const key of ['i', 'k']) assert.deepEqual(conceptShortcut({ key }), { kind: 'none' });
  // Shift+S is the chrome-local search focus, not a command binding.
  assert.deepEqual(conceptShortcut({ key: 's', shiftKey: true }), { kind: 'search' });
});

test('the status bar Model Info entry opens the window from before the hint area', async () => {
  const source = await readModule('components/ConceptStatusBar.tsx');
  assert.ok(source.includes("import { openConceptModelInfoDialog } from '../domains/concept/model-info-dialog.ts';"));
  assert.ok(source.includes('className="concept-statusbar__model-info"'));
  assert.ok(source.includes('onClick={openConceptModelInfoDialog}'));
  assert.ok(source.includes('<Icon name="info" size={16} />'));
  assert.ok(
    source.indexOf('concept-statusbar__model-info') < source.indexOf('concept-statusbar__lead'),
    'the Model Info entry stays left of the hint line',
  );
  const css = await readModule('components/ConceptStatusBar.css');
  const start = css.indexOf('.concept-statusbar__model-info {');
  assert.ok(start >= 0, 'the Model Info entry must be styled');
  const rule = css.slice(start, css.indexOf('}', start));
  assert.ok(rule.includes('width: 22px;'));
  assert.ok(rule.includes('height: 22px;'));
  assert.ok(rule.includes('border-radius: 50%;'));
});
