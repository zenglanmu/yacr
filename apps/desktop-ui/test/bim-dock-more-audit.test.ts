// BIM left dock MorePanel audit: the remaining registered tray panels below
// Properties/Project Browser live in a bounded scroll strip. These source-level
// contracts pin the flex chain that keeps the strip inside the dock, the
// single-line 24px summary rows, the fixed chevron and the real disclosure
// affordances (`aria-expanded`, tooltip, open-only body, scrollIntoView).
//
// This suite reads the stylesheet and component as text, like the other dock
// style tests: no DOM or CSS engine is loaded. It also pins that the layout
// fix added no i18n key, literal copy, product name, I/O or host write.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Declarations of every rule whose selector starts its own line; merged in
 *  source order so a selector appearing in a group and its own rule resolves to
 *  the final cascade. */
function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|yacr|solidworks|archicad/i;

test('the more strip is a bounded independent scroll region in the dock flex chain', async () => {
  const css = await readModule('domains/bim/dock.css');

  // The dock itself is the flex column that owns the height; the palettes and
  // the more strip below it both need min-height:0 so the strip can shrink and
  // scroll instead of squeezing the palettes out or growing past the window.
  const dock = declarations(css, '.bim-dock.concept-tray');
  assert.equal(dock.display, 'flex');
  assert.equal(dock['flex-direction'], 'column');
  assert.equal(dock['min-height'], '0');
  assert.equal(dock.overflow, 'hidden');

  const palettes = declarations(css, '.bim-dock__palettes');
  assert.equal(palettes.flex, '1 1 auto');
  assert.equal(palettes['min-height'], '0');

  const more = declarations(css, '.bim-dock__more');
  assert.equal(more.flex, '0 1 auto');
  assert.equal(more['min-height'], '0');
  assert.equal(more['max-height'], '38%');
  assert.equal(more['overflow-y'], 'auto');
  assert.equal(more['overflow-x'], 'hidden');
  assert.equal(more['overscroll-behavior'], 'contain');
  assert.equal(more['border-top'], '1px solid var(--bim-dock-head-rule)');

  // Each details row and its open body contribute no min-content width, so a
  // narrow dock cannot create a horizontal scrollbar inside the strip.
  const panel = declarations(css, '.bim-dock__more-panel');
  assert.equal(panel['min-width'], '0');
  assert.equal(panel['border-bottom'], '1px solid var(--bim-dock-head-rule)');

  const body = declarations(css, '.bim-dock__more-body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['overflow-x'], 'hidden');
  assert.equal(body.padding, '4px 6px 8px');
  assert.equal(body.background, 'var(--bim-dock-body-bg)');
});

test('summary rows stay 24px tall on one line with an ellipsis and fixed chevron', async () => {
  const css = await readModule('domains/bim/dock.css');

  const summary = declarations(css, '.bim-dock__more-summary');
  assert.ok(
    parseFloat(summary['min-height'] ?? '0') >= 24,
    `summary min-height must be at least 24px, got ${summary['min-height']}`,
  );
  assert.equal(summary.display, 'flex');
  assert.equal(summary['align-items'], 'center');
  assert.equal(summary['min-width'], '0');
  assert.equal(summary['white-space'], 'nowrap');
  assert.equal(summary.overflow, 'hidden');
  assert.equal(summary['text-overflow'], 'ellipsis');
  assert.equal(summary['font-size'], '11px');
  assert.equal(summary['line-height'], '1.4');

  // The title text itself is the flex child that shrinks and ellipsizes; the
  // chevron is an in-flow flex item with no shrink.
  const title = declarations(css, '.bim-dock__more-title');
  assert.equal(title.flex, '1 1 auto');
  assert.equal(title['min-width'], '0');
  assert.equal(title.overflow, 'hidden');
  assert.equal(title['text-overflow'], 'ellipsis');
  assert.equal(title['white-space'], 'nowrap');

  const chevron = declarations(css, '.bim-dock__more-summary::before');
  assert.equal(chevron.content, "''");
  assert.equal(chevron.flex, '0 0 auto');
  assert.equal(chevron.width, '9px');
  assert.equal(chevron.height, '9px');
  assert.equal(chevron.position, undefined, 'the chevron stays in flow and never shrinks');
  assert.match(chevron.background ?? '', /^center \/ 9px 9px no-repeat url\("data:image\/svg\+xml,/);

  assert.ok(
    css.includes('.bim-dock__more-panel[open] > .bim-dock__more-summary::before { transform: rotate(90deg); }'),
    'the expanded panel rotates the chevron',
  );
  assert.ok(
    css.includes('.bim-dock__more-summary::-webkit-details-marker { display: none; }'),
    'the native marker is suppressed, not doubled',
  );

  // Existing open/focus/selected affordances stay in place.
  const openSummary = declarations(css, '.bim-dock__more-panel[open] > .bim-dock__more-summary');
  assert.equal(openSummary.background, '#d0d0d0');
  assert.equal(openSummary.color, '#1f1f1f');
  assert.equal(openSummary['font-weight'], '600');
  const focusedSummary = declarations(css, '.bim-dock__more-panel:focus-within > .bim-dock__more-summary');
  assert.equal(focusedSummary['box-shadow'], 'inset 2px 0 0 var(--bim-dock-accent)');
  assert.ok(css.includes('.bim-dock__more-summary:focus-visible { outline: 2px solid var(--focus); outline-offset: -2px; }'));
});

test('MorePanel reports expansion, exposes the full title and mounts its body only when open', async () => {
  const source = await readModule('domains/bim/BimDock.tsx');

  assert.match(source, /const title = panel\.title \?\? t\(panel\.titleKey\);/);
  assert.match(
    source,
    /<summary\s+className="bim-dock__more-summary"\s+aria-expanded=\{open\}\s+title=\{title\}\s*>/,
    'the summary reports its expanded state and carries the full title tooltip',
  );
  assert.match(source, /<span className="bim-dock__more-title">\{title\}<\/span>/);
  assert.match(source, /open=\{open\}/);
  assert.match(source, /onToggle=\{event => setOpen\(event\.currentTarget\.open\)\}/);
  assert.match(
    source,
    /\{open \? <div className="bim-dock__more-body">\{renderPanel\(panel\)\}<\/div> : null\}/,
    'a collapsed panel mounts no body; an open panel renders through the shared dispatcher',
  );
  assert.ok(
    source.indexOf('className="bim-dock__more-summary"') < source.indexOf('className="bim-dock__more-body"'),
    'the summary precedes the body in the details element',
  );

  // A project-browser leaf focus request opens the panel and scrolls it into
  // view, AND a user click scrolls the freshly opened panel into view once the
  // open state commits.
  assert.match(source, /if \(focused !== panel\.id\) return;\s*setOpen\(true\);/);
  assert.match(source, /clearFocusedTrayPanel\(\);/);
  assert.match(
    source,
    /useEffect\(\(\) => \{\s*if \(!open\) return;\s*details\.current\?\.scrollIntoView\(\{ block: 'nearest' \}\);\s*\}, \[open\]\);/,
  );
  const scrollCalls = source.match(/details\.current\?\.scrollIntoView\(\{ block: 'nearest' \}\)/g) ?? [];
  assert.ok(scrollCalls.length >= 2, 'focus and open both scroll the details into view');
});

test('the dock renders every remaining panel in order inside the labelled more strip', async () => {
  const source = await readModule('domains/bim/BimDock.tsx');

  assert.match(
    source,
    /<div className="bim-dock__more" aria-label=\{t\('domain\.tray_label'\)\}>/,
    'the scroll strip is the labelled region',
  );
  assert.match(
    source,
    /<aside className="concept-tray concept-tray--left bim-dock" aria-label=\{t\('domain\.tray_label'\)\}>/,
  );
  assert.match(
    source,
    /\{panels\.map\(panel => \(\s*<MorePanel key=\{panel\.id\} panel=\{panel\} renderPanel=\{renderPanel\} \/>\s*\)\)\}/,
    'registered panel order is preserved by the map; no sort/filter/reverse is applied',
  );
  assert.doesNotMatch(source, /panels\.(?:sort|reverse|slice|filter)\(/);
  assert.match(source, /panels\.length > 0 \? \(/);
});

test('the dock edit adds no i18n key, hard-coded copy, product name, I/O or host write', async () => {
  // Read the raw dock file rather than the logical module: `readModule`
  // concatenates split siblings (`properties-body.tsx`, `project-browser.tsx`)
  // that carry their own existing i18n keys. This test pins the literal keys
  // and writes of BimDock.tsx itself.
  const source = await readFile(
    new URL('../src/domains/bim/BimDock.tsx', import.meta.url),
    'utf8',
  );
  const css = await readModule('domains/bim/dock.css');
  const code = stripComments(source);

  // The component still uses only the existing literal i18n key; the two
  // palette titles and every remaining panel title come from registry keys.
  const literalKeys = [...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]);
  assert.deepEqual([...new Set(literalKeys)], ['domain.tray_label']);
  assert.ok(source.includes('titleKey="bim.panel.properties"'));
  assert.ok(source.includes('titleKey="bim.panel.project_browser"'));
  assert.match(source, /t\(panel\.titleKey\)/);

  assert.equal(CJK.test(source), false, 'no hard-coded CJK in the dock component');
  assert.equal(CJK.test(css), false, 'no hard-coded CJK in the dock stylesheet');
  assert.doesNotMatch(code, PRODUCT, 'no product name in component code');
  assert.doesNotMatch(stripComments(css), PRODUCT, 'no product name in stylesheet rules');

  for (const text of [code, stripComments(css)]) {
    assert.doesNotMatch(
      text,
      /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/,
      'no I/O or storage',
    );
  }
  assert.doesNotMatch(
    code,
    /\bcad_[a-z][a-z0-9_]*\b|runCommand\s*\(|useShell\s*\(/,
    'no host command or document state write; only local chrome state and tray focus are touched',
  );
  assert.doesNotMatch(code, /setFocusedTrayPanel|setTrayHidden|toggleTrayPanel|setDocument|setSelection/);
  // Only the local open state and the dock collapse set exist.
  assert.equal((code.match(/\buseState\s*[<(]/g) ?? []).length, 2);
});
