// Quick View panel audit (Quick View Drawings + Quick View Layouts).
//
// Source and pure-model contracts (no DOM mount, no pixel evidence): the cards
// are the real single-document projection and the strip's own `layoutTabsView`
// rows, every open/close/switch/refresh path uses the existing chrome words and
// `SPACE #<id>` / `MODEL` switch tokens, the empty/unnamed/no-document/loading/
// disabled states stay honest, long names keep an ellipsis plus a full-name
// title (an unsupported card names its real reason code), list/button ARIA and
// keyboard/focus/Escape behaviour follow the shared non-modal hook, touch
// targets stay >=22px, the narrow float never overflows, CSS stays scoped, and
// no CJK literal/product name/new catalog key/direct I/O or status write is
// introduced. Quick View has no list filter or delete command; none is invented.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  quickViewDrawings,
  quickViewLayoutLabel,
  quickViewLayouts,
  quickViewLayoutTitle,
  quickViewRevisionChanged,
} from '../src/chrome/quick-view.ts';
import {
  chromeSurfaceSnapshot,
  closeQuickView,
  openQuickView,
  refreshQuickView,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|SketchUp|Trimble|Inventor|Navisworks|YACR)\b/i;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket|invoke)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:setStatus|cad_status|writeStatus|patchStatus)\b/;

const USED_KEYS = [
  'quickview.title.drawings',
  'quickview.title.layouts',
  'quickview.subtitle.drawings',
  'quickview.subtitle.layouts',
  'quickview.updated',
  'quickview.refresh',
  'quickview.close',
  'quickview.empty.drawings',
  'quickview.empty.layouts',
  'quickview.current',
  'quickview.unnamed',
  'quickview.layout.viewports',
  'quickview.layout.unsupported',
  'quickview.hint',
  'field.loading',
  'layout.tab.model',
  'layout.tab.unnamed',
  'layout.unsupported_marker',
  'layout.tab.unsupported_title',
];

const LAYOUT_STATUS = {
  layouts: [
    { id: 3, name: 'Sheet A', supported: true, reason: null, viewportCount: 2 },
    { id: 4, name: 'Sheet B', supported: false, reason: 'viewport.twisted: bad', viewportCount: 0 },
  ],
  activeSpace: { kind: 'model' },
};

function cssRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = [];
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(clean)) !== null) {
    const selectors = match[1]
      .split(',')
      .map(part => part.replace(/\s+/g, ' ').trim())
      .filter(Boolean);
    rules.push({ selectors, body: match[2] });
  }
  return rules;
}

function bodyFor(rules, selector) {
  const bodies = rules
    .filter(rule => rule.selectors.includes(selector))
    .map(rule => rule.body);
  assert.ok(bodies.length > 0, `${selector} has a CSS rule`);
  return bodies.join('\n');
}

function occurrences(source, pattern) {
  return (source.match(pattern) ?? []).length;
}

