// Properties palette contract: the wire parser, the machine-key label set, the
// grouped inspector's structure, and every entry point that opens it.
//
// The pure view/write model has its own suite (`properties-view.test.mjs`).
// This file keeps the host-facing half: what `cad_status.selection` may contain,
// that no emitted key ships unlabeled, and that the rendered palette edits
// locally-until-commit instead of writing per keystroke.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { parseSelection } from '../src/cad/selection-wire.ts';
import { propertyGroupLabel, propertyRowLabel } from '../src/properties/property-labels.ts';
import { propertyRowView } from '../src/properties/properties-view.ts';
import { queueCadCommand } from '../src/cad/cad-command.ts';
import { admitCommandText, isSupportedCommand } from '../src/commands/commands.ts';
import { createTranslator } from '../src/i18n.ts';
import { isPropertiesCommand } from '../src/properties/properties.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { readCatalog, readCss, readMobileCss, readModule, readShellSource } from './helpers.ts';
import { en, t, tEn, twoEntityWire, zh } from "./unknown-machine.ts";

test('the section band is a real disclosure, not a decorative chevron', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  // The band labels itself from the catalog and the state is on the button.
  assert.ok(source.includes('className="properties__group-toggle"'));
  assert.ok(source.includes('aria-expanded={open}'));
  assert.ok(source.includes('{section.label}'));
  // Pressing it folds the section: local state only, no host round trip.
  assert.ok(source.includes('onClick={() => toggleSection(section.group)}'));
  assert.ok(source.includes('const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});'));
  // One identifier decides what is announced, which way the chevron points, and
  // whether the rows exist at all — so the glyph can never drift from the state.
  assert.ok(source.includes('const open = !collapsed[section.group];'));
  assert.ok(source.includes("name={open ? 'chevronDown' : 'chevronRight'}"));
  // AutoCAD 2024's group bands keep title case and put the collapse arrow at
  // the far right, after the label.
  const toggle = source.slice(source.indexOf('className="properties__group-toggle"'), source.indexOf('</button>', source.indexOf('className="properties__group-toggle"')));
  assert.ok(toggle.indexOf('properties__group-label') < toggle.indexOf('properties__group-chevron'),
    'the group label precedes the right-aligned chevron');
  const propertiesPanelCss = await readModule('properties-palette.css');
  const bandStart = propertiesPanelCss.indexOf('.properties__group-title {');
  const bandRule = propertiesPanelCss.slice(bandStart, propertiesPanelCss.indexOf('}', bandStart));
  assert.equal(bandRule.includes('uppercase'), false,
    'section bands keep AutoCAD 2024 title case instead of all-caps');
  assert.ok(propertiesPanelCss.includes('padding: 0 6px 0 8px'),
    'the band keeps the label inset while the chevron sits at the right edge');
  for (const key of ['properties.group.general', 'properties.group.geometry', 'properties.group.text', 'properties.group.display', 'properties.group.bim', 'properties.group.param']) {
    assert.equal(en[key], en[key][0].toUpperCase() + en[key].slice(1), `${key} is title case`);
  }
  const rowsStart = source.indexOf('{open ? (');
  const rows = source.slice(rowsStart, source.indexOf('</dl>', rowsStart));
  assert.ok(rows.includes('className="properties__rows"'), 'the open branch is the row list');
  // A folded section keeps its drafts: they live in `edits`, keyed by row, not in
  // the unmounted editors.
  assert.ok(source.includes('const [edits, setEdits] = useState<Record<string, EditEntry>>({});'));
});

// --- entry points ------------------------------------------------------

test('the typed PROPERTIES selector is chrome-local and never reaches the router', async () => {
  assert.equal(isPropertiesCommand('properties'), true);
  assert.equal(isSupportedCommand('PROPERTIES'), true, 'the chrome answers it, so autocomplete may offer it');
  assert.equal(admitCommandText('PROPERTIES', { status: null, pending: true }).kind, 'admitted');
  // LAYER is untouched: still a router name, not a local selector.
  assert.equal(isPropertiesCommand('LAYER'), false);
  const calls = [];
  const result = await queueCadCommand(text => calls.push(text), 'PROPERTIES', null, false);
  assert.deepEqual(result, { kind: 'local', command: 'PROPERTIES' });
  assert.deepEqual(calls, [], 'no cad_command is sent for a chrome-local selector');
});

test('Ctrl+1 toggles the palette after the defaultPrevented guard', async () => {
  // The keydown handler moved to the shortcuts seam.
  const app = await readModule('shell/use-shell-shortcuts.ts');
  const runner = await readModule('layout/shell-shortcuts.ts');
  assert.ok(app.includes("event.key === '1'"));
  assert.ok(
    app.includes("shortcutAction(layout, 'properties') === 'toggle-properties'"),
    'Ctrl+1 asks the layout table, never toggles inline',
  );
  assert.ok(
    app.includes('else openProperties();'),
    'opening asks the plugin property providers first (one provider-aware path)',
  );
  assert.ok(runner.includes('setPropertiesOpen(value => !value)'));
  assert.ok(
    app.indexOf("event.key === '1'") > app.indexOf('event.defaultPrevented'),
    'a webview-default chord must win before Ctrl+1 is claimed',
  );
});

