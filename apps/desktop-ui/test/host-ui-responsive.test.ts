// Responsive host-UI contracts: every modal, palette and float owns responsive
// sizing, dedicated scroll bodies and pinned headers/footers instead of fixed
// pixel boxes that overlap or clip on a small window.
//
// Source/CSS assertions only (no DOM), matching the other host-UI suites.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readMobileCss, readModule } from './helpers.ts';

test('shared dialog surfaces clamp to the viewport with dvh + vh fallback', async () => {
  const css = await readCss();
  const base = css.match(/\.popup-dialog\s*\{([^}]*)\}/);
  assert.ok(base, '.popup-dialog base rule');
  assert.match(base[1], /max-width:\s*calc\(100vw - 16px\)/);
  assert.match(base[1], /max-height:\s*calc\(100vh - 16px\)/);
  assert.match(base[1], /max-height:\s*calc\(100dvh - 16px\)/);
  const sized = css.match(/\.popup-dialog--sized\s*\{([^}]*)\}/);
  assert.ok(sized, '.popup-dialog--sized rule');
  assert.match(sized[1], /calc\(100vh - 32px\)/);
  assert.match(sized[1], /calc\(100dvh - 32px\)/);
  const auto = css.match(/\.popup-dialog--auto\s*\{([^}]*)\}/);
  assert.ok(auto, 'small dialogs are content-sized under a cap');
  assert.match(auto[1], /height:\s*auto/);
  assert.match(auto[1], /calc\(100dvh - 32px\)/);
  const overlay = await readModule('components/PopupOverlay.tsx');
  assert.ok(overlay.includes('popup-dialog--sized'));
  assert.ok(overlay.includes('popup-dialog--auto'));
});

test('Options rows and controls stay readable and wrap in a narrow dialog', async () => {
  const layout = await readModule('popup/popup-layout-options.ts');
  assert.ok(layout.includes("gridTemplateColumns: 'minmax(120px, 28%) minmax(0, 1fr)'"));
  assert.ok(layout.includes('overflow: \'hidden\''), 'the body clips instead of painting over the footer');
  assert.ok(layout.includes('minHeight: 0'), 'rail and content can shrink inside the card');
  const css = await readCss();
  assert.match(css, /\.options-tab \.ui-button__label\s*\{[^}]*text-overflow:\s*ellipsis/);
  const fields = await readModule('components/OptionsFields.tsx');
  assert.ok(fields.includes('minWidth: 0'));
  assert.equal(fields.includes('minWidth: 150'), false, 'no fixed min-width pushes the control out');
});

test('dialogs with their own card rules use dvh caps and scrollable bodies', async () => {
  const css = await readCss();
  const workspace = await readModule('components/WorkspaceSurfaces.tsx');
  assert.ok(workspace.includes('workspace-settings-dialog'));
  const settings = css.match(/\.workspace-settings-dialog\s*\{([^}]*)\}/);
  assert.ok(settings, '.workspace-settings-dialog rule');
  assert.match(settings[1], /width:\s*min\(520px, calc\(100vw - 32px\)\)/);
  assert.match(settings[1], /calc\(100vh - 32px\)/);
  assert.match(settings[1], /calc\(100dvh - 32px\)/);
  const settingsRow = css.match(/\.workspace-settings__row\s*\{([^}]*)\}/);
  assert.ok(settingsRow);
  assert.match(settingsRow[1], /flex-wrap:\s*wrap/);

  const domain = css.match(/\.domain-switcher__dialog\s*\{([^}]*)\}/);
  assert.ok(domain);
  assert.match(domain[1], /calc\(100dvh - 32px\)/);
  assert.match(domain[1], /display:\s*flex/);
  assert.match(css, /\.domain-switcher__list\s*\{[^}]*overflow:\s*auto/);
  assert.match(css, /\.domain-switcher__actions\s*\{[^}]*flex-wrap:\s*wrap/);

  const notice = css.match(/\.plugin-notice,\n\.host-notice\s*\{([^}]*)\}/);
  assert.ok(notice, 'the shared notice card rule');
  assert.match(notice[1], /calc\(100dvh - 32px\)/);
  assert.match(notice[1], /display:\s*flex/);
  assert.ok(
    css.includes('.host-notice { width: min(480px, calc(100vw - 32px)); }'),
    'the host notice keeps its slightly wider measure inside the viewport',
  );
  const save = css.match(/\.save-embed\s*\{([^}]*)\}/);
  assert.ok(save);
  assert.match(save[1], /calc\(100dvh - 32px\)/);
  assert.match(css, /\.save-embed__row\s*\{[^}]*grid-template-columns:\s*clamp\(64px, 28%, 112px\) minmax\(0, 1fr\) auto/);
  assert.match(css, /\.save-embed__groups\s*\{[^}]*min-height:\s*0;[^}]*overflow:\s*auto/);

  const error = css.match(/\.error-report\s*\{([^}]*)\}/);
  assert.ok(error);
  assert.match(error[1], /min\(72dvh, 620px\)/);
  assert.match(error[1], /min-height:\s*0/);
  assert.match(css, /\.error-report__nav\s*\{[^}]*flex-wrap:\s*wrap/);
});

