// Mechanical status-bar contract: two real document chips (stored length unit
// and selected-object count) render only in the mechanical profile, reuse the
// existing catalogs, and never invent a value. The profile stylesheet's rules
// stay scoped, neutral and self-contained, and the shared bar geometry is
// inherited unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mechanicalEditingStatusKey, namedLengthUnitLabel } from '../src/domains/mechanical/status-facts.ts';
import { selectionCount } from '../src/cad/selection-wire.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CSS_PATH = 'domains/mechanical/mechanical-status.css';
const SCOPE = ':root[data-domain="mechanical"]';
const BANNED = /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i;

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockBetween(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  assert.ok(start > 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
}

test('the unit chip shows only a named stored length token', () => {
  const expected = { mm: 'MM', cm: 'CM', m: 'M', in: 'IN', ft: 'FT' };
  for (const [token, label] of Object.entries(expected)) {
    assert.equal(namedLengthUnitLabel(token), label, token);
  }
  // The untyped `drawing` token, a missing block or an unknown value yields no
  // chip; no millimetre system is assumed in their place.
  for (const status of [
    null,
    undefined,
    {},
    { units: null },
    { units: {} },
    { units: { lengthUnit: 'drawing' } },
    { units: { lengthUnit: null } },
    { units: { lengthUnit: '' } },
    { units: { lengthUnit: 'mmgs' } },
    { units: { lengthUnit: 'MM' } },
    { units: { lengthUnit: 1 } },
    { units: { lengthUnit: 'toString' } },
  ]) {
    assert.equal(namedLengthUnitLabel(status?.units?.lengthUnit), null, JSON.stringify(status));
  }
});

test('the selection chip reads only a positive count from the shared rule', () => {
  const countOf = status => selectionCount(status?.selection);
  assert.equal(countOf({ selection: { count: 1 } }), 1);
  assert.equal(countOf({ selection: { count: 7 } }), 7);
  for (const selection of [
    { count: 0 },
    { count: -1 },
    { count: 1.5 },
    { count: '2' },
    { count: true },
    {},
    null,
  ]) {
    assert.equal(selectionCount(selection), 0, JSON.stringify(selection));
  }
  for (const status of [null, undefined, {}]) {
    assert.equal(countOf(status), 0);
  }
});

test('the mechanical status bar renders the two real chips only in the mechanical profile', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("import '../domains/mechanical/mechanical-status.css';"), 'stylesheet side-effect import');
  assert.ok(source.includes("from '../domains/mechanical/status-facts.ts'"));
  assert.ok(source.includes("import { selectionCount } from '../cad/selection-wire.ts';"));
  assert.ok(source.includes("const mechanical = currentDomain(shell.status) === 'mechanical';"));
  assert.ok(source.includes('namedLengthUnitLabel(shell.status?.units?.lengthUnit)'));
  assert.ok(source.includes('selectionCount(shell.status?.selection)'));
  assert.ok(source.includes('const mechanicalUnits = mechanical'));
  assert.ok(source.includes('const mechanicalSelected = mechanical ? selectionCount(shell.status?.selection) : 0;'));
  assert.ok(source.includes('{mechanicalUnits !== null ? ('));
  assert.ok(source.includes('{mechanicalSelected > 0 ? ('));
  assert.ok(source.includes('className="statusbar__mech-chip statusbar__mech-unit"'));
  assert.ok(source.includes('className="statusbar__mech-chip statusbar__mech-selection"'));
  assert.ok(source.includes("title={`${t('options.field.drawingUnit')}: ${mechanicalUnits}`}"));
  assert.ok(source.includes("aria-label={`${t('options.field.drawingUnit')}: ${mechanicalUnits}`}"));
  assert.ok(source.includes("title={t('properties.selected_count', { count: mechanicalSelected })}"));
  assert.ok(source.includes("aria-label={t('properties.selected_count', { count: mechanicalSelected })}"));
  assert.ok(source.includes('aria-live="polite"'));

  // Flow order: after the view-mode cell, before the drafting group and the
  // active-tool chip; the existing left-anchor order is untouched.
  const view = source.indexOf('className="statusbar__view-mode"');
  const unit = source.indexOf('className="statusbar__mech-chip statusbar__mech-unit"');
  const selection = source.indexOf('className="statusbar__mech-chip statusbar__mech-selection"');
  const drafting = source.indexOf('className="statusbar__group" role="group"');
  const tool = source.indexOf('className="statusbar__tool"');
  assert.ok(view > 0 && unit > view && unit < selection, 'unit then selection after view mode');
  assert.ok(selection < drafting, 'the mechanical chips sit before the drafting group');
  assert.ok(drafting < tool, 'the drafting group still precedes the tool chip');
});

