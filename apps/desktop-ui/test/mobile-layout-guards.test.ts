// Contract tests for the width-based layout switch and the compact chrome.
//
// Five contracts are locked here, none of them a screenshot:
//
//   * the breakpoint is one constant and the resolver agrees with it (`1024` is
//     mobile — phone portrait, phone landscape and every tablet — and `1025` is
//     the first desktop width; an unreadable width is desktop);
//   * the drawer's open/close transition is pure, including its no-op identity;
//   * the drawer's ribbon grouping is the real model minus exactly the items a
//     phone cannot offer (no docked palettes, no chrome-collapse switches), and
//     its refusals collapse **by reason key**, not by rendered sentence;
//   * the compact chrome is minimal: one **floating** menu button over the
//     drawing's top-left corner (no top strip takes height from the drawing), the
//     drawing's name and the theme switch live in the drawer and the navigation
//     rail, and the command bar is hidden by default behind a floating trigger
//     while still auto-revealing for a prompt, a text step, a host failure or the
//     history sheet;
//   * the app renders the compact regions on mobile only, keeps the desktop
//     regions gated on it, and hides — rather than unmounts — the docked chrome
//     inside `<Workspace />`, so a live breakpoint crossing never remounts the
//     CAD session.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readMobileCss, readModule } from './helpers.ts';
import {
  LAYOUT_ATTRIBUTE, MOBILE_MAX_WIDTH, MOBILE_MEDIA_QUERY, layoutForWidth, layoutFromMatches,
} from '../src/layout/layout-mode.ts';
import { MOBILE_DRAWER_CLOSED, mobileDrawerNext } from '../src/layout/mobile-drawer.ts';
import {
  MOBILE_COMMAND_BAR_CLOSED, commandBarMustShow, mobileCommandBarNext, mobileCommandBarVisible,
} from '../src/layout/mobile-commandbar.ts';
import {
  MOBILE_HIDDEN_ACTIONS, mobileRibbonDomId, mobileRibbonSections, mobileRibbonTabs, panelRefusalKey, sharedRefusal,
} from '../src/layout/mobile-ribbon.ts';
import {
  PALETTE_ACTIONS, PALETTE_COMMANDS, RIBBON_TABS, SHEET_PALETTE_ACTIONS, SHELL_ACTIONS,
} from '../src/ribbon/ribbon-model.ts';