test('the panel and store speak only the real Quick View words and switch tokens', async () => {
  const panel = await readModule('components/QuickViewPanel.tsx');
  const model = await readModule('chrome/quick-view.ts');
  const store = await readModule('chrome/quick-view-kind.ts');

  assert.deepEqual(localSelectorFor('QVDRAWING', 'desktop'), { kind: 'quickView', panel: 'drawings' });
  assert.deepEqual(localSelectorFor('QVLAYOUT', 'desktop'), { kind: 'quickView', panel: 'layouts' });
  assert.deepEqual(localSelectorFor('QVDRAWINGCLOSE', 'desktop'), { kind: 'quickViewClose', panel: 'drawings' });
  assert.deepEqual(localSelectorFor('QVLAYOUTCLOSE', 'desktop'), { kind: 'quickViewClose', panel: 'layouts' });
  assert.deepEqual(localSelectorFor('UPDATETHUMBSNOW', 'desktop'), { kind: 'updateThumbs' });

  resetChromeSurfaces();
  openQuickView('layouts');
  assert.equal(chromeSurfaceSnapshot().quickView, 'layouts');
  closeQuickView('drawings');
  assert.equal(chromeSurfaceSnapshot().quickView, 'layouts', 'closing the other panel is a no-op');
  closeQuickView();
  assert.equal(chromeSurfaceSnapshot().quickView, null, 'the panel-wide close word closes the open panel');
  closeQuickView();
  assert.equal(chromeSurfaceSnapshot().quickView, null, 'a repeat close is a success');
  openQuickView('drawings');
  refreshQuickView();
  assert.equal(chromeSurfaceSnapshot().quickView, 'drawings', 'a refresh keeps the open panel');
  assert.equal(chromeSurfaceSnapshot().quickViewRevision, 1);
  openQuickView('layouts');
  assert.equal(chromeSurfaceSnapshot().quickView, 'layouts', 'the other word switches the panel');
  assert.equal(chromeSurfaceSnapshot().quickViewRevision, 1, 'switching does not claim a refresh');
  resetChromeSurfaces();
  refreshQuickView();
  assert.equal(chromeSurfaceSnapshot().quickView, 'drawings', 'refresh with no panel opens Drawings');
  assert.equal(chromeSurfaceSnapshot().quickViewRevision, 1);
  resetChromeSurfaces();

  // The close button calls the zero-argument close path. Forwarding the click
  // event into `closeQuickView(kind?)` would pass an event where the panel kind
  // belongs and leave the panel open.
  assert.ok(panel.includes("label={t('quickview.close')} onClick={() => onClose()}"));
  assert.equal(panel.includes('onClick={onClose}'), false, 'no raw event reaches the close word');
  assert.ok(panel.includes('onClick={refreshQuickView}'));
  assert.ok(panel.includes('if (card.command !== null) shell.runCommand(card.command);'));
  assert.ok(panel.includes('onClick={closeToSurface}'), 'the drawing card hands focus to the CAD partition');
  assert.ok(
    panel.indexOf('shell.runCommand(card.command)') < panel.indexOf('onClose();', panel.indexOf('shell.runCommand(card.command)')),
    'a layout switch dispatches before the panel closes',
  );

  // Layout cards reuse the strip projection; there is no second parser, no
  // delete/rename path and no filter/search box in this panel.
  assert.ok(model.includes('layoutTabsView(status)'));
  assert.equal(/layoutSpaceCommand|MODEL_SPACE_COMMAND/.test(model), false);
  assert.equal(/\bLAYOUT (?:DELETE|RENAME|NEW|COPY)\b/.test(panel + model), false);
  assert.equal(panel.includes('<input'), false);
  assert.equal(/type="search"/.test(panel), false);
  assert.equal(occurrences(panel, /shell\.runCommand\(/g), 1, 'one command funnel');

  // The refresh store action is a revision bump only: no I/O and no status write.
  const refresh = store.slice(
    store.indexOf('export function refreshQuickView'),
    store.indexOf('/** Close one Quick View panel'),
  );
  assert.ok(refresh.length > 0);
  assert.ok(refresh.includes('quickViewRevision: state.quickViewRevision + 1'));
  assert.ok(refresh.includes("quickView: state.quickView ?? 'drawings'"));
  assert.equal(DIRECT_IO.test(refresh), false, 'refresh writes no file and invokes no host');
  assert.equal(STATUS_WRITE.test(refresh), false, 'refresh writes no status');
});

test('the list projection is the real drawing and the strip layout rows', () => {
  const drawing = quickViewDrawings('floor-plan.dwg', true);
  assert.equal(drawing.length, 1);
  assert.deepEqual({ ...drawing[0] }, { id: 'current', label: 'floor-plan.dwg', unnamed: false, active: true });
  const unnamed = quickViewDrawings(null, true);
  assert.equal(unnamed.length, 1);
  assert.equal(unnamed[0].unnamed, true);
  assert.equal(unnamed[0].active, true);
  assert.equal(quickViewDrawings(null, false).length, 0);
  const labelledOnly = quickViewDrawings('viewer.ymodel', false);
  assert.equal(labelledOnly.length, 1, 'a label-only dom-canvas session still shows its drawing');
  assert.equal(quickViewDrawings('   ', true)[0].unnamed, true, 'a whitespace label is unnamed');

  const cards = quickViewLayouts(LAYOUT_STATUS);
  assert.deepEqual(cards.map(card => card.key), ['model', 'layout-3', 'layout-4']);
  assert.deepEqual(cards.map(card => card.command), [null, 'SPACE #3', null]);
  assert.equal(cards[0].nameKey, 'layout.tab.model');
  assert.equal(cards[0].active, true);
  assert.equal(cards[1].name, 'Sheet A');
  assert.equal(cards[1].active, false);
  assert.equal(cards[1].supported, true);
  assert.equal(cards[1].reasonCode, null);
  assert.equal(cards[1].viewportCount, 2);
  assert.equal(cards[2].supported, false);
  assert.equal(cards[2].command, null, 'a disabled card carries no command to dispatch');
  assert.equal(cards[2].reasonCode, 'viewport.twisted', 'the host reason code survives the projection');

  const paper = quickViewLayouts({ ...LAYOUT_STATUS, activeSpace: { kind: 'paper', id: 3 } });
  assert.equal(paper[0].command, 'MODEL', 'the Model card switches back from paper space');
  assert.equal(paper[1].active, true);
  assert.equal(paper[1].command, null, 'the current layout has no switch command');

  const bare = quickViewLayouts(null);
  assert.equal(bare.length, 1, 'the strip always presents model space, even on an older host');
  assert.equal(bare[0].nameKey, 'layout.tab.model');
  assert.equal(bare[0].active, true);
  assert.equal(bare[0].command, null);
});

test('long names keep ellipsis plus a full title; disabled cards name the reason', async () => {
  const [en, zh] = await Promise.all([readCatalog('en'), readCatalog('zh-CN')]);
  const tEn = createTranslator({ en, 'zh-CN': zh }, 'en', 'en');
  const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN', 'en');
  const cards = quickViewLayouts(LAYOUT_STATUS);
  assert.equal(quickViewLayoutLabel(tEn, cards[0]), 'Model');
  assert.equal(quickViewLayoutLabel(tEn, cards[1]), 'Sheet A');
  assert.equal(quickViewLayoutTitle(tEn, cards[1]), 'Sheet A', 'a supported card tooltip is its full name');
  assert.equal(
    quickViewLayoutTitle(tEn, cards[2]),
    'Sheet B — unsupported: viewport.twisted',
    'a disabled card tooltip carries the full name and the real reason',
  );
  assert.ok(quickViewLayoutTitle(tZh, cards[2]).includes('viewport.twisted'));
  assert.ok(quickViewLayoutTitle(tZh, cards[2]).includes('不支持'));

  const longName = 'A very long layout name that must ellipsize in the card row';
  const long = quickViewLayouts({
    layouts: [{ id: 9, name: longName, supported: true, reason: null, viewportCount: 1 }],
    activeSpace: { kind: 'model' },
  })[1];
  assert.equal(quickViewLayoutLabel(tEn, long), longName);
  assert.equal(quickViewLayoutTitle(tEn, long), longName, 'the tooltip keeps the untruncated name');

  const noReason = quickViewLayouts({
    layouts: [{ id: 5, name: 'Broken', supported: false, reason: null, viewportCount: 0 }],
    activeSpace: { kind: 'model' },
  })[1];
  assert.equal(quickViewLayoutTitle(tEn, noReason), 'Broken — Not available in this version');

  const unnamed = quickViewLayouts({
    layouts: [{ id: 6, name: '   ', supported: true, reason: null, viewportCount: 0 }],
    activeSpace: { kind: 'model' },
  })[1];
  assert.equal(quickViewLayoutLabel(tEn, unnamed), 'Unnamed layout');

  const panel = await readModule('components/QuickViewPanel.tsx');
  assert.ok(panel.includes('const label = card.label ?? t(\'quickview.unnamed\');'));
  assert.ok(panel.includes('title={label}'), 'the drawing card keeps a full-name title');
  assert.ok(panel.includes('const cardTitle = quickViewLayoutTitle(t, card);'));
  assert.ok(panel.includes('title={cardTitle}'), 'the layout card uses the reason-aware title');
  assert.equal(occurrences(panel, /aria-current=\{card\.active \? 'true' : undefined\}/g), 2);
  assert.ok(panel.includes('disabled={!card.supported}'));
  assert.equal(occurrences(panel, /type="button"/g), 2);
  assert.equal(occurrences(panel, /role="listitem"/g), 2);
  assert.equal(/<button[^>]*role="listitem"/.test(panel), false, 'the button keeps its button role');
  assert.equal(occurrences(panel, /className="quick-view__item"/g), 2);
  assert.ok(panel.includes("title={t('quickview.refresh')}"), 'the refresh tooltip is explicit');
});

test('empty, loading, unnamed and disabled states stay honest', async () => {
  const panel = await readModule('components/QuickViewPanel.tsx');
  const [en, zh] = await Promise.all([readCatalog('en'), readCatalog('zh-CN')]);
  assert.ok(panel.includes('const loading = shell.loading;'));
  assert.ok(panel.includes("t(loading ? 'field.loading' : 'quickview.empty.drawings')"));
  assert.ok(panel.includes("t('quickview.empty.layouts')"));
  assert.ok(panel.includes("role={loading ? 'status' : undefined}"));
  for (const key of ['field.loading', 'quickview.empty.drawings', 'quickview.empty.layouts', 'quickview.unnamed']) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0);
    assert.ok(zh[key].trim().length > 0);
  }
  // No fabricated error state: the panel does no I/O, so the shared error banner
  // owns failures and the panel never invents one.
  assert.equal(panel.includes('displayedError'), false);
  assert.equal(panel.includes('pollError'), false);

  // A revision already present at mount is not a refresh that happened while
  // the panel was open; reopening after an earlier refresh must not show "Updated".
  assert.equal(quickViewRevisionChanged(0, 0), false);
  assert.equal(quickViewRevisionChanged(0, 1), true);
  assert.equal(quickViewRevisionChanged(1, 1), false, 'reopening after a refresh is not a new refresh');
  assert.equal(quickViewRevisionChanged(1, 2), true);
  assert.ok(panel.includes('const mountedRevision = useRef(revision);'));
  assert.ok(panel.includes('quickViewRevisionChanged(mountedRevision.current, revision)'));
  assert.ok(panel.includes('mountedRevision.current = revision;'));
});

