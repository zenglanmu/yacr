// Contracts for the shared chrome icon set's multicolor artwork.
//
// The chrome glyphs live in the same `P` map as the BIM color set and are all
// rendered through the one `Icon` component. These tests pin the look and the
// API: every glyph carries its own explicit palette (at least two colors, no
// `currentColor`, no external image), the name roster stays complete, and the
// icon call sites around the application still resolve to real entries.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule, readAppSource } from './helpers.ts';

// The shared chrome names converted from the old monochrome line set. Kept as
// one list so a deleted, renamed, or accidentally single-color entry fails here
// instead of silently falling back to `dot`.
const CHROME_ICONS = [
  'app', 'new', 'open', 'save',
  'export', 'undo', 'redo', 'fit',
  'zoomIn', 'zoomOut', 'zoomWindow', 'zoomPrevious',
  'pan', 'orbit', 'view', 'viewTop',
  'viewBottom', 'viewFront', 'viewBack', 'viewLeft',
  'viewRight', 'viewIsometric', 'grid', 'axes',
  'snap', 'line', 'xline', 'ray',
  'circle', 'arc', 'move', 'pushPull',
  'copy', 'trim', 'extend', 'rotate',
  'scale', 'mirror', 'offset', 'chamfer',
  'fillet', 'arrayrect', 'arraypolar', 'align',
  'stretch', 'erase', 'explode', 'matchprop',
  'distance', 'dimlinear', 'dimaligned', 'dimradius',
  'dimdiameter', 'dimcenter', 'dimangular', 'dimordinate',
  'dimbaseline', 'dimcontinue', 'dimrotated', 'dimspace',
  'polyline', 'rectang', 'ellipse', 'polygon',
  'hatch', 'text', 'font', 'mtext',
  'mleader', 'point', 'spline', 'angle',
  'area', 'layers', 'bim', 'filter',
  'properties', 'select', 'selectAll', 'clearSelection',
  'diagnostics', 'audit', 'recover', 'report',
  'plugins', 'record', 'sql', 'swap',
  'info', 'list', 'draworder', 'count',
  'massprop', 'group', 'table', 'cut',
  'paste', 'reference', 'settings', 'search',
  'close', 'plus', 'minus', 'chevronDown',
  'chevronUp', 'chevronRight', 'chevronLeft', 'launcher',
  'cleanScreen', 'terminal', 'palette', 'clipboard',
  'language', 'sun', 'moon', 'home',
  'printer', 'image', 'more', 'menu',
  'start', 'drawing', 'pin', 'dock',
  'alert', 'spinner', 'refresh', 'check',
  'dot', 'eye', 'eyeOff', 'lightbulb',
  'lightbulbOff', 'snowflake', 'lock', 'unlock',
  'pencil', 'trash', 'sparkles',
];

// Call sites spread across the shell regions that must keep resolving after
// the color rewrite (the same literal names the chrome renders).
const PREVALENT_ICONS = [
  'app', 'new', 'open', 'save', 'export', 'undo', 'redo', 'close',
  'chevronDown', 'eye', 'lock', 'search', 'settings', 'zoomIn', 'pan',
  'select', 'trash', 'check', 'info', 'list', 'home', 'menu', 'plus', 'minus',
];

function mapBody(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return map[1];
}