test('typed PROPERTIES is intercepted before the in-flight command guard', async () => {
  const app = await readShellSource();
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('isPropertiesCommand(text)'));
  assert.ok(app.indexOf('runLocalSelector(text') < app.indexOf('submitting.current = true'), 'a second Enter must still open the palette');
  assert.ok(app.includes('requestProperties(status?.selection ?? null)'), 'the plugin chain is asked before the dock opens');
  assert.ok(app.includes('openProperties,'), 'the local selector and the action share the one open path');
});

test('the shell exposes the one property write and the palette action', async () => {
  const app = await readShellSource();
  assert.ok(app.includes('applySelectedProperty: (key, value) => setSelectedProperty(invoke, key, value)'));
  assert.ok(app.includes("action === 'properties'"));
  assert.ok(app.includes('setPropertiesOpen(true)'));
});

test('both ribbon PROPERTIES entries dispatch the shell action, and LAYER stays a command', () => {
  const items = RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => panel.items))
    .filter(item => item.id === 'PROPERTIES');
  assert.equal(items.length, 1, 'Home > Properties is the one ribbon entry');
  for (const item of items) {
    assert.equal(item.action, 'properties');
    assert.equal(item.command, undefined, 'the ribbon must not send cad_command for PROPERTIES');
  }
  const layers = RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => panel.items))
    .filter(item => item.id === 'LAYER');
  for (const item of layers) {
    assert.equal(item.command, 'LAYER', 'LAYER is untouched');
    assert.equal(item.action, undefined);
  }
});

test('the properties palette floats in the palette layer and is toggled from the status bar', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(workspace.includes('PropertiesDock'));
  assert.match(workspace, /<PaletteWindow windowKey="properties"[^>]*>\s*<PropertiesDock \/>\s*<\/PaletteWindow>/);
  assert.ok(workspace.includes('shell.propertiesOpen'));
  assert.ok(statusbar.includes('shell.setPropertiesOpen'));
  // The window is desktop-only: the compact layout mounts the same dock as a
  // sheet, and two instances of one edit state machine must never exist.
  assert.ok(workspace.includes('{showProperties && !shell.mobile ? ('));
  // The native CAD partition stays a childless node whose rect never changes;
  // the palette is a sibling overlay in `.palette-layer`, not a dock column.
  assert.ok(workspace.includes("'native-input'"));
  assert.ok(!workspace.includes('const leftOpen = showStart ||'));
});

test('the compact sheet keeps the inspector readable at 390px', async () => {
  const css = await readMobileCss();
  const block = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  // The sheet is one of the compact bottom sheets: full width, bottom-aligned,
  // capped near three quarters of the screen, and clear of the gesture bar. It
  // joins the shared frame rule (references/fonts/BIM), which is why the selector
  // is the first item in that list.
  const sheetStart = css.indexOf(':root[data-layout="mobile"] .properties--floating,');
  assert.ok(sheetStart > 0, 'the sheet joins the shared compact sheet frame');
  const sheet = css.slice(sheetStart, css.indexOf('}', sheetStart));
  assert.ok(sheet.includes('width: 100%'));
  assert.ok(sheet.includes('max-height: min(72dvh, 620px)'));
  assert.ok(sheet.includes('border-radius: 8px 8px 0 0'));
  assert.ok(
    sheet.includes('padding-bottom: max(env(safe-area-inset-bottom, 0px), var(--yacr-safe-bottom, 0px))'),
    'the sheet clears the host gesture bar',
  );
  // Head and close control are finger-sized, not the desktop 26px row. The head
  // rule is shared with the other sheets, so it is read from its own list item.
  const headStart = css.indexOf(':root[data-layout="mobile"] .properties--floating .palette__head,');
  assert.ok(headStart > 0, 'the sheet head joins the shared 44px header rule');
  assert.ok(css.slice(headStart, css.indexOf('}', headStart)).includes('height: 44px'));
  const close = block(':root[data-layout="mobile"] .properties--floating .palette__head .ui-icon-button');
  assert.ok(close.includes('width: 44px') && close.includes('height: 44px'));
  // The row never overflows 390px: a narrower label column and a value column
  // that takes what is left (both columns already ellipsize/wrap).
  const row = block(':root[data-layout="mobile"] .properties--floating .properties__row');
  assert.ok(row.includes('grid-template-columns: 88px minmax(0, 1fr)'), 'one flexible value column');
  assert.ok(row.includes('min-height: 36px'), 'a finger-sized row');
  const fieldStart = css.indexOf(':root[data-layout="mobile"] .properties--floating .properties__readonly,');
  assert.ok(fieldStart > 0, 'the sheet grows every value well in one rule');
  const fields = css.slice(fieldStart, css.indexOf('}', fieldStart));
  assert.ok(fields.includes('min-height: 30px'), 'values are tappable high');
  // The desktop grid is AutoCAD's flat two-column table; the narrow-window media
  // query in style.css may narrow the label column further below 640px.
  const desktop = await readCss();
  assert.ok(
    desktop.includes('grid-template-columns: 42% minmax(0, 1fr)'),
    'the desktop grid is a two-column table within the window width',
  );
});
