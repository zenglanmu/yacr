// The Styles panel exposes exactly the two real VSCURRENT tokens.
//
// Every other SketchUp style spelling is refused by the host with
// `vscurrent.style_not_implemented`; the panel must never offer one.

import assert from 'node:assert/strict';
import test from 'node:test';

import {
  DEFAULT_GUIDE_COLOR,
  DEFAULT_GUIDE_DASHED,
  STYLE_TOKENS,
  guideStyleColorCommand,
  guideStyleDashCommand,
  guideStyleHex,
  isStyleToken,
  parseGuideStyleHex,
  styleCommand,
  styleLabelKey,
} from '../src/domains/concept/styles.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('the style tokens are the two real body display tokens', () => {
  assert.deepEqual([...STYLE_TOKENS], ['WIREFRAME', 'SHADED']);
  assert.equal(isStyleToken('WIREFRAME'), true);
  assert.equal(isStyleToken('SHADED'), true);
  for (const refused of ['REALISTIC', 'CONCEPTUAL', 'XRAY', '', null, 1]) {
    assert.equal(isStyleToken(refused), false, String(refused));
  }
});

test('each token dispatches the existing VSCURRENT selector', () => {
  assert.equal(styleCommand('WIREFRAME'), 'VSCURRENT WIREFRAME');
  assert.equal(styleCommand('SHADED'), 'VSCURRENT SHADED');
});

test('each token has its own label key', () => {
  assert.equal(styleLabelKey('WIREFRAME'), 'concept.styles.wireframe');
  assert.equal(styleLabelKey('SHADED'), 'concept.styles.shaded');
});

test('the guide style commands match the ADR-0101 grammar', () => {
  assert.equal(guideStyleColorCommand([10, 20, 30]), 'GUIDE STYLE COLOR 10 20 30');
  assert.equal(guideStyleColorCommand([-1, 300, Number.NaN]), 'GUIDE STYLE COLOR 0 255 0');
  assert.equal(guideStyleDashCommand(true), 'GUIDE STYLE DASH ON');
  assert.equal(guideStyleDashCommand(false), 'GUIDE STYLE DASH OFF');
});

test('the colour input round-trips through #rrggbb', () => {
  assert.equal(guideStyleHex(DEFAULT_GUIDE_COLOR), '#3373d9');
  assert.deepEqual(parseGuideStyleHex('#3373d9'), [51, 115, 217]);
  assert.deepEqual(parseGuideStyleHex('#000000'), [0, 0, 0]);
  assert.equal(parseGuideStyleHex('#fff'), null);
  assert.equal(parseGuideStyleHex('3373d9'), null);
  assert.equal(parseGuideStyleHex('#zzzzzz'), null);
});

test('the documented guide default is the old overlay constant', () => {
  assert.deepEqual([...DEFAULT_GUIDE_COLOR], [51, 115, 217]);
  assert.equal(DEFAULT_GUIDE_DASHED, true);
});

test('the styles panel dispatches only admitted lines verbatim', () => {
  const lines = [
    ...STYLE_TOKENS.map(styleCommand),
    guideStyleColorCommand([10, 20, 30]),
    guideStyleDashCommand(true),
    guideStyleDashCommand(false),
    'EDGES',
    'EDGECOLOR 255 128 0',
    'EDGECOLOR DEFAULT',
  ];
  for (const line of lines) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
});

test('the Styles panel dispatches the two tokens, guide style and edge writes', async () => {
  const source = await readModule('domains/concept/StylesPanel.tsx');
  const helper = await readModule('domains/concept/styles-panel.ts');
  // The two real VSCURRENT tokens and the shared guide style helpers.
  assert.match(source, /styleCommand\(token\)/);
  assert.match(source, /guideStyleColorCommand\(rgb\)/);
  assert.match(source, /guideStyleDashCommand\(!guideDashed\)/);
  // Edge writes: the toggle, the inline sRGB template and the default reset.
  assert.match(source, /shell\.runCommand\('EDGES'\)/);
  assert.match(source, /shell\.runCommand\(edgeColorCommand\(rgb\)\)/);
  assert.match(helper, /return `EDGECOLOR \$\{edgeChannel\(color\[0\]\)\} \$\{edgeChannel\(color\[1\]\)\} \$\{edgeChannel\(color\[2\]\)\}`/);
  assert.match(source, /shell\.runCommand\('EDGECOLOR DEFAULT'\)/);
  // All four affordances ask the shared gates.
  assert.match(source, /shell\.canCommand\('VSCURRENT'\)/);
  assert.match(source, /shell\.canCommand\('GUIDE'\)/);
  assert.match(source, /shell\.canCommand\('EDGES'\)/);
  assert.match(source, /shell\.canCommand\('EDGECOLOR'\)/);
  // The theme toggle is mounted in the same body.
  assert.match(source, /<ThemeToggle \/>/);
  // The tray body itself is only the thin wrapper.
  const body = await readModule('domains/ui/tray-bodies.tsx');
  assert.match(body, /export function StylesBody\(\) \{\n  return <StylesPanel \/>;\n\}/);
  assert.doesNotMatch(body, /VSCURRENT|EDGECOLOR|GUIDE STYLE/);
});