// One entry per top-level key in `P`, tolerating glyphs spread over several
// lines. Prose comments are dropped first so palette notes are not glyph paint.
function entriesOf(body) {
  const code = body
    .replace(/^\s*\/\/[^\n]*$/gm, '')
    .replace(/\/\*[\s\S]*?\*\//g, '');
  const starts = [...code.matchAll(/^  ([A-Za-z][A-Za-z0-9]*):/gm)];
  const entries = new Map();
  starts.forEach((match, index) => {
    const end = index + 1 < starts.length ? starts[index + 1].index : code.length;
    entries.set(match[1], code.slice(match.index, end));
  });
  return entries;
}

test('the shared chrome color roster is complete in the Icon map', async () => {
  const source = await readModule('icons.tsx');
  assert.match(source, /export type IconName = keyof typeof P;/);
  const entries = entriesOf(mapBody(source));
  assert.equal(new Set(CHROME_ICONS).size, CHROME_ICONS.length, 'chrome names are unique');
  assert.equal(CHROME_ICONS.length, 139, 'the shared chrome roster keeps every glyph');
  for (const name of CHROME_ICONS) {
    assert.ok(entries.has(name), `${name} must be a key of the Icon map`);
  }
  assert.ok(entries.has('dot'), 'the unknown-name fallback glyph stays present');
  // Every top-level key is a unique entry, and the roster is a subset of them.
  const names = [...entries.keys()];
  assert.equal(new Set(names).size, names.length, 'Icon map keys are unique');
  assert.ok(names.length >= CHROME_ICONS.length, 'BIM color names stay alongside chrome names');
});

test('every chrome glyph is explicit multicolor inline vector art', async () => {
  const source = await readModule('icons.tsx');
  const entries = entriesOf(mapBody(source));
  for (const name of CHROME_ICONS) {
    const glyph = entries.get(name);
    assert.ok(glyph, `${name} must exist`);
    const colors = new Set(glyph.match(/#[0-9a-fA-F]{6}/g) ?? []);
    assert.ok(colors.size >= 2, `${name} needs at least two explicit colors`);
    assert.match(glyph, /(?:fill|stroke)="#[0-9a-fA-F]{6}"/, `${name} sets an explicit paint`);
    assert.equal(glyph.includes('currentColor'), false, `${name} must not fall back to text color`);
    assert.equal(/url\(|<image\b|href=|https?:|data:/i.test(glyph), false,
      `${name} uses inline vector primitives only`);
  }
  assert.equal(/<image\b|<img\b/i.test(source), false, 'icons.tsx embeds no raster art');
  // Every painted element is explicit, or sits inside a group that declares an
  // explicit stroke (the multileader's text strokes use that shared group).
  for (const name of CHROME_ICONS) {
    const glyph = entries.get(name);
    const bare = glyph.replace(/<g\b[^>]*stroke="#[0-9a-fA-F]{6}"[^>]*>[\s\S]*?<\/g>/g, '');
    for (const tag of bare.matchAll(/<(?:path|rect|circle|ellipse)\b[^>]*>/g)) {
      assert.match(tag[0], /(?:fill|stroke)="#[0-9a-fA-F]{6}"/, `${name} element needs explicit paint: ${tag[0]}`);
    }
    // Small-icon legibility: hard-coded strokes stay at least 1.2 grid units.
    for (const width of glyph.matchAll(/strokeWidth="([\d.]+)"/g)) {
      assert.ok(Number(width[1]) >= 1.2, `${name} stroke ${width[1]} is too thin for 16px`);
    }
  }
});

test('the Icon component keeps its public API and dot fallback', async () => {
  const source = await readModule('icons.tsx');
  assert.match(source, /export interface IconProps extends Omit<SVGProps<SVGSVGElement>, 'name' \| 'title'>/);
  assert.match(source, /readonly name: IconName;/);
  assert.match(source, /readonly size\?: number;/);
  assert.match(source, /readonly title\?: string;/);
  assert.match(source, /export function Icon\(\{ name, size = 20, className, title, \.\.\.rest \}: IconProps\)/);
  assert.match(source, /const paths: ReactNode = P\[name\] \?\? P\.dot;/);
  assert.match(source, /viewBox="0 0 24 24"/);
  assert.match(source, /strokeWidth="1\.6"/);
  assert.match(source, /strokeLinecap="round"/);
  assert.match(source, /strokeLinejoin="round"/);
  assert.equal((source.match(/export function Icon\b/g) ?? []).length, 1, 'Icon stays the single entry point');
});

test('prevalent chrome icon call sites still resolve in the Icon map', async () => {
  const entries = entriesOf(mapBody(await readModule('icons.tsx')));
  const app = await readAppSource();
  const used = new Set();
  for (const match of app.matchAll(/<Icon\b[^>]*\bname=(?:"([A-Za-z][A-Za-z0-9]*)"|'([A-Za-z][A-Za-z0-9]*)')/g)) {
    used.add(match[1] ?? match[2]);
  }
  for (const match of app.matchAll(/\bicon:\s*'([A-Za-z][A-Za-z0-9]*)'/g)) used.add(match[1]);
  for (const match of app.matchAll(/\bicon="([A-Za-z][A-Za-z0-9]*)"/g)) used.add(match[1]);
  assert.ok(used.size >= 100, 'the shell still wires many icon names');
  const missing = [...used].filter(name => !entries.has(name));
  assert.deepEqual(missing, [], 'every literal icon name resolves in the shared map');
  for (const name of PREVALENT_ICONS) {
    assert.ok(used.has(name), `${name} stays wired to a chrome call site`);
    assert.ok(entries.has(name), `${name} stays a real Icon map entry`);
  }
});
