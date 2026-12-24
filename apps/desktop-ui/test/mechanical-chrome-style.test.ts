// Mechanical chrome stylesheet scope and structure.
//
// The mechanical profile gets its own light tool shell: menu row, CommandManager
// panel band with the tab strip below it, and the floating view toolbar. The
// stylesheet is imported for its side effect by `register.ts`; every rule must
// stay inside the mechanical scope, the shared band geometry must not be
// touched, and the sheet must carry no external asset, brand copy, or command
// behaviour. Plain source checks: no DOM library, no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';

const CSS = 'domains/mechanical/mechanical-chrome.css';
const REGISTER = 'domains/mechanical/register.ts';
const SCOPE = ':root[data-domain="mechanical"]';
const BAND = `${SCOPE} .domain-ribbon--tabs-below`;
const TOP = `${SCOPE} .shell >`;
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

test('the mechanical registration imports the chrome stylesheet for its side effect', async () => {
  const register = await readModule(REGISTER);
  assert.ok(register.includes("import './mechanical-chrome.css';"), 'register.ts keeps the side-effect import');
  assert.doesNotMatch(register, /from '\.\/mechanical-chrome\.css'/, 'the stylesheet has no named exports');
  const css = await readModule(CSS);
  assert.ok(css.trim().length > 0, 'the stylesheet is not empty');
});

