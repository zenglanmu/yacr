// HATCH user-facing surface contract (ADR 0018 decision D, P6b; gradient fill
// channel 2026-10-27).
//
// HATCH is a **pre-selection** tool: the user selects the closed boundary
// objects first (circle, full ellipse or closed polyline) and then runs the
// command. Its point arity is the zero-point exact complement, so the chip has
// no point step: it asks for the boundary while the host reports the tool as not
// ready, and says the boundary is ready once the host's own `ready` flag turns
// true. Ten parameters are numeric/flag codes on the wire; three closed sets
// (pattern type, style, gradient kind) carry `choices` so a control can only reach
// implemented codes, and two of them are read **by name**: the predefined pattern
// (three transcribed entries, still the host's 1-based index on the wire) and the
// gradient kind (Linear / Spherical). The two gradient stops are integer ACI
// indices shown as colour swatches — the wire stays a number.
//
// Nothing here may imply the unimplemented forms — internal-point boundary
// selection, custom pattern names/`.pat` files, associativity. LINE/ARC boundary
// edges **are** stitched into closed loops (as exact bulge arcs) and the copy says
// so. The **three** predefined patterns the host transcribed (ANSI31, ANSI32,
// ANSI37) and the two-colour gradient `LINEAR`/`SPHERICAL` *are* implemented and
// are named by the catalogs; the allow-list checks at the bottom keep every other
// pattern name out and keep the domain's `CYLINDER` spelling out. Every
// user-visible string comes from the shared catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { PRESELECT_PROMPTS, TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { setToolParameterFlag, setToolParameterNumber, toolParameterViews } from '../src/tools/tool-parameters.ts';
import { TOOL_PARAMETER_SPECS, TOOL_PARAMETERS } from '../src/tools/tool-parameter-specs.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  isSupportedCommand,
  setCommandCatalog,
  toolLabelKey,
} from '../src/commands/commands.ts';
import {
  CAPABILITY_GATES,
  GESTURE_ONLY_COMMANDS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/ribbon-model.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The router's real vocabulary carries HATCH; admission — not a local flag — is
// what enables the button.
const HOST_NAMES = ['HATCH'];
setCommandCatalog(HOST_NAMES);

const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, canSave: true, canPlot: true, canFit: true };

const HATCH = {
  id: 'HATCH',
  labelKey: 'draw.kind.hatch',
  icon: 'hatch',
  toolKey: 'draw.hatch',
  toolLabelKey: 'tool.draw.hatch',
  idle: 'tool.prompt.hatch.select_boundary',
  ready: 'tool.prompt.hatch.ready',
  params: [
    'hatchPatternType',
    'hatchPattern',
    'hatchGradientKind',
    'hatchGradientAngle',
    'hatchGradientColorA',
    'hatchGradientColorB',
    'hatchSpacing',
    'hatchAngle',
    'hatchDouble',
    'hatchStyle',
  ],
};

// The host projects these ten values **only** while HATCH is active; the defaults
// are the host's own (`0` solid, pattern index `1` = ANSI31, gradient kind `0`
// Linear, gradient angle `0`, gradient stops `1` red / `5` blue, spacing `1`,
// angle `0`, double false, style `0` Normal).
const HATCH_PARAMS = Object.freeze({
  hatchPatternType: 0,
  hatchPattern: 1,
  hatchGradientKind: 0,
  hatchGradientAngle: 0,
  hatchGradientColorA: 1,
  hatchGradientColorB: 5,
  hatchSpacing: 1,
  hatchAngle: 0,
  hatchDouble: false,
  hatchStyle: 0,
});

const hatchStatus = ({ params = {}, ready = false, points = 0 } = {}) => ({
  tool: {
    key: HATCH.toolKey,
    points,
    ready,
    params: { ...HATCH_PARAMS, ...params },
  },
});

const parameterStatus = params => hatchStatus({ params });

const views = (status, gate = () => true) => toolParameterViews(status, gate);
const viewOf = (status, key) => views(status).find(view => view.key === key);

function drawPanel(tabId) {
  const tab = RIBBON_TABS.find(candidate => candidate.id === tabId);
  assert.ok(tab, `${tabId} tab must exist`);
  const panel = tab.panels.find(entry => entry.id === 'draw');
  assert.ok(panel, `${tabId} must keep its draw panel`);
  return panel;
}