test('keyboard, focus and Escape follow the shared non-modal panel hook', async () => {
  const panel = await readModule('components/QuickViewPanel.tsx');
  const focus = await readModule('components/surface-focus.ts');
  const surfaces = await readModule('components/ChromeSurfaces.tsx');

  assert.ok(panel.includes('const { panelRef, closeToSurface } = useSurfacePanelFocus(onClose);'));
  assert.ok(panel.includes('ref={panelRef}'));
  assert.ok(panel.includes('tabIndex={-1}'));
  assert.ok(panel.includes('role="dialog"'));
  assert.ok(panel.includes('aria-label={title}'));
  assert.equal(panel.includes('aria-modal'), false, 'the float is non-modal');
  assert.equal(panel.includes('onKeyDown'), false, 'Escape is owned by the shared hook');

  // Quick View opens on its first enabled card instead of the hook's first
  // control (the refresh button); the override effect is declared after the hook.
  assert.ok(panel.includes("panelRef.current?.querySelector<HTMLButtonElement>('.quick-view__card:not(:disabled)')"));
  assert.ok(panel.includes('firstCard?.focus({ preventScroll: true });'));
  assert.ok(
    panel.indexOf('useSurfacePanelFocus(onClose)') < panel.indexOf("querySelector<HTMLButtonElement>('.quick-view__card:not(:disabled)')"),
    'the card focus effect runs after the shared hook effect',
  );

  assert.ok(focus.includes("event.key !== 'Escape'"));
  assert.ok(focus.includes('event.defaultPrevented'));
  assert.ok(focus.includes('event.isComposing || event.keyCode === 229'));
  assert.ok(focus.includes('first.focus({ preventScroll: true })'));
  assert.ok(focus.includes('panelRef.current?.focus({ preventScroll: true })'));
  assert.ok(focus.includes('restoreRef.current = previous instanceof HTMLElement ? previous : null;'));
  assert.ok(focus.includes('focusDrawingSurface()'));
  assert.ok(focus.includes("document.querySelector<HTMLElement>('.native-input')"));
  assert.ok(surfaces.includes('onClose={closeQuickView}'), 'the stable close word keeps the Escape listener stable');
});