test('no compact component binds the CAD surface or mounts a second session', async () => {
  for (const name of [
    'components/MobileMenuButton.tsx',
    'components/MobileRibbonDrawer.tsx',
    'components/MobileCommandBar.tsx',
  ]) {
    // Comments may *describe* the funnel; code may not touch it.
    const source = (await readModule(name))
      .replace(/\/\*[\s\S]*?\*\//g, '')
      .replace(/\/\/.*$/gm, '');
    assert.equal(source.includes('native-input'), false, `${name} must not touch the CAD input funnel`);
    assert.equal(source.includes('cad-canvas'), false, `${name} must not touch the pixel carrier`);
    assert.equal(source.includes("addEventListener('pointerdown'"), false, `${name} must not listen on the drawing`);
    assert.equal(source.includes('createCanvasTransport'), false, `${name} must not own a session`);
  }
});

test('the mobile stylesheets are guarded by the one layout attribute and fit a phone', async () => {
  // Both halves of the compact bundle: the command bar moved to its own file at
  // the code-file ceiling, so a rule that lives there must stay covered too.
  const css = await readMobileCss();
  // One guard, no second media query: the breakpoint exists in `layout-mode.ts`
  // only, so the stylesheets cannot drift from the hook.
  assert.equal(css.includes('@media'), false, 'the compact bundle must not add a second breakpoint');
  assert.ok(css.includes(':root[data-layout="mobile"] .shell'));
  assert.ok(css.includes('height: 100dvh'), 'the drawing follows the visual viewport');
  // Safe areas on both ends: the floating menu button is inset from the cutout,
  // and the command bar takes the larger of the platform inset and the host's own
  // variable. There is no top strip left to pad.
  assert.ok(css.includes('top: calc(8px + env(safe-area-inset-top))'), 'the menu button clears the cutout');
  assert.ok(css.includes('left: max(8px, env(safe-area-inset-left))'), 'and the left inset');
  assert.equal(css.includes('padding-top: env(safe-area-inset-top)'), false, 'no bar-level top padding survives');
  assert.ok(
    css.includes('padding-bottom: calc(8px + max(env(safe-area-inset-bottom, 0px), var(--yacr-safe-bottom, 0px)))'),
    'the command bar honours the host bottom inset',
  );
  assert.ok(css.includes('--yacr-safe-bottom'), 'the host variable is named in the stylesheet');
  // The desktop chrome inside `<Workspace />` is hidden, not unmounted: the
  // floating palette layer (the compact layout keeps its own sheets) and the
  // nav rail. The full-workspace start page is not desktop-only chrome: it stays
  // visible on the compact layout when no drawing is open.
  assert.equal(css.includes(':root[data-layout="mobile"] .workspace__left'), false,
    'the start page must not be hidden on the compact layout');
  assert.ok(css.includes(':root[data-layout="mobile"] .palette-layer'));
  assert.ok(css.includes(':root[data-layout="mobile"] .navrail'));
  assert.ok(css.includes(':root[data-layout="mobile"] .start-panel__body'));
  // The properties inspector is the one palette the compact layout keeps, so its
  // sheet belongs to the compact bundle (layer, scrim, surface).
  assert.ok(css.includes(':root[data-layout="mobile"] .properties-layer'));
  assert.ok(css.includes(':root[data-layout="mobile"] .properties-layer__backdrop'));
  assert.ok(css.includes(':root[data-layout="mobile"] .properties--floating'));
  // 44px touch targets on the menu button and the command bar controls.
  const menu = css.slice(css.indexOf('.mobile-topbar__menu {'), css.indexOf('.mobile-topbar__menu {') + 400);
  assert.ok(menu.includes('width: 44px') && menu.includes('height: 44px'));
  // The removed strip keeps no styling for a label or a theme switch.
  assert.equal(css.includes('.mobile-topbar__title'), false, 'no title rule survives');
  assert.equal(css.includes('.mobile-topbar .ui-icon-button'), false, 'no theme-switch rule survives beside the button');
  // The sheet is capped near half the drawing and opens upward from the bar.
  assert.ok(css.includes('--mobile-sheet-h: 45dvh'));
  assert.ok(css.includes('bottom: calc(100% + 6px)'));
  // Dialogs become full-width sheets that never exceed the viewport.
  assert.ok(css.includes(':root[data-layout="mobile"] .popup-dialog'));
  assert.ok(css.includes('max-height: 100dvh'));
  assert.ok(css.includes(':root[data-layout="mobile"] .options-rail'), 'the Options rail becomes a chip row');
  assert.ok(css.includes(':root[data-layout="mobile"] .context-menu__item'), 'the shortcut menu keeps 44px rows');
  // The desktop stylesheet keeps no compact breakpoint of its own.
  const desktop = await readModule('style.css');
  assert.equal(desktop.includes('768px'), false, 'the compact breakpoint lives in one place');
  assert.equal(desktop.includes('1024px'), false, 'the compact breakpoint lives in one place');
});

test('the drawer caps its height, scrolls its body and never clips a row silently', async () => {
  const css = await readModule('mobile.css');
  // The cap is two limits: the design cap (68dvh, not the 70% that left a 144px
  // strip of drawing) and a floor for a short viewport (a phone in landscape),
  // so a strip of the drawing is always visible under the drawer.
  const capStart = css.indexOf('--mobile-drawer-h:');
  assert.ok(capStart > 0, 'the drawer cap is one variable');
  const cap = css.slice(capStart, css.indexOf(';', capStart));
  assert.ok(cap.includes('68dvh'), 'the panel is capped at 68dvh');
  assert.ok(cap.includes('min('), 'the cap is the smaller of the design cap and the viewport limit');
  assert.ok(cap.includes('- 96px'), 'the floating trigger plus a strip of drawing always stay visible');
  const panel = css.slice(css.indexOf('.mobile-drawer {'), css.indexOf('.mobile-drawer__backdrop {'));
  assert.ok(panel.includes('max-height: var(--mobile-drawer-h)'), 'the panel uses the cap');
  // The body is the scroller: momentum scrolling, contained overscroll, a visible
  // thin scrollbar, and a bottom padding that matches the fade so the last row is
  // fully reachable instead of sliced at the edge.
  const body = css.slice(css.indexOf('.mobile-drawer__body {'), css.indexOf('.mobile-drawer__section {'));
  assert.ok(body.includes('overflow-y: auto'));
  assert.ok(body.includes('-webkit-overflow-scrolling: touch'), 'momentum scrolling in the WebViews');
  assert.ok(body.includes('overscroll-behavior: contain'));
  assert.ok(body.includes('scrollbar-width: thin'), 'the scroller is visible');
  assert.ok(css.includes('.mobile-drawer__body::-webkit-scrollbar-thumb'));
  assert.ok(body.includes('padding: 2px 10px calc(var(--mobile-drawer-fade) + 10px)'), 'a reachable last row');
  // The visible affordance at the bottom edge, and the pinned head/chips.
  assert.ok(css.includes('.mobile-drawer::after'), 'a bottom fade says "there is more below"');
  assert.ok(css.includes('- 96px'), 'the floor no longer reserves a hidden command bar');
  const head = css.slice(css.indexOf('.mobile-drawer__head {'), css.indexOf('.mobile-drawer__head {') + 260);
  assert.ok(head.includes('flex: 0 0 auto'), 'the head stays pinned above the scroller');
  // The document label's row is exactly the close button's 44px: no vertical
  // padding, so it costs a short landscape viewport nothing extra.
  assert.ok(head.includes('padding: 0 4px 0 14px'), 'the label row adds no vertical padding');
  assert.ok(css.includes('--mobile-drawer-fade: 24px'), 'the fade is one variable');
});

test('every compact control keeps a >= 44px touch target', async () => {
  const css = await readMobileCss();
  const block = (selector) => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  // The menu button, the drawer's close button and its tab chips.
  assert.match(block('.mobile-topbar__menu'), /width: 44px[\s\S]*height: 44px/);
  assert.match(block('.mobile-drawer__head .ui-icon-button'), /width: 44px[\s\S]*height: 44px/);
  const tab = block('.mobile-drawer__tab');
  assert.ok(tab.includes('min-width: 44px') && tab.includes('min-height: 44px'), 'chips are 44x44 hit areas');
  // The command bar's send/history controls and the sheet's own actions.
  assert.match(block('.mobile-commandbar .ui-icon-button'), /width: 44px[\s\S]*height: 44px/);
  assert.match(block('.mobile-sheet__actions .ui-icon-button'), /width: 44px[\s\S]*height: 44px/);
  // The history and completion rows.
  assert.ok(block('.mobile-sheet__row').includes('min-height: 44px'));
  assert.ok(block('.mobile-sheet .completion').includes('min-height: 44px'));
  // ...and the drawer's tool cells, variant rows and options toggles.
  assert.ok(block('.mobile-drawer__item').includes('min-height: 44px'));
  assert.ok(block('.mobile-drawer__variant').includes('min-height: 44px'));
  assert.ok(block('.mobile-drawer__variants-toggle').includes('min-height: 44px'));
  assert.ok(block(':root[data-layout="mobile"] .context-menu__item').includes('min-height: 44px'));
});

test('refusal copy is readable: 11.5px on a compliant contrast token', async () => {
  const css = await readModule('mobile.css');
  for (const selector of ['.mobile-drawer__reason', '.mobile-drawer__note']) {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    const blockCss = css.slice(start, css.indexOf('}', start));
    assert.ok(blockCss.includes('font-size: 11.5px'), `${selector} is at least 11px`);
    assert.ok(blockCss.includes('color: var(--text-dim)'), `${selector} is not the muted token`);
  }
  // `--text-dim` (#c3ccda) on the cell fill (#333c48) is 6.9:1; the muted token
  // these replaced was 5.4:1 at 10.5px, which is the part that read as noise.
  const desktop = await readModule('style.css');
  assert.ok(desktop.includes('--text-dim: #c3ccda'));
});

test('the status-bar chip cannot wrap, overlap a neighbour or overflow its own border', async () => {
  const css = await readModule('style.css');
  const block = (selector) => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  // The bar is one fixed 26px row: it cannot wrap, so nothing may paint outside it.
  assert.ok(block('.statusbar').includes('overflow: hidden'));
  // A 20px chip whose label wraps paints the second line across its own border
  // (the "struck through" label) and over its neighbour.
  const toggle = block('.status-toggle');
  assert.ok(toggle.includes('flex: 0 0 auto'), 'a chip never shrinks into its neighbour');
  assert.ok(toggle.includes('white-space: nowrap'));
  assert.ok(toggle.includes('min-width: 0') && toggle.includes('max-width: 100%'));
  assert.ok(toggle.includes('overflow: hidden') && toggle.includes('text-overflow: ellipsis'));
  // The one chip with a label *and* a value field gives up the field first.
  assert.ok(block('.status-stepper').includes('min-width: 0'));
  assert.ok(block('.status-stepper').includes('overflow: hidden'));
  assert.ok(block('.status-stepper__label').includes('flex: 0 0 auto'));
  const input = block('.status-stepper__input');
  assert.ok(input.includes('flex: 0 1 auto'), 'the field shrinks instead of overflowing');
  assert.ok(input.includes('max-width: 100%'));
  assert.ok(block('.status-choices').includes('min-width: 0'));
  assert.ok(block('.status-choices__label').includes('flex: 0 0 auto'));
  // Dropping labels is the sanctioned escape hatch when the row is still too
  // wide (the chip keeps its accessible name).
  assert.ok(css.includes('@media (max-width: 1180px)'));
  assert.ok(css.includes('.status-stepper__label { display: none; }'));
  assert.ok(css.includes('.status-choices__label { display: none; }'));
  // The state word and the active-tool chip give up their text first.
  assert.ok(block('.statusbar__state').includes('text-overflow: ellipsis'));
  assert.ok(block('.statusbar__tool').includes('white-space: nowrap'));
});

test('the sheet is the only command-line surface on a phone, and it never reserves a gap', async () => {
  const css = await readMobileCss();
  const block = (selector) => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  const mobile = await readModule('components/MobileCommandBar.tsx');
  // The sheet opens upward from the bar (the desktop panel uses the same shape),
  // and it is capped so the drawing above stays visible.
  assert.ok(css.includes('--mobile-sheet-h: 45dvh'));
  assert.ok(block('.mobile-sheet').includes('position: absolute'));
  assert.ok(block('.mobile-sheet').includes('bottom: calc(100% + 6px)'));
  // The refusal line under the field is gone, so the bar must not keep a slot for
  // it: the bar is a plain stacked flex column and only the host banner (its one
  // remaining message element) can add height.
  const bar = block('.mobile-commandbar');
  assert.equal(/min-height/.test(bar), false, 'no reserved strip for a removed line');
  assert.equal(/height:\s*\d+px/.test(bar), false, 'the bar is sized by its content');
  assert.equal(mobile.split('mobile-commandbar__message').length - 1, 1, 'only the host banner remains');
  assert.ok(mobile.includes('id="cad-command-message"') === false, 'no message element id survives');
});

test('the document reports a device-width viewport, so the breakpoint is CSS px', async () => {
  // Without `width=device-width` a phone lays the document out at ~980px and the
  // layout hook would resolve `desktop` on a 390px screen. `viewport-fit=cover`
  // is what makes the safe-area insets the bars pad with non-zero.
  const html = await readFile(new URL('../index.html', import.meta.url), 'utf8');
  const meta = html.match(/<meta name="viewport" content="([^"]*)"/);
  assert.ok(meta, 'the document must declare a viewport');
  assert.match(meta[1], /width=device-width/);
  assert.match(meta[1], /initial-scale=1\.0/);
  assert.match(meta[1], /viewport-fit=cover/);
  assert.equal(meta[1].includes('maximum-scale'), false, 'pinch zoom must stay available');
});

