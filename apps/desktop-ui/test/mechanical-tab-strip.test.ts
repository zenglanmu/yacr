// Mechanical CommandManager tab strip.
//
// The reference puts a 23px strip of plain text tabs under the panel band:
// inactive tabs are grey, the active tab takes the band fill and stitches over
// the strip's upper rule. The shared renderer still supplies the tab glyph and
// the shared bar geometry tokens stay untouched; these checks pin the local CSS
// override so a later edit cannot leak it into the other profiles or hide icons
// outside the strip.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';

const CSS = 'domains/mechanical/mechanical-chrome.css';
const REGISTER = 'domains/mechanical/register.ts';
const BAND_TSX = 'domains/ui/DomainRibbonBand.tsx';
const SCOPE = ':root[data-domain="mechanical"]';
const BAND = `${SCOPE} .domain-ribbon--tabs-below`;
const TAB = `${BAND} .ribbon-tab`;
const STRIP = `${BAND} .ribbon__tabs`;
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

function blockFor(css, selector) {
  const found = rules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('mechanical CommandManager tabs are text-only and hide their glyph inside the strip', async () => {
  const css = await readModule(CSS);
  const iconRule = `${TAB} > .icon`;
  assert.equal(blockFor(css, iconRule).trim(), 'display: none;');

  // No other element's icon disappears: the menu row, the quick-access row,
  // the band buttons, the view toolbar and the heads-up row keep their glyphs.
  const hidden = rules(css).filter(rule => /display:\s*none/.test(rule.body));
  const iconHides = hidden.filter(rule => /(^|[\s>])\.icon\b/.test(rule.selector));
  assert.deepEqual(iconHides.map(rule => rule.selector), [iconRule], 'the tab glyph is the only icon hidden');

  // The label text is not hidden or clipped; the shared renderer still emits it
  // beside the conditional glyph and the button keeps its click behaviour.
  assert.ok(!hidden.some(rule => rule.selector.includes(TAB) && !rule.selector.endsWith('.icon')),
    'no tab label or tab button is hidden');
  const tsx = await readModule(BAND_TSX);
  assert.ok(tsx.includes('{entry.icon ? <Icon name={entry.icon as IconName} size={14} /> : null}'));
  assert.ok(tsx.includes('<span>{tabLabel(t, entry)}</span>'));
  assert.ok(tsx.includes('onClick={() => { setOpenMenu(null); setActiveId(entry.id); }}'));
});

test('the strip is explicitly 23px and the shared ribbon geometry stays untouched', async () => {
  const css = await readModule(CSS);
  const strip = blockFor(css, STRIP);
  assert.ok(strip.includes('height: 23px;'));

  const clean = stripComments(css);
  for (const token of ['--ribbon-h', '--ribbon-bar-h', '--navrail-w']) {
    assert.ok(!clean.includes(token), `${token} stays with the shared shell`);
  }
  assert.ok(!/--ribbon-[a-z0-9-]+\s*:/.test(clean), 'no shared ribbon token is redefined');
  assert.ok(!/--navrail-w\s*:/.test(clean), 'no shared navrail token is redefined');

  const strips = rules(css).filter(rule => /\.ribbon__tabs(?![-\w])/.test(rule.selector));
  assert.deepEqual(strips.map(rule => rule.selector), [STRIP], 'the strip height override has one mechanical-scoped home');
  assert.ok(!/height\s*:/.test(blockFor(css, BAND)), 'the band root keeps its inherited box');
});

test('tab fills, separators, states and the upward active stitch are preserved', async () => {
  const css = await readModule(CSS);
  const root = blockFor(css, SCOPE);
  assert.ok(root.includes('--mech-band: #f7f7f7;'));
  assert.ok(root.includes('--mech-strip: #d4d4d4;'));
  assert.ok(root.includes('--mech-rule: #838383;'));
  assert.ok(root.includes('--mech-tab-hover: #c6c6c6;'));

  const strip = blockFor(css, STRIP);
  assert.ok(strip.includes('background: var(--mech-strip);'));
  assert.ok(strip.includes('border-top: 1px solid var(--mech-rule);'));
  assert.ok(strip.includes('border-bottom: 1px solid var(--mech-rule);'));

  const tab = blockFor(css, TAB);
  assert.ok(tab.includes('padding: 0 12px;'));
  assert.ok(tab.includes('font-size: 11.5px;'));
  assert.ok(tab.includes('background: transparent;'));
  assert.ok(tab.includes('color: var(--mech-ink);'));

  const separator = blockFor(css, `${TAB} + .ribbon-tab`);
  assert.ok(separator.includes('border-left: 1px solid var(--mech-rule);'));

  const hover = blockFor(css, `${TAB}:hover:not(.is-active)`);
  assert.ok(hover.includes('background: var(--mech-tab-hover);'));
  assert.ok(hover.includes('color: var(--mech-ink);'));
  const pressed = blockFor(css, `${TAB}:active:not(.is-active)`);
  assert.ok(pressed.includes('background: var(--mech-pressed);'));
  const focus = blockFor(css, `${TAB}:focus-visible`);
  assert.ok(focus.includes('outline: 1px solid var(--focus);'));
  assert.ok(focus.includes('outline-offset: -3px;'));

  const active = blockFor(css, `${TAB}.is-active`);
  assert.ok(active.includes('position: relative;'));
  assert.ok(active.includes('background: var(--mech-band);'));
  assert.ok(active.includes('box-shadow: none;'));
  assert.ok(active.includes('color: var(--mech-ink);'));

  const stitch = blockFor(css, `${TAB}.is-active::after`);
  assert.ok(stitch.includes("content: '';"));
  assert.ok(stitch.includes('position: absolute;'));
  assert.ok(stitch.includes('top: -1px;'));
  assert.ok(stitch.includes('right: 0;'));
  assert.ok(stitch.includes('left: 0;'));
  assert.ok(stitch.includes('height: 1px;'));
  assert.ok(stitch.includes('background: var(--mech-band);'));
  assert.ok(stitch.includes('pointer-events: none;'));

  const band = blockFor(css, BAND);
  assert.ok(band.includes('background: var(--mech-band);'));
  assert.ok(band.includes('border-bottom-color: transparent;'));
});

test('the tab strip refinement is presentation-only CSS with no new command, IPC, brand or asset', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  assert.doesNotMatch(css, BANNED, 'no brand copy, external asset, data image, or working note');
  assert.ok(!/https?:|@import|url\(|data:image/i.test(clean), 'no external resource references');
  assert.ok(
    !/\b(cad_|runCommand|dispatchEvent|addEventListener|onclick|invoke|fetch|window\.|document\.|@tauri-apps)\b/.test(clean),
    'no command, IPC or script hook',
  );
  assert.ok(!/@(media|supports|import|font-face|keyframes|layer)\b/.test(clean), 'no at-rules that escape the scope');

  const register = await readModule(REGISTER);
  assert.ok(register.includes("import './mechanical-chrome.css';"));
  const tsx = await readModule(BAND_TSX);
  assert.ok(tsx.includes("tabsPosition === 'below'"), 'the below-band placement remains the only CSS hook');
});

test('every tab-strip rule stays under the mechanical below-band scope', async () => {
  const css = await readModule(CSS);
  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  const stripRules = rules(css).filter(rule => /\.(ribbon-tab|ribbon__tabs)(?![-\w])/.test(rule.selector));
  assert.ok(stripRules.length >= 8, `expected the full tab strip state coverage, got ${stripRules.length} rules`);
  for (const rule of stripRules) {
    assert.ok(rule.selector.startsWith(`${BAND} `), `tab rule outside the below-band strip: ${rule.selector}`);
  }
});

test('the stylesheet and this suite stay within the file-size gate', async () => {
  const css = await readModule(CSS);
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  const cssLines = physicalLines(css);
  assert.ok(cssLines > 0 && cssLines <= 1000, `mechanical-chrome.css has ${cssLines} lines`);
  assert.ok(physicalLines(suite) <= 1000, 'this suite stays under the 1000-line ceiling');
});
