// Contract tests for the compact layout's **reachable surfaces**.
//
// Three defects are locked here, none of them a screenshot:
//
//   * a chrome shortcut must mean something in the layout that receives it: on
//     mobile it either opens the compact equivalent (the history sheet, the
//     properties sheet) or is not claimed at all;
//   * a typed `PROPERTIES` opens the inspector on **both** layouts (window or
//     bottom sheet) while `LAYER` — the palette with no compact surface — is
//     refused with the one catalog sentence, never a flag that paints nothing;
//   * `data-layout` has exactly one writer (the hook, on the document element),
//     and every compact rule keys on `:root[data-layout="mobile"]`;
//   * the model/layout strip that the drawer does not inherit from the desktop
//     band is present as a compact, read-only stand-in with the same structural
//     reason.
import test from 'node:test';
import assert from 'node:assert/strict';
import { DOCKED_PANEL_REFUSAL_KEY, dockedPaletteOpenable, shortcutAction } from '../src/layout/layout-surfaces.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { readCatalog, readMobileCss, readModule, readShellSource } from './helpers.ts';

test('the desktop layout keeps all four chrome shortcuts', () => {
  assert.equal(shortcutAction('desktop', 'cleanScreen'), 'toggle-clean-screen');
  assert.equal(shortcutAction('desktop', 'properties'), 'toggle-properties');
  assert.equal(shortcutAction('desktop', 'commandLine'), 'toggle-command-line');
  assert.equal(shortcutAction('desktop', 'history'), 'toggle-command-history-window');
  // The F2 text window is global, so a tool text step keeps the shortcut.
  assert.equal(shortcutAction('desktop', 'history', { textStep: true }), 'toggle-command-history-window');
});

test('the compact layout claims exactly the shortcuts whose surface it renders', () => {
  // The properties inspector has a compact surface of its own (the bottom sheet),
  // so the chord toggles it there instead of being refused.
  assert.equal(shortcutAction('mobile', 'properties'), 'toggle-properties');
  // There is no clean screen to toggle and no docked command line to hide: the
  // mobile bar's reveal belongs to its floating trigger and the must-see rule
  // (`layout/mobile-commandbar.ts`), not to a chrome chord. The shell claims
  // neither chord (Ctrl+0's WebKit zoom reset is separately suppressed in every
  // layout).
  assert.equal(shortcutAction('mobile', 'cleanScreen'), 'none');
  assert.equal(shortcutAction('mobile', 'commandLine'), 'none');
  // F2 opens the read-only command history text window on this layout too; the
  // command bar's own history sheet keeps its visible toggle button.
  assert.equal(shortcutAction('mobile', 'history'), 'toggle-command-history-window');
  // The window is a global overlay, not the hidden mobile sheet, so a tool text
  // step does not drop the key.
  assert.equal(shortcutAction('mobile', 'history', { textStep: true }), 'toggle-command-history-window');
});

test('only the desktop layout renders the desktop palette layer', () => {
  assert.equal(dockedPaletteOpenable('desktop'), true);
  assert.equal(dockedPaletteOpenable('mobile'), false);
});

test('App routes every shortcut through the layout table', async () => {
  // The keydown handler (and its one runner) lives in the shortcuts seam.
  const app = await readShellSource();
  const runner = await readModule('layout/shell-shortcuts.ts');
  assert.ok(runner.includes('shortcutAction(layout, shortcut, { textStep })'), 'the pure table decides');
  assert.ok(app.includes('createShortcutRunner(layout, textStep, {'), 'App uses the one runner');
  assert.equal(runner.includes('refuse-docked-panel'), false, 'no chord refuses any more');
  for (const shortcut of ['cleanScreen', 'commandLine', 'history']) {
    assert.ok(app.includes(`runShortcut('${shortcut}')`), `${shortcut} is routed, never toggled inline`);
  }
  // Each chord is prevented only when this layout really handled it; otherwise
  // the platform keeps the key (no half-handled chord, no invisible state).
  for (const shortcut of ['cleanScreen', 'commandLine', 'history']) {
    assert.ok(
      app.includes(`if (runShortcut('${shortcut}')) event.preventDefault();`),
      `${shortcut} is prevented only when handled`,
    );
  }
  // Properties still routes through the same layout table, but its open path
  // must ask the plugin providers first (Ctrl+1 used to toggle the boolean and
  // skip the TCH panel); closing stays a plain boolean flip.
  assert.ok(
    app.includes("shortcutAction(layout, 'properties') === 'toggle-properties'"),
    'properties is routed through the layout table',
  );
  assert.ok(app.includes('else openProperties();'), 'opening uses the provider-aware path');
  assert.ok(
    app.includes('if (propertiesOpen) setPropertiesOpen(false);'),
    'closing stays the same boolean flip',
  );
});