test('quick view, workspace panel and quick calc are viewport-bounded and wrap', async () => {
  const css = await readCss();
  const quickView = css.match(/\.quick-view\s*\{([^}]*)\}/);
  assert.ok(quickView);
  assert.match(quickView[1], /max-height:\s*min\(52dvh, 460px\)/);
  assert.match(quickView[1], /overflow:\s*hidden/);
  const workspacePanel = css.match(/\.workspace-panel\s*\{([^}]*)\}/);
  assert.ok(workspacePanel);
  assert.match(workspacePanel[1], /max-height:\s*min\(60dvh, 520px\)/);
  assert.match(workspacePanel[1], /overflow:\s*hidden/);
  const quickCalc = css.match(/\.quickcalc-window\s*\{([^}]*)\}/);
  assert.ok(quickCalc);
  assert.match(quickCalc[1], /max-height:\s*calc\(100vh - var\(--quickcalc-top\) - 16px\)/);
  assert.match(quickCalc[1], /max-height:\s*calc\(100dvh - var\(--quickcalc-top\) - 16px\)/);
  assert.match(quickCalc[1], /overflow:\s*hidden/);
  const calc = await readModule('components/QuickCalcDialog.tsx');
  assert.ok(calc.includes("'--quickcalc-top'"));
  assert.equal(calc.includes('max(${MIN_WINDOW_HEIGHT}'), false, 'no inline max() forces overflow');
});

test('palette windows keep content inside, scroll the body and use the AutoCAD two-column grid', async () => {
  const css = await readCss();
  const paletteWindow = css.match(/\.palette-window\s*\{([^}]*)\}/);
  assert.ok(paletteWindow);
  assert.match(paletteWindow[1], /max-width:\s*100%/);
  assert.match(paletteWindow[1], /max-height:\s*100%/);
  const head = css.match(/\.palette__head\s*\{([^}]*)\}/);
  assert.ok(head);
  assert.match(head[1], /flex:\s*0 0 auto/);
  assert.match(head[1], /min-width:\s*0/);
  const body = css.match(/\.palette__body\s*\{([^}]*)\}/);
  assert.ok(body);
  assert.match(body[1], /min-height:\s*0/);
  assert.match(body[1], /overflow:\s*auto/);
  assert.ok(css.includes('grid-template-columns: 42% minmax(0, 1fr)'), 'the properties grid is a flat two-column table');
  assert.ok(css.includes('grid-template-columns: clamp(72px, 32%, 108px) minmax(0, 1fr)'), 'key/value rows adapt too');
  const agent = css.match(/\.agent-float\s*\{([^}]*)\}/);
  assert.ok(agent);
  assert.match(agent[1], /calc\(100dvh - 16px\)/);
});

test('compact dialogs remain full-width sheets inside the visual viewport', async () => {
  const mobile = await readMobileCss();
  assert.ok(mobile.includes(':root[data-layout="mobile"] .popup-dialog--sized'));
  assert.ok(mobile.includes('height: min(var(--popup-card-height, 360px), calc(100dvh - 32px))'));
});