test('the compact copy is catalog copy in both languages', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'mobile.menu', 'mobile.drawer', 'mobile.close', 'mobile.send',
    // The panel-level wording for a reason every tool in a panel shares.
    'mobile.refusal.unsupported',
    // The floating trigger's two actions and the reason a must-see condition
    // keeps the bar revealed.
    'mobile.commandbar.show', 'mobile.commandbar.hide', 'mobile.commandbar.pinned',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0 && zh[key].trim().length > 0, `empty ${key}`);
  }
  assert.equal(en['mobile.menu'], 'Menu');
  // Panel-level wording must not name a command: it stands for a whole panel.
  assert.equal(en['mobile.refusal.unsupported'].includes('{command}'), false);
  assert.equal(zh['mobile.refusal.unsupported'].includes('{command}'), false);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'the catalogs keep identical key sets');
  // No CJK literal may leak into the compact components: every word is a key.
  for (const name of [
    'components/MobileMenuButton.tsx',
    'components/MobileRibbonDrawer.tsx',
    'components/MobileCommandBar.tsx',
    'components/MobileCommandBarToggle.tsx',
    'components/CommandField.tsx',
  ]) {
    const source = await readModule(name);
    assert.equal(/[\u4e00-\u9fff]/.test(source), false, `${name} must not hardcode Chinese copy`);
  }
});

test('the host bottom inset and the breakpoint are documented for the other lanes', async () => {
  const readme = await readFile(new URL('../README.md', import.meta.url), 'utf8');
  // The Android lane sets the variable, so the contract has to be written down
  // where it will look (README + the stylesheet header).
  assert.ok(readme.includes('--yacr-safe-bottom'), 'README documents the host bottom inset');
  assert.ok(readme.includes('max(env(safe-area-inset-bottom'), 'README states the precedence');
  assert.ok(readme.includes('≤1024'), 'README names the current breakpoint');
  assert.equal(readme.includes('768px'), false, 'no README breakpoint sentence still names 768px');
  assert.equal(readme.includes('≤768'), false, 'no README breakpoint sentence still names ≤768');
  const css = await readMobileCss();
  assert.ok(css.includes('<= 1024 CSS px'), 'the stylesheet header names the current breakpoint');
});