test('PROPERTIES opens the inspector on both layouts; LAYER is the one docked palette still refused', async () => {
  const app = await readShellSource();
  const selectors = await readModule('commands/local-selectors.ts');
  // Both selectors go through the one chrome-local table.
  assert.ok(app.includes('if (runLocalSelector(text, options.fromInput === true)) return;'));
  assert.ok(selectors.includes('if (isPropertiesCommand(text))'));
  assert.ok(selectors.includes('if (isLayersCommand(text))'));
  // The inspector is layout-independent: the compact layout mounts the same dock
  // as its own sheet, so the word opens a real surface on both layouts.
  assert.deepEqual(localSelectorFor('PROPERTIES', 'mobile'), { kind: 'properties' });
  assert.deepEqual(localSelectorFor('QUICKPROPERTIES', 'mobile'), { kind: 'properties' });
  assert.deepEqual(localSelectorFor('PROPERTIES', 'desktop'), { kind: 'properties' });
  // The layers palette has no compact surface, so it keeps the one refusal.
  assert.deepEqual(localSelectorFor('LAYER', 'mobile'), { kind: 'refused', panelKey: 'layers.panel' });
  assert.deepEqual(localSelectorFor('LAYER', 'desktop'), { kind: 'layers' });
  assert.ok(selectors.includes('dockedPaletteOpenable(layout)'), 'the layer branch still asks the table');
  assert.ok(selectors.includes('LOCAL_SELECTOR_PANEL_KEYS.layers'));
  assert.equal(selectors.includes('LOCAL_SELECTOR_PANEL_KEYS.properties'), false, 'no properties refusal key survives');
  assert.ok(app.includes('setLayersFocus(value => value + 1)'), 'the desktop LAYER refresh is unchanged');
  // The refusal is the catalog's own sentence, naming the panel that is missing.
  assert.ok(selectors.includes('DOCKED_PANEL_REFUSAL_KEY'), 'the typed path uses the one refusal key');
  assert.ok(selectors.includes('panel: translate(result.panelKey)'), 'and the panel label');
});

test('the compact layout mounts the same inspector as a sheet, and only once', async () => {
  // The conditional mount lives in the rendered chrome seam.
  const app = `${await readModule('App.tsx')}\n${await readModule('shell/ShellChrome.tsx')}`;
  // One flag, one panel: the sheet is mounted on the compact layout only...
  assert.ok(app.includes('{mobile && propertiesOpen ? <MobilePropertiesSheet /> : null}'));
  // ...and the desktop window is gated off there. Without that gate the hidden
  // `.palette-layer` window would still mount a second `PropertiesDock` (a second
  // edit state machine and duplicate `properties-value-*` ids) behind the sheet.
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('{showProperties && !shell.mobile ? ('), 'one instance per layout');
  const sheet = await readModule('components/MobilePropertiesSheet.tsx');
  assert.ok(sheet.includes('className="properties-layer"'), 'the sheet layer');
  assert.ok(sheet.includes('className="properties-layer__backdrop"'), 'a real backdrop button');
  assert.ok(sheet.includes('<PropertiesDock variant="floating" />'), 'the same dock, sheet placement');
  assert.ok(sheet.includes('shell.setPropertiesOpen(false)'), 'the backdrop closes the one flag');
  // The dock owns the variant contract for both of its children.
  const dock = await readModule('components/PropertiesDock.tsx');
  assert.ok(dock.includes('readonly variant?: PropertiesPaletteVariant;'));
  assert.ok(dock.includes('<PropertiesPalette variant={variant} />'));
  assert.ok(dock.includes('variant={variant}'), 'the vendor panel takes the same placement');
  // The panel itself only changes its surface and its dialog roles.
  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes("floating ? 'properties--floating' : ''"));
  assert.ok(palette.includes("role={floating ? 'dialog' : undefined}"));
  assert.ok(palette.includes("aria-modal={floating ? true : undefined}"));
  // The sheet's styling is part of the compact bundle, guarded like every other
  // compact rule, and the sheet frame is shared with the other sheets.
  const css = await readMobileCss();
  assert.ok(css.includes(':root[data-layout="mobile"] .properties-layer'));
  assert.ok(css.includes(':root[data-layout="mobile"] .properties-layer__backdrop'));
  assert.ok(css.includes(':root[data-layout="mobile"] .properties--floating'));
  assert.ok(css.includes(':root[data-layout="mobile"] .properties--floating .palette__head'));
});