test('the HATCH copy exists in both locales and states the honest boundary', () => {
  const keys = new Set([
    HATCH.labelKey,
    HATCH.toolLabelKey,
    HATCH.idle,
    HATCH.ready,
    ...Object.values(TOOL_PARAMETER_SPECS)
      .filter(spec => spec.labelKey.startsWith('status.tool_parameter.hatch_'))
      .flatMap(spec => [spec.labelKey, spec.hintKey]),
    // The names the two choosers offer are copy too, so the allow-list below
    // covers them: a pattern name that is not one of the three implemented ones, or
    // a gradient kind that is not Linear/Spherical, can never reach a segment.
    ...Object.values(TOOL_PARAMETER_SPECS.hatchPattern.choiceLabelKeys),
    ...Object.values(TOOL_PARAMETER_SPECS.hatchGradientKind.choiceLabelKeys),
    // The colour swatch's trigger name (it is the row's own label, parameterised).
    'status.tool_parameter.choose_color',
  ]);
  for (const key of keys) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
    }
  }
  // The button, the command line and the active-tool chip name the same tool.
  assert.equal(en['draw.kind.hatch'], en['tool.draw.hatch']);
  assert.equal(zh['draw.kind.hatch'], zh['tool.draw.hatch']);
  assert.match(en['draw.kind.hatch'], /hatch/i);
  assert.match(zh['draw.kind.hatch'], /填充/);

  // The idle prompt asks for a boundary and names the accepted kinds: closed
  // shapes plus LINE/ARC edges that stitch into a closed loop. It must never
  // imply internal-point boundary detection.
  assert.match(en[HATCH.idle], /boundary/i);
  assert.match(en[HATCH.idle], /circle/i);
  assert.match(en[HATCH.idle], /ellipse/i);
  assert.match(en[HATCH.idle], /polyline/i);
  assert.match(en[HATCH.idle], /LINE\/ARC/i);
  assert.match(en[HATCH.idle], /closed loop/i);
  assert.match(zh[HATCH.idle], /边界/);
  assert.match(zh[HATCH.idle], /圆/);
  assert.match(zh[HATCH.idle], /椭圆/);
  assert.match(zh[HATCH.idle], /多段线/);
  assert.match(zh[HATCH.idle], /直线\/圆弧/);
  assert.match(zh[HATCH.idle], /闭合环/);
  for (const [locale, pattern] of [[en, /internal point|pick inside/i], [zh, /内部点/]]) {
    assert.doesNotMatch(locale[HATCH.idle], pattern);
  }
  // The ready prompt names the boundary and Enter, not a dimension.
  assert.match(en[HATCH.ready], /boundary/i);
  assert.match(en[HATCH.ready], /Enter/);
  assert.match(zh[HATCH.ready], /边界/);
  assert.match(zh[HATCH.ready], /回车/);
  for (const locale of [zh, en]) {
    assert.doesNotMatch(locale[HATCH.ready], /dimension|标注/i);
  }

  // Pattern type names its four codes and no longer claims predefined patterns or
  // gradients are missing.
  for (const code of ['0', '1', '2', '3']) {
    assert.match(en['status.tool_parameter.hatch_pattern_type.hint'], new RegExp(`\\b${code}\\b`));
    assert.match(zh['status.tool_parameter.hatch_pattern_type.hint'], new RegExp(code));
  }
  for (const locale of [zh, en]) {
    assert.doesNotMatch(
      locale['status.tool_parameter.hatch_pattern_type.hint'],
      /not supported|unsupported|not implemented|不支持|尚未支持/i,
      'predefined patterns and gradients are implemented now',
    );
    assert.match(locale['status.tool_parameter.hatch_pattern_type.hint'], /3/);
  }
  // The predefined pattern row names all three implemented patterns in both
  // locales (it is a name chooser now), and the pattern-type hint names the
  // implemented set too.
  const IMPLEMENTED_PATTERNS = ['ANSI31', 'ANSI32', 'ANSI37'];
  for (const locale of [zh, en]) {
    for (const key of ['status.tool_parameter.hatch_pattern.hint', 'status.tool_parameter.hatch_pattern_type.hint']) {
      for (const name of IMPLEMENTED_PATTERNS) {
        assert.ok(locale[key].includes(name), `${key} must name ${name}`);
      }
    }
  }
  // Style names all three codes and their human names.
  for (const code of ['0', '1', '2']) {
    assert.match(en['status.tool_parameter.hatch_style.hint'], new RegExp(code));
    assert.match(zh['status.tool_parameter.hatch_style.hint'], new RegExp(code));
  }
  for (const name of [/Normal/, /Outer/, /Ignore/]) {
    assert.match(en['status.tool_parameter.hatch_style.hint'], name);
  }
  for (const name of [/普通/, /外部/, /忽略/]) {
    assert.match(zh['status.tool_parameter.hatch_style.hint'], name);
  }
  // Spacing is a length above zero (and the predefined pattern scale); the
  // angle is in degrees; double is the perpendicular second family.
  assert.match(en['status.tool_parameter.hatch_spacing.hint'], /greater than 0/);
  assert.match(zh['status.tool_parameter.hatch_spacing.hint'], /大于 0/);
  assert.match(en['status.tool_parameter.hatch_spacing.hint'], /HPSCALE/i);
  assert.match(zh['status.tool_parameter.hatch_spacing.hint'], /HPSCALE/);
  assert.match(en['status.tool_parameter.hatch_angle.hint'], /degrees/i);
  assert.match(zh['status.tool_parameter.hatch_angle.hint'], /度/);
  assert.match(en['status.tool_parameter.hatch_double.hint'], /perpendicular/i);
  assert.match(zh['status.tool_parameter.hatch_double.hint'], /垂直/);

  // The gradient rows state what they really write: an ACI palette index (not a
  // true colour), a degrees angle, and the two implemented kinds. The Spherical
  // note is deliberately modest — on an ordinary rectangular/circular boundary the
  // ramp is baked over the whole boundary extent, so it is not "radial".
  for (const locale of [zh, en]) {
    for (const key of ['status.tool_parameter.hatch_gradient_color_a.hint', 'status.tool_parameter.hatch_gradient_color_b.hint']) {
      assert.match(locale[key], /ACI/, `${key} must say the value is an ACI index`);
      assert.match(locale[key], /1[–-]255/, `${key} must name the real index range`);
      assert.match(locale[key], /ByBlock/, `${key} must name the refused placeholder`);
      assert.match(locale[key], /3/, `${key} must say which pattern type uses it`);
    }
    assert.match(locale['status.tool_parameter.hatch_gradient_angle.hint'], /3/);
    assert.match(locale['status.tool_parameter.hatch_gradient_kind.hint'], /3/);
    // The gradient rows are pattern-type-3 rows only, and the pattern-only rows say
    // the same about themselves.
    for (const key of ['status.tool_parameter.hatch_spacing.hint', 'status.tool_parameter.hatch_angle.hint', 'status.tool_parameter.hatch_double.hint']) {
      assert.match(locale[key], /gradient|渐变/i, `${key} must say a gradient does not use it`);
    }
  }
  // "palette index, not a true colour" — the honest limit, in both languages.
  assert.match(en['status.tool_parameter.hatch_gradient_color_a.hint'], /not a true colour/i);
  assert.match(en['status.tool_parameter.hatch_gradient_color_a.hint'], /palette index/i);
  assert.match(zh['status.tool_parameter.hatch_gradient_color_a.hint'], /不是真彩色/);
  assert.match(zh['status.tool_parameter.hatch_gradient_color_a.hint'], /调色板序号/);
  // The Spherical caveat: still offered, but never sold as a true radial ramp.
  assert.match(en['status.tool_parameter.hatch_gradient_kind.hint'], /Spherical/);
  assert.match(en['status.tool_parameter.hatch_gradient_kind.hint'], /Linear/);
  assert.match(en['status.tool_parameter.hatch_gradient_kind.hint'], /flat or elliptical/i);
  assert.match(zh['status.tool_parameter.hatch_gradient_kind.hint'], /球面/);
  assert.match(zh['status.tool_parameter.hatch_gradient_kind.hint'], /线性/);
  assert.match(zh['status.tool_parameter.hatch_gradient_kind.hint'], /椭圆/);
  // The gradient angle is a degrees value (the host converts once).
  assert.match(en['status.tool_parameter.hatch_gradient_angle.hint'], /degrees/i);
  assert.match(zh['status.tool_parameter.hatch_gradient_angle.hint'], /度/);

  // Positive allow-list: the implemented predefined set is exactly
  // {ANSI31, ANSI32, ANSI37}. Any other pattern name is unimplemented and must not
  // appear; associativity and `.pat` loading must not be claimed. Gradients **are**
  // implemented now, so the ban is narrower: only the two gradient rows and the
  // pattern-type hint may mention one, and no row may imply a gradient carries a
  // pattern name.
  const GRADIENT_KEYS = new Set([
    'status.tool_parameter.hatch_pattern_type.hint',
    'status.tool_parameter.hatch_gradient_kind',
    'status.tool_parameter.hatch_gradient_kind.hint',
    'status.tool_parameter.hatch_gradient_kind.linear',
    'status.tool_parameter.hatch_gradient_kind.spherical',
    'status.tool_parameter.hatch_gradient_angle',
    'status.tool_parameter.hatch_gradient_angle.hint',
    'status.tool_parameter.hatch_gradient_color_a',
    'status.tool_parameter.hatch_gradient_color_a.hint',
    'status.tool_parameter.hatch_gradient_color_b',
    'status.tool_parameter.hatch_gradient_color_b.hint',
    'status.tool_parameter.hatch_spacing.hint',
    'status.tool_parameter.hatch_angle.hint',
    'status.tool_parameter.hatch_double.hint',
  ]);
  for (const key of keys) {
    for (const locale of [zh, en]) {
      const text = locale[key];
      const named = text.match(/ANSI\d+/g) ?? [];
      for (const name of named) {
        assert.ok(
          IMPLEMENTED_PATTERNS.includes(name),
          `${key} in ${locale === zh ? 'zh-CN' : 'en'} names unimplemented pattern ${name}`,
        );
      }
      if (!GRADIENT_KEYS.has(key)) {
        assert.doesNotMatch(text, /gradient|渐变/i, `${key} must not claim a gradient`);
      }
      assert.doesNotMatch(text, /associat|关联/i, `${key} must not claim associativity`);
      // A `.pat` mention is only allowed as a refusal, never as a load claim.
      for (const mention of text.match(/[^.]*\.pat[^.]*/gi) ?? []) {
        assert.match(
          mention,
          /not supported|unsupported|not implemented|不支持|尚未支持/i,
          `${key} must not claim .pat loading: ${mention}`,
        );
      }
    }
  }
  // The domain's third gradient spelling is never offered: `CYLINDER` bakes as
  // spherical, so naming it would be a second name for one behaviour.
  for (const locale of [zh, en]) {
    for (const key of GRADIENT_KEYS) {
      assert.doesNotMatch(locale[key], /CYLINDER|圆柱/i, `${key} must not offer CYLINDER`);
    }
  }
});