test('every rule is scoped to the mechanical profile', async () => {
  const css = await readModule(CSS);
  const parsed = rules(css);
  assert.ok(parsed.length > 20, `expected the full shell coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  const clean = stripComments(css);
  assert.ok(!/^\s*:root\s*\{/m.test(clean), 'no bare :root block');
  assert.ok(!/(^|\})\s*(html|body|\*)\b/m.test(clean), 'no element-wide roots');
  assert.doesNotMatch(clean, /@(media|supports|import|font-face|keyframes|layer)\b/, 'no at-rules that escape the scope');
});

test('the tab strip sits below the band and its active tab opens upward', async () => {
  const css = await readModule(CSS);

  // The root keeps its hairline width but not its colour: the strip now paints
  // the region's bottom edge, so the chrome height does not change.
  const root = blockFor(css, BAND);
  assert.ok(root.includes('background: var(--mech-band);'));
  assert.ok(root.includes('border-bottom-color: transparent;'));
  assert.ok(!/border-bottom\s*:/.test(root), 'the root border keeps its shared width');

  const strip = blockFor(css, `${BAND} .ribbon__tabs`);
  assert.ok(strip.includes('height: 23px;'), 'the strip row takes the reference 23px height');
  assert.ok(strip.includes('background: var(--mech-strip);'));
  assert.ok(strip.includes('border-top: 1px solid var(--mech-rule);'));
  assert.ok(strip.includes('border-bottom: 1px solid var(--mech-rule);'));

  const active = blockFor(css, `${BAND} .ribbon-tab.is-active`);
  assert.ok(active.includes('background: var(--mech-band);'));
  const stitch = blockFor(css, `${BAND} .ribbon-tab.is-active::after`);
  assert.ok(stitch.includes('top: -1px;'), 'the active tab covers the strip upper rule');
  assert.ok(stitch.includes('background: var(--mech-band);'));

  const clean = stripComments(css);
  for (const rule of rules(css)) {
    if (!rule.selector.startsWith(BAND)) continue;
    assert.ok(!/\border\s*:/.test(rule.body), 'tab order comes from the DOM, not CSS order');
  }
  assert.ok(!clean.includes('row-reverse'), 'no visual-reordering hack');
  assert.ok(!clean.includes('direction: rtl'), 'no visual-reordering hack');
});

test('the CommandManager band styles the tool panels and drops the footer caption', async () => {
  const css = await readModule(CSS);

  blockFor(css, `${BAND} .ribbon__band`);
  blockFor(css, `${BAND} .ribbon__panels`);
  const divider = blockFor(css, `${BAND} .ribbon-panel::after`);
  assert.ok(divider.includes('background: var(--mech-divider);'));
  assert.ok(divider.includes('width: 1px;'));

  const title = blockFor(css, `${BAND} .ribbon-panel__title`);
  assert.equal(title.trim(), 'display: none;');

  const largeIcon = blockFor(css, `${BAND} .ribbon-panel__group.is-large .ribbon-button .icon`);
  assert.ok(largeIcon.includes('width: 32px;'));
  assert.ok(largeIcon.includes('height: 32px;'));
  const largeLabel = blockFor(css, `${BAND} .ribbon-panel__group.is-large .ribbon-button__label`);
  assert.ok(largeLabel.includes('-webkit-line-clamp: 2;'), 'large labels wrap to two lines');
  assert.ok(largeLabel.includes('white-space: normal;'));
  const smallLabel = blockFor(css, `${BAND} .ribbon-panel__group.is-small .ribbon-button__label`);
  assert.ok(smallLabel.includes('display: block;'), 'small rows show their label beside the glyph');

  // Only the footer caption, the final divider (decorative pseudo-element) and
  // the duplicated title-row mark/wordmark are hidden; the band, panels and
  // buttons stay visible.
  const hidden = rules(css).filter(rule => /display:\s*none/.test(rule.body)).map(rule => rule.selector);
  assert.deepEqual(hidden, [
    `${TOP} .titlebar .app-mark`,
    `${TOP} .titlebar .titlebar__brand`,
    `${BAND} .ribbon-panel:last-child::after`,
    `${BAND} .ribbon-panel__title`,
    `${SCOPE} .domain-ribbon--tabs-below.domain-ribbon--compact-buttons .ribbon-panel__group.is-large .ribbon-button__label`,
    `${BAND} .ribbon-tab > .icon`,
  ]);
});

test('the menu row and floating view toolbar keep their mechanical selectors', async () => {
  const css = await readModule(CSS);
  blockFor(css, `${TOP} .domain-menubar`);
  blockFor(css, `${TOP} .domain-menubar .ribbon__menubar`);
  blockFor(css, `${TOP} .domain-menubar .ribbon-menubar__item`);
  const headsup = blockFor(css, `${SCOPE} .sw-headsup`);
  assert.ok(headsup.includes('background: var(--mech-headsup-veil);'));
  blockFor(css, `${SCOPE} .sw-headsup__button`);
  blockFor(css, `${SCOPE} .sw-headsup__button:focus-visible`);
});

test('the stylesheet is self-contained and leaves shared geometry untouched', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  assert.doesNotMatch(css, BANNED, 'no brand copy, external asset, data image, or working note');
  assert.ok(!/https?:|@import|url\(/.test(clean), 'no external resource references');
  for (const token of ['--ribbon-h', '--ribbon-bar-h', '--navrail-w']) {
    assert.ok(!clean.includes(token), `${token} must stay with the shared shell`);
  }
  assert.ok(!/--accent\s*:|--chrome\s*:|--chrome-2\s*:|--panel\s*:/.test(clean), 'shared theme tokens are not overridden');
  assert.ok(!/\b(cad_|runCommand|dispatchEvent|addEventListener|onclick)\b/.test(clean), 'presentation only');

  // Pseudo-elements are decoration only: no text content is injected into the DOM.
  for (const match of clean.matchAll(/(?:^|[;{\s])content\s*:\s*([^;]+);/g)) {
    assert.equal(match[1].trim(), "''");
  }

  // Every custom property declared in the mechanical root block is a local
  // chrome token; nothing rewrites the shared theme vocabulary.
  const root = blockFor(css, SCOPE);
  const declared = [...root.matchAll(/(--[a-z0-9-]+)\s*:/g)].map(match => match[1]);
  assert.ok(declared.length > 0);
  assert.ok(declared.every(name => name.startsWith('--mech-')), `unexpected root token: ${declared.join(', ')}`);
});

test('the stylesheet and this suite stay within the file-size gate', async () => {
  const css = await readModule(CSS);
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  const cssLines = physicalLines(css);
  assert.ok(cssLines > 0 && cssLines <= 1000, `mechanical-chrome.css has ${cssLines} lines`);
  assert.ok(physicalLines(suite) <= 1000, 'this suite stays under the 1000-line ceiling');
});