test('the refusal copy is one catalog sentence in both languages', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const catalog of [en, zh]) {
    assert.equal(typeof catalog[DOCKED_PANEL_REFUSAL_KEY], 'string', DOCKED_PANEL_REFUSAL_KEY);
    assert.ok(catalog[DOCKED_PANEL_REFUSAL_KEY].includes('{panel}'), 'the placeholder names the panel');
    assert.ok(catalog[DOCKED_PANEL_REFUSAL_KEY].trim().length > 0);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'identical key sets');
});

test('data-layout has one writer, on the document element', async () => {
  const hook = await readModule('layout/use-layout-mode.ts');
  const writes = hook.match(/setAttribute\(LAYOUT_ATTRIBUTE/g) ?? [];
  assert.equal(writes.length, 1, 'the hook is the only writer');
  assert.ok(hook.includes('document.documentElement.setAttribute(LAYOUT_ATTRIBUTE, next)'));

  const app = await readModule('App.tsx');
  assert.equal(app.includes('data-layout'), false, 'the shell renders no second copy');

  // Every compact rule keys on the node that actually carries the attribute. Both
  // halves of the bundle are counted: the command bar split out of `mobile.css`
  // into `mobile-commandbar.css`, and a guard there is still a guard.
  const css = (await readMobileCss()).replace(/\/\*[\s\S]*?\*\//g, '');
  const guards = css.match(/data-layout="mobile"/g) ?? [];
  assert.ok(guards.length > 10, 'the compact rules are still guarded');
  const roots = css.match(/:root\[data-layout="mobile"\]/g) ?? [];
  assert.equal(roots.length, guards.length, 'every guard starts at :root');
});

test('the drawer keeps the real model/layout strip the desktop band shows', async () => {
  const drawer = await readModule('components/MobileRibbonDrawer.tsx');
  assert.ok(drawer.includes('mobile-drawer__space'), 'a compact space strip exists');
  assert.equal(drawer.includes('ONE_LAYOUT_SPACE_KEY'), false, 'the one-space claim is gone');
  // Both layouts read the same projection from the same `cad_status`: no second
  // source, no hand-built chip list.
  assert.ok(drawer.includes("import { layoutTabsView, layoutUnsupportedTitle } from '../layout/layout-tabs.ts';"));
  assert.ok(drawer.includes('const spaces = layoutTabsView(shell.status);'));
  assert.ok(drawer.includes("t('layout.tab.model')"), 'the model space keeps the desktop label');
  assert.ok(drawer.includes('layoutUnsupportedTitle(t, space)'), 'unsupported reasons are the desktop ones');
  assert.ok(drawer.includes('shell.runCommand(command)'), 'a supported tab dispatches the same SPACE line');
  // References and the Font Manager are reachable on the compact layout without
  // the desktop palette layer: both are in-DOM sheets in this tree.
  assert.ok(drawer.includes('shell.setReferencesOpen(true)'), 'the drawer opens the references sheet');
  assert.ok(drawer.includes('shell.setFontsOpen(true)'), 'the drawer opens the Font Manager sheet');

  const tabs = await readModule('components/LayoutTabs.tsx');
  assert.ok(tabs.includes('layoutTabsView(shell.status)'), 'the desktop strip reads the same projection');

  const css = await readModule('mobile.css');
  assert.ok(css.includes('.mobile-drawer__space-chip'), 'the strip has its compact styling');
  assert.ok(css.includes('.mobile-drawer__space-note'), 'the reason is visible text, not a tooltip');
  assert.ok(css.includes('.mobile-drawer__space-scroll'), 'many layouts scroll instead of shrinking');
  assert.ok(css.includes('.references--floating'), 'the compact references sheet has its styling');
  assert.ok(css.includes('.fonts--floating'), 'the compact Font Manager sheet has its styling');
  assert.ok(css.includes('.fonts--floating .ui-icon-button'), 'the sheet close control is a 44px target');
});