test('the predefined pattern is a named chooser, not a raw index stepper', async () => {
  // The row's own shape: three named segments in the host's code order, the chosen
  // one marked, nothing invented.
  const row = views(parameterStatus({ hatchPatternType: 2 })).find(view => view.key === 'hatchPattern');
  assert.deepEqual(row.choices.map(choice => choice.labelKey), [
    'status.tool_parameter.hatch_pattern.ansi31',
    'status.tool_parameter.hatch_pattern.ansi32',
    'status.tool_parameter.hatch_pattern.ansi37',
  ]);
  assert.deepEqual(row.choices.map(choice => choice.value), [1, 2, 3]);
  for (const choice of row.choices) {
    assert.equal(typeof zh[choice.labelKey], 'string', choice.labelKey);
    assert.equal(typeof en[choice.labelKey], 'string', choice.labelKey);
  }
  // Under a type the index does not apply to (solid, user-defined, gradient), the
  // row is still there (the names stay discoverable) but every segment is inert —
  // the pattern-type control is what gates it, so the two rows can never disagree.
  for (const type of [0, 1, 3]) {
    const inert = views(parameterStatus({ hatchPatternType: type })).find(view => view.key === 'hatchPattern');
    assert.ok(inert, `the row stays visible under type ${type}`);
    assert.equal(inert.inactive, true);
    assert.deepEqual(inert.choices.map(choice => choice.disabled), [true, true, true]);
  }

  // The status bar routes a named row to the chooser and every other numeric row
  // to the stepper — one funnel, no duplicated controls.
  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(statusbar.includes('if (view.choices) return <ParameterChoices'));
  assert.ok(statusbar.includes('<ParameterStepper'));
  assert.ok(statusbar.includes('onChoose={shell.stepToolParameter}'));
  assert.ok(statusbar.includes('onStep={shell.stepToolParameter}'));
  // The chooser dispatches the **code**, never the name: the wire stays the
  // host's integer index and no catalog string can leak into a parameter write.
  const controls = await readModule('components/ParameterControls.tsx');
  assert.ok(controls.includes('onChoose(view.key, choice.value)'));
  assert.ok(!controls.includes('onChoose(view.key, choice.labelKey)'));
  assert.ok(!controls.includes("onChoose(view.key, t("));
  // …and it owns no value of its own: no local state, no IPC.
  assert.ok(!controls.includes('invoke('));
  // The chosen segment is exposed and announced, and an inert row says why.
  assert.ok(controls.includes('aria-pressed={choice.selected}'));
  assert.ok(controls.includes('disabled={choice.disabled}'));
  assert.ok(controls.includes("role=\"group\""));
  assert.ok(controls.includes('aria-label={name}'));
  assert.ok(controls.includes('t(TOOL_PARAMETER_INACTIVE_KEY)'));
  // The names come from the catalog on the segment itself, not from a title only.
  assert.ok(controls.includes('{t(choice.labelKey)}'));
});