test('no new catalog key, inline CJK/product name, direct I/O or status write', async () => {
  const panel = await readModule('components/QuickViewPanel.tsx');
  const model = await readModule('chrome/quick-view.ts');
  const [en, zh] = await Promise.all([readCatalog('en'), readCatalog('zh-CN')]);

  const fieldKeys = [...new Set(
    `${panel}\n${model}`.match(/'((?:quickview|layout|field)\.[a-z0-9_.]+)'/g)?.map(quoted => quoted.slice(1, -1)) ?? [],
  )].sort();
  assert.ok(fieldKeys.length > 0);
  for (const key of fieldKeys) {
    assert.equal(typeof en[key], 'string', `en catalog is missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog is missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
  }
  assert.deepEqual(fieldKeys, [...USED_KEYS].sort(), 'the panel uses exactly its existing catalog keys');

  for (const source of [panel, model]) {
    assert.equal(CJK.test(source), false, 'no inline CJK copy');
    assert.equal(PRODUCT.test(source), false, 'no product name');
    assert.equal(DIRECT_IO.test(source), false, 'no direct I/O');
    assert.equal(STATUS_WRITE.test(source), false, 'no status write');
  }
});

test('the quick-view stylesheet stays scoped, narrow-safe and touchable at 22px', async () => {
  const css = await readCss();
  const rules = cssRules(css);
  const quickViewRules = rules.filter(rule => rule.selectors.some(selector => selector.includes('quick-view')));
  assert.ok(quickViewRules.length >= 15, 'the quick-view rules parsed');
  for (const rule of quickViewRules) {
    for (const selector of rule.selectors) {
      assert.ok(selector.startsWith('.quick-view'), `quick-view selector is scoped: ${selector}`);
    }
  }

  const base = bodyFor(rules, '.quick-view');
  assert.match(base, /position:\s*fixed/);
  assert.match(base, /z-index:\s*50/);
  assert.match(base, /width:\s*min\(560px, calc\(100vw - 32px\)\)/);
  assert.match(base, /max-height:\s*min\(52dvh, 460px\)/);
  assert.match(base, /min-width:\s*0/);
  assert.match(base, /min-height:\s*0/);
  assert.match(base, /overflow:\s*hidden/);

  const grid = bodyFor(rules, '.quick-view__grid');
  assert.match(grid, /minmax\(min\(150px, 100%\), 1fr\)/, 'the narrow grid column never forces 150px of overflow');
  assert.match(grid, /overflow:\s*auto/);
  assert.match(grid, /min-height:\s*0/);
  assert.match(grid, /min-width:\s*0/);

  const item = bodyFor(rules, '.quick-view__item');
  assert.match(item, /display:\s*flex/);
  assert.match(item, /min-width:\s*0/);

  const card = bodyFor(rules, '.quick-view__card');
  assert.match(card, /min-width:\s*0/);
  assert.match(card, /flex:\s*1 1 auto/);
  assert.match(card, /text-align:\s*left/);
  assert.match(bodyFor(rules, '.quick-view__card:focus-visible'), /outline:\s*1px solid var\(--focus\)/);
  const unsupported = bodyFor(rules, '.quick-view__card.is-unsupported');
  assert.match(unsupported, /opacity:\s*\.55/);
  assert.match(unsupported, /cursor:\s*not-allowed/);

  const name = bodyFor(rules, '.quick-view__name');
  assert.match(name, /min-width:\s*0/);
  assert.match(name, /overflow:\s*hidden/);
  assert.match(name, /text-overflow:\s*ellipsis/);
  assert.match(name, /white-space:\s*nowrap/);

  const head = bodyFor(rules, '.quick-view__head');
  assert.match(head, /flex-wrap:\s*wrap/);
  assert.match(head, /min-width:\s*0/);
  const headButtons = bodyFor(rules, '.quick-view__head > .ui-icon-button');
  const width = /width:\s*(\d+)px/.exec(headButtons);
  const height = /height:\s*(\d+)px/.exec(headButtons);
  assert.ok(width && Number(width[1]) >= 22, 'header buttons are at least 22px wide');
  assert.ok(height && Number(height[1]) >= 22, 'header buttons are at least 22px tall');

  const preview = bodyFor(rules, '.quick-view__preview');
  assert.match(preview, /height:\s*72px/, 'a card is far taller than the 22px touch floor');

  const popup = bodyFor(rules, '.popup-overlay');
  assert.ok(Number(/z-index:\s*(\d+)/.exec(base)[1]) < Number(/z-index:\s*(\d+)/.exec(popup)[1]));
});