test('the mechanical chips are read-only outputs placed in normal layout flow', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  const block = blockBetween(
    bar,
    'className="statusbar__mech-chip statusbar__mech-unit"',
    '<div className="statusbar__group" role="group"',
  );
  const chipStart = bar.lastIndexOf('<output', bar.indexOf('className="statusbar__mech-chip statusbar__mech-unit"'));
  const chips = bar.slice(chipStart, bar.indexOf('<div className="statusbar__group" role="group"', chipStart));
  assert.ok(block.includes('</output>'));
  assert.ok(chips.includes('statusbar__mech-unit'));
  assert.ok(chips.includes('statusbar__mech-selection'));
  assert.ok(!chips.includes('<button'), 'the chips never add a button');
  assert.ok(!chips.includes('<input'), 'the chips never add an input');
  assert.ok(!chips.includes('onClick'), 'the chips dispatch no click action');
  assert.ok(!chips.includes('contentEditable'));
  assert.ok(chips.indexOf('statusbar__mech-unit') < chips.indexOf('statusbar__mech-selection'));
});

test('the chips add no IPC, storage, command or local state', async () => {
  const facts = await readModule('domains/mechanical/status-facts.ts');
  for (const source of [facts]) {
    assert.doesNotMatch(source, /@tauri-apps|\binvoke\s*\(|\blocalStorage\b|\bsessionStorage\b|\bindexedDB\b|\bfetch\s*\(|XMLHttpRequest|WebSocket/);
  }
  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(bar.includes("import { selectionCount } from '../cad/selection-wire.ts';"));
  assert.ok(bar.includes('selectionCount(shell.status?.selection)'));
  const chips = blockBetween(
    bar,
    '{mechanicalUnits !== null ? (',
    '<div className="statusbar__group" role="group"',
  );
  assert.doesNotMatch(chips, /\brunCommand\b|\binvoke\b|\blocalStorage\b|\bsessionStorage\b|\buseState\b|\bfetch\s*\(/);
});

test('the chips reuse existing catalog keys in both locales and only add the Simplified Interface label', async () => {
  for (const locale of [zh, en]) {
    assert.equal(typeof locale['options.field.drawingUnit'], 'string');
    assert.ok(locale['options.field.drawingUnit'].trim().length > 0);
    assert.equal(typeof locale['properties.selected_count'], 'string');
    assert.ok(locale['properties.selected_count'].includes('{count}'));
    assert.equal(typeof locale['units.unknown'], 'string');
    assert.ok(locale['units.unknown'].trim().length > 0);
    // The Simplified Interface chip reuses the View menu's label key instead
    // of adding a status-bar-only key.
    assert.equal(typeof locale['mechanical.menu.simplified_interface'], 'string');
    assert.ok(locale['mechanical.menu.simplified_interface'].trim().length > 0);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const bar = await readModule('components/StatusBar.tsx');
  const chips = blockBetween(
    bar,
    '{mechanicalUnits !== null ? (',
    '<div className="statusbar__group" role="group"',
  );
  const keys = new Set([...chips.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]));
  assert.deepEqual(
    [...keys].sort(),
    ['mechanical.menu.simplified_interface', 'options.field.drawingUnit', 'properties.selected_count'],
    'the mechanical chips add no catalog key beyond the Simplified Interface chip label reused from the View menu',
  );
});

test('the editing context word follows the mechanical document kind', async () => {
  assert.equal(mechanicalEditingStatusKey('part'), 'mechanical.status.editing_part');
  assert.equal(mechanicalEditingStatusKey('assembly'), 'mechanical.status.editing_assembly');
  assert.equal(mechanicalEditingStatusKey('drawing'), 'mechanical.status.editing_drawing');
  for (const value of [undefined, null, '', 'sheet', 'PART', 'Assembly', 1, {}, []]) {
    assert.equal(
      mechanicalEditingStatusKey(value),
      'mechanical.status.editing_part',
      `${String(value)} keeps the legacy Editing Part word`,
    );
  }
  assert.equal(zh['mechanical.status.editing_part'], '编辑零件');
  assert.equal(en['mechanical.status.editing_part'], 'Editing Part');
  assert.equal(zh['mechanical.status.editing_assembly'], '编辑装配体');
  assert.equal(en['mechanical.status.editing_assembly'], 'Editing Assembly');
  assert.equal(zh['mechanical.status.editing_drawing'], '编辑工程图');
  assert.equal(en['mechanical.status.editing_drawing'], 'Editing Drawing');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(
    bar.includes("import { mechanicalEditingStatusKey, namedLengthUnitLabel } from '../domains/mechanical/status-facts.ts';"),
    'the status bar reads the editing-context key from the shared fact helper',
  );
  assert.ok(bar.includes('const mechanicalEditingKey = mechanical'));
  assert.ok(bar.includes('? mechanicalEditingStatusKey(shell.status?.documentKind)'));
  assert.ok(bar.includes(": 'status.ready';"));
  assert.ok(bar.includes('? t(mechanicalEditingKey)'));
  assert.equal(
    bar.includes("t(mechanical ? 'mechanical.status.editing_part' : 'status.ready')"),
    false,
    'the editing context is no longer hardcoded to part',
  );
});

test('every mechanical status rule is scoped and self-contained', async () => {
  const css = await readModule(CSS_PATH);
  const parsed = rules(css);
  assert.ok(parsed.length >= 20, `expected the full status coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  const clean = stripComments(css);
  assert.ok(!/^\s*:root\s*\{/m.test(clean), 'no bare :root block');
  assert.doesNotMatch(clean, /@(media|supports|import|font-face|keyframes|layer)\b/, 'no escaping at-rules');
  assert.doesNotMatch(css, BANNED, 'no brand, external asset or development copy');
  assert.doesNotMatch(clean, /https?:|url\(|data:image/i, 'no external resource');
  assert.doesNotMatch(clean, /\.statusbar\s*\{[^}]*display\s*:\s*none/, 'never hides real controls');
});

test('the status bar keeps the shared 26px row and changes no shared stylesheet', async () => {
  const css = await readModule(CSS_PATH);
  const parsed = rules(css);
  const bar = parsed.find(rule => rule.selector === `${SCOPE} .statusbar`);
  assert.ok(bar, 'the scoped status bar rule exists');
  assert.ok(!/height\s*:/.test(bar.body), 'the mechanical sheet does not set the bar height');
  assert.ok(bar.body.includes('background: var(--mech-status-bg);'));
  assert.ok(bar.body.includes('border-top: 1px solid var(--mech-status-rule);'));
  assert.ok(bar.body.includes('color: var(--mech-status-ink-dim);'));
  assert.doesNotMatch(css, /--chrome|--height|--statusbar-height/i);
  const shared = await readModule('style.css');
  const start = shared.indexOf('.statusbar {');
  assert.ok(start > 0);
  const sharedRule = shared.slice(start, shared.indexOf('}', start));
  assert.ok(sharedRule.includes('height: 26px;'), 'the shared 26px row is unchanged');
});

test('the readout chips share one neutral surface and the drafting toggles use a quiet blue active state', async () => {
  const css = await readModule(CSS_PATH);
  const parsed = rules(css);
  const chipRule = parsed.find(rule => rule.selector.includes(`${SCOPE} .statusbar__mech-chip`) && rule.body.includes('border: 1px solid'));
  assert.ok(chipRule, 'the chip surface rule exists');
  for (const className of [
    'statusbar__coords',
    'statusbar__space',
    'statusbar__grip',
    'statusbar__view-mode',
    'statusbar__scale',
    'statusbar__mech-chip',
  ]) {
    assert.ok(chipRule.selector.includes(`${SCOPE} .${className}`), `the unified chip surface covers .${className}`);
  }
  const on = parsed.find(rule => rule.selector === `${SCOPE} .statusbar .status-toggle.is-on`);
  assert.ok(on, 'the scoped active toggle rule exists');
  assert.ok(on.body.includes('background: var(--mech-status-on-bg);'));
  assert.ok(on.body.includes('border-color: var(--mech-status-on-border);'));
  assert.ok(on.body.includes('color: var(--mech-status-on-ink);'));
  assert.doesNotMatch(css, /var\(--on\)|var\(--accent|var\(--danger\)|#9d2f2f/i, 'no red accent in the mechanical status bar');
  const off = parsed.find(rule => rule.selector === `${SCOPE} .statusbar .status-toggle`);
  assert.ok(off);
  assert.ok(off.body.includes('background: var(--mech-status-chip);'));
  assert.ok(off.body.includes('border-color: var(--mech-status-border);'));
  assert.ok(parsed.some(rule => rule.selector === `${SCOPE} .statusbar .status-toggle.is-on:hover:not(:disabled)`));
  const disabled = parsed.find(rule => rule.selector.includes(`${SCOPE} .statusbar .status-toggle:disabled`) && rule.body.includes('color: var(--mech-status-disabled);'));
  assert.ok(disabled, 'the disabled state stays visually distinct');
  // Active and off readouts are not the same colours.
  const unified = parsed.find(rule =>
    rule.selector.split(',').map(part => part.trim()).includes(`${SCOPE} .statusbar__coords`));
  assert.ok(unified);
  assert.ok(unified.body.includes('background: var(--mech-status-chip);'));
});

test('the mechanical chip labels are short and accessible without new copy', async () => {
  const css = await readModule(CSS_PATH);
  const parsed = rules(css);
  const chip = parsed.find(rule => rule.selector === `${SCOPE} .statusbar__mech-chip`);
  assert.ok(chip);
  assert.ok(chip.body.includes('display: inline-flex;'));
  assert.ok(chip.body.includes('flex: 0 0 auto;'));
  assert.ok(chip.body.includes('height: 20px;'));
  assert.ok(chip.body.includes('max-width: 24ch;'));
  assert.ok(chip.body.includes('overflow: hidden;'));
  assert.ok(chip.body.includes('white-space: nowrap;'));
});

test('the compact layout keeps both mechanical chips visible', async () => {
  const css = await readModule(CSS_PATH);
  const parsed = rules(css);
  const mobile = parsed.filter(rule => rule.selector.startsWith(`${SCOPE}[data-layout="mobile"]`));
  assert.ok(mobile.length >= 2, 'the compact layout has its own scoped rules');
  for (const rule of mobile) assert.ok(!/display\s*:\s*none/.test(rule.body));
  const compactChip = mobile.find(rule => rule.selector.endsWith('.statusbar__mech-chip'));
  assert.ok(compactChip, 'the compact chip rule exists');
  assert.ok(compactChip.body.includes('max-width: 16ch;'));
  assert.ok(compactChip.body.includes('padding: 0 5px;'));
});

test('the new status files stay within the code-file size gate', async () => {
  for (const name of [
    'components/StatusBar.tsx',
    'domains/mechanical/status-facts.ts',
    'domains/mechanical/mechanical-status.css',
  ]) {
    const source = await readModule(name);
    const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