test('the hatch glyph is a dedicated boundary-with-fill icon, not a neighbour glyph', async () => {
  const icons = await readModule('icons.tsx');
  const map = icons.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.jsx');
  const defined = new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
  assert.ok(defined.has(HATCH.icon), `icons.jsx must define '${HATCH.icon}'`);
  // Ribbon and catalog agree on the dedicated name (an unknown name would make
  // <Icon> silently fall back to a dot).
  for (const tabId of ['home']) {
    const item = drawPanel(tabId).items.find(candidate => candidate.id === HATCH.id);
    assert.equal(item.icon, HATCH.icon, tabId);
  }
  assert.equal(COMMAND_CATALOG.find(command => command.id === HATCH.id).icon, HATCH.icon);
  // `hatch` is shared by exactly the hatch family: HATCH, its point-pick entry
  // HATCHPOINT, GRADIENT, the boundary generator HATCHGENERATEBOUNDARY, HATCHEDIT
  // and the draw-order utility HATCHTOBACK. No unrelated command may reuse it.
  assert.deepEqual(
    COMMAND_CATALOG.filter(command => command.icon === HATCH.icon).map(command => command.id),
    ['HATCH', 'HATCHPOINT', 'HATCHGENERATEBOUNDARY', 'HATCHTOBACK', 'GRADIENT', 'HATCHEDIT', '-BOUNDARY', '-HATCH', '-HATCHEDIT', 'SUPERHATCH'],
  );
  // Every draw-panel glyph is a real name, so no draw button falls back to a dot.
  for (const tabId of ['home']) {
    for (const item of drawPanel(tabId).items) {
      assert.ok(defined.has(item.icon), `${item.id} icon '${item.icon}' must exist`);
    }
  }
  // Shape: one closed boundary plus three diagonal fill strokes, all inside the
  // loop. No dimension line, tick or arrowhead.
  const glyph = map[1].match(/\n\s*hatch:\s*(<><[\s\S]*?<\/>),/);
  assert.ok(glyph, 'expected a hatch glyph');
  assert.equal((glyph[1].match(/<rect/g) ?? []).length, 1, 'the boundary is one closed rect');
  const diagonals = [...glyph[1].matchAll(/<path d="M([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)"/g)];
  assert.equal(diagonals.length, 3, 'hatch = three parallel diagonal fill lines');
  for (const [, x1, y1, x2, y2] of diagonals) {
    assert.notEqual(x1, x2, 'each stroke is diagonal in x');
    assert.notEqual(y1, y2, 'each stroke is diagonal in y');
    for (const [x, y] of [[x1, y1], [x2, y2]]) {
      assert.ok(Number(x) >= 4 && Number(x) <= 20, `stroke x ${x} must stay inside the boundary`);
      assert.ok(Number(y) >= 4 && Number(y) <= 20, `stroke y ${y} must stay inside the boundary`);
    }
  }
  // The loop is rounded, which keeps it apart from `rectang` (a sharp rectangle
  // with corner grips); the absence of vertex dots keeps it apart from `polygon`.
  assert.match(glyph[1], /rx="1.5"/);
  assert.equal((glyph[1].match(/<circle/g) ?? []).length, 0);
  for (const neighbour of ['polygon', 'rectang', 'dimlinear', 'dimaligned', 'dimradius', 'dimdiameter', 'dimcenter', 'dimangular', 'dimordinate']) {
    assert.notEqual(HATCH.icon, neighbour);
  }
});

