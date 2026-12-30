// Drawing-tab strip (`DocTabs`) audit.
//
// Source and stylesheet contracts, the same shape as the other chrome suites
// (no DOM library and no browser):
//
//   * the active document is marked with real `aria-selected` state on the
//     Start and drawing tabs, the single-drawing session invents no switching
//     or new-tab control, and the drawing name is the host label's basename with
//     the host's full identity kept in `title` and the accessible name;
//   * close (button, middle click, context menu) dispatches the real `CLOSE`
//     command through the shared shell funnel; there is no local confirmation
//     and no dirty/unsaved projection to fabricate (the host has none);
//   * the strip is keyboard reachable: the shared ContextMenu opens from
//     Shift+F10/ContextMenu on the drawing tab and hands focus back on Escape/Tab,
//     with `aria-haspopup`/`aria-expanded` wired;
//   * a long drawing name ellipsizes inside the 260px tab, the strip list
//     scrolls horizontally instead of overflowing a narrow window, and the
//     close/cancel controls keep a >=22px touch target;
//   * the component/CSS stay free of hardcoded CJK, competitor product names,
//     new catalog keys, direct host I/O or status writes, and the tab rules keep
//     their doctab/import-progress scopes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { documentTabLabel } from '../src/cad/document-tab-label.ts';
import { docTabMenu } from '../src/cad/doc-tab-menu.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const COMPETITOR_PRODUCT = /SolidWorks|SOLIDWORKS|Dassault|3DS|SketchUp|Revit|AutoCAD|help\.autodesk\.com/i;
const DIRECT_HOST_IO = /\b(invoke|fetch|XMLHttpRequest|localStorage|sessionStorage)\b|document\.title|cad_status|cad_command|cad_set_/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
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

function declarationsFor(css, target) {
  const found = rules(css).filter(entry =>
    entry.selector.split(',').map(part => part.trim()).includes(target));
  assert.ok(found.length > 0, `missing rule: ${target}`);
  const decl = {};
  for (const entry of found) {
    for (const part of entry.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon === -1) continue;
      decl[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return decl;
}

function px(value) {
  const match = /^(\d+(?:\.\d+)?)px$/.exec(value ?? '');
  return match ? Number(match[1]) : NaN;
}

function literalKeys(source) {
  return [...source.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1]);
}

test('the open drawing tab is the active tab; the single-document session has no fake switch or new-tab control', async () => {
  const component = await readModule('components/DocTabs.tsx');

  // The strip is the labelled tablist with the Start tab and (with a document)
  // exactly one drawing tab. The active state is the real host document fact.
  assert.ok(component.includes('role="tablist"'));
  assert.ok(component.includes('aria-label={t(\'doctabs.label\')}'));
  assert.ok(component.includes('const fullLabel = shell.documentLabel;'));
  assert.ok(component.includes('const label = documentTabLabel(fullLabel);'));
  assert.ok(component.includes('<Icon name="start" size={14} />'));
  assert.ok(component.includes('<span>{t(\'doctabs.start\')}</span>'));
  assert.ok(component.includes("className={['doc-tab', label ? 'is-muted' : 'is-active'].filter(Boolean).join(' ')}"));
  assert.ok(component.includes('aria-selected={!label}'));
  assert.ok(component.includes('aria-disabled={label ? true : undefined}'));
  assert.ok(component.includes("title={label ? t('doctabs.start_unavailable') : t('start.title')}"));
  assert.equal([...component.matchAll(/role="tab"/g)].length, 2, 'the Start tab and the drawing tab');
  assert.match(component, /role="tab"\s+aria-selected\s*\n/, 'the drawing tab is the selected tab');
  assert.ok(component.includes('doc-tab doc-tab--document is-active'));
  assert.ok(component.includes('<Icon name="drawing" size={14} />'));
  assert.ok(component.includes('<span className="doc-tab__label">{label}</span>'));

  // One drawing per session, and tabs were cancelled: no `+` here promises a
  // second tab the product does not have, and the Start tab dispatches no
  // invented switch command.
  assert.equal(component.includes('icon="plus"'), false);
  assert.equal(component.includes('doctabs.new_tab'), false);
  assert.equal(component.includes('doctabs.one_document'), false);
  assert.equal(component.includes('ONE_DOCUMENT_KEY'), false);
  assert.equal(/onClick=\{\(\) => shell\.runCommand\('(?:NEW|OPEN)'\)\}/.test(component), false);
  // The read-only viewer has no drawing-tab strip.
  assert.ok(component.includes('if (shell.viewerMode) return null;'));

  // The basename derivation the component calls keeps the exact host label
  // available for `title`: last path segment only, anomalous labels verbatim.
  assert.equal(documentTabLabel('/home/u/drawings/plan.dwg'), 'plan.dwg');
  assert.equal(documentTabLabel('C:\\Users\\u\\plan.dwg'), 'plan.dwg');
  assert.equal(documentTabLabel('fixture.dwg'), 'fixture.dwg');
  assert.equal(documentTabLabel('/tmp/dir/'), 'dir');
  assert.equal(documentTabLabel(null), null);
  assert.equal(documentTabLabel(''), null);
  assert.equal(documentTabLabel('///'), '///');
  const longName = 'a-very-long-drawing-name-that-must-still-be-ellipsized-in-the-tab.dwg';
  assert.equal(documentTabLabel(`/projects/${longName}`), longName);
});

test('close uses the real CLOSE command through the shared funnel with no local confirmation or dirty marker', async () => {
  const component = await readModule('components/DocTabs.tsx');
  const code = stripComments(component);
  const menu = docTabMenu(() => true);
  const items = menu.sections.flatMap(section => section.items);

  // The catalog knows CLOSE and it is document-scoped (unavailable on Start).
  assert.ok(COMMAND_CATALOG.some(entry => entry.id === 'CLOSE'));
  assert.ok(DOCUMENT_SCOPED_COMMANDS.includes('CLOSE'));
  assert.equal(items.find(item => item.id === 'doc.close').command, 'CLOSE');

  // The drawing tab's close button, middle click and context menu all resolve
  // to the one shell funnel, never a second router or a direct host call.
  assert.equal([...code.matchAll(/shell\.runCommand\('CLOSE'\)/g)].length, 2, 'button and middle-click dispatch CLOSE');
  assert.ok(code.includes('shell.runCommand(item.command)'));
  assert.ok(code.includes('shell.canCommand(command)'));
  // No fabricated confirmation / unsaved marker: the host exposes no dirty
  // projection and CLOSE closes directly (it refuses only while loading), so
  // DocTabs must not pretend to know or ask.
  assert.equal(/unsaved|dirty/i.test(code), false, 'no fake unsaved/dirty marker');
  assert.equal(/window\.confirm|confirm\s*\(|closeConfirm|close_confirm|confirmClose/i.test(code), false, 'no local close confirmation');
  const context = await readModule('context.ts');
  assert.equal(/unsaved|dirty/i.test(stripComments(context)), false, 'the shell value carries no dirty/unsaved document state');

  // The close control carries its accessible name + tooltip through IconButton.
  const primitives = await readModule('components/primitives.tsx');
  assert.ok(component.includes("label={t('doctabs.close')}"));
  assert.ok(primitives.includes('title={label}'));
  assert.ok(primitives.includes('aria-label={label}'));
  assert.ok(component.includes('className="doc-tab__close"'));
  assert.ok(component.includes('event.stopPropagation();'));
});

test('the drawing tab opens the shared menu from the keyboard and restores focus on Escape/Tab', async () => {
  const component = await readModule('components/DocTabs.tsx');
  const code = stripComments(component);

  assert.ok(code.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(code.includes('aria-haspopup="menu"'));
  assert.ok(code.includes('aria-expanded={menu !== null}'));
  assert.ok(code.includes("event.key !== 'ContextMenu'"));
  assert.ok(code.includes("event.shiftKey && event.key === 'F10'"));
  assert.ok(code.includes('event.preventDefault();'));
  assert.ok(code.includes('const rect = event.currentTarget.getBoundingClientRect();'));
  assert.ok(code.includes('setMenu({ x: rect.left, y: rect.bottom });'));
  assert.ok(code.includes('ref={tabRef}'));
  assert.ok(code.includes('const tabRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(code.includes('onDismiss={({ restoreFocus }) => {'));
  assert.ok(code.includes('if (restoreFocus) tabRef.current?.focus?.({ preventScroll: true });'));
  // The pointer path still anchors the menu at the pointer.
  assert.ok(code.includes('setMenu({ x: event.clientX, y: event.clientY });'));
});

test('long names ellipsize with the full title, narrow strips scroll and touch targets stay >=22px', async () => {
  const component = await readModule('components/DocTabs.tsx');
  const css = await readCss();

  // Display is the basename inside a capped flex item; the full host label is
  // the tab title and accessible name.
  assert.ok(component.includes('aria-label={fullLabel ?? label}'));
  assert.ok(component.includes('title={fullLabel ?? label}'));
  const tab = declarationsFor(css, '.doc-tab');
  assert.equal(tab['max-width'], '260px');
  assert.equal(tab.flex, '0 0 auto');
  assert.ok(px(tab.height) >= 22, 'tab height >= 22px');
  const label = declarationsFor(css, '.doc-tab__label');
  assert.equal(label.overflow, 'hidden');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');
  assert.equal(label['min-width'], '0');

  // Narrow windows: the list is the shrinking, horizontally scrollable region;
  // the strip never pushes past the viewport.
  const list = declarationsFor(css, '.doctabs__list');
  assert.equal(list.flex, '1 1 auto');
  assert.equal(list['min-width'], '0');
  assert.equal(list['overflow-x'], 'auto');
  assert.equal(list['overflow-y'], 'hidden');
  assert.equal(declarationsFor(css, '.doc-tab:focus-visible').outline, '1px solid var(--focus)');

  // Touch floor: close button and import-cancel button override the 18px xs
  // primitive with a 22px square; per the selector their rule must be at least
  // as specific as `.ui-icon-button.ui-button--xs`.
  const close = declarationsFor(css, '.doc-tab__close.ui-icon-button');
  assert.ok(px(close.width) >= 22, 'close width >= 22px');
  assert.ok(px(close.height) >= 22, 'close height >= 22px');
  const cancel = declarationsFor(css, '.doctabs__cancel.ui-icon-button');
  assert.ok(px(cancel.width) >= 22, 'cancel width >= 22px');
  assert.ok(px(cancel.height) >= 22, 'cancel height >= 22px');
  assert.ok(component.includes('className="doc-tab__close"'));
  assert.ok(component.includes('className="doctabs__cancel"'));
  // The import affordance reads the real progress projection and cancels
  // through the shell's own cancel action.
  assert.ok(component.includes('importProgressView('));
  assert.ok(component.includes("label={t('import.cancel')}"));
  assert.ok(component.includes('onClick={() => shell.cancelImport()}'));
  assert.ok(component.includes('role="progressbar"'));
});

test('DocTabs and its stylesheet stay scoped, reject new keys/CJK/product names and perform no host I/O', async () => {
  const component = await readModule('components/DocTabs.tsx');
  const menuSource = await readModule('cad/doc-tab-menu.ts');
  const css = await readCss();
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  // No hardcoded CJK or competitor product names in the component, its pure
  // menu model or its stylesheet.
  for (const [name, source] of [
    ['DocTabs.tsx', component],
    ['doc-tab-menu.ts', menuSource],
  ]) {
    assert.equal(CJK.test(source), false, `${name} carries no hardcoded CJK`);
    assert.equal(COMPETITOR_PRODUCT.test(stripComments(source)), false, `${name} carries no competitor product name`);
    assert.equal(DIRECT_HOST_IO.test(stripComments(source)), false, `${name} performs no direct host I/O or status write`);
    assert.equal(/\bsetStatus\b|\bwindow\.__|document\.body|document\.documentElement/.test(stripComments(source)), false, `${name} owns no status/DOM write`);
  }

  // The strip's own CSS block is the only place its classes are defined and
  // every selector in it belongs to the strip/import-progress scope.
  const start = css.indexOf('/* Drawing tabs');
  const end = css.indexOf('/* Workspace', start);
  assert.ok(start >= 0 && end > start, 'the drawing-tab block exists');
  const block = css.slice(start, end);
  assert.equal(CJK.test(block), false, 'the doctab stylesheet carries no hardcoded CJK');
  assert.equal(COMPETITOR_PRODUCT.test(stripComments(block)), false, 'the doctab stylesheet carries no competitor product name');
  const entries = rules(block);
  assert.ok(entries.length > 0, 'the drawing-tab block has rules');
  for (const entry of entries) {
    for (const part of entry.selector.split(',')) {
      const selector = part.trim();
      assert.ok(
        selector.startsWith('.doctabs') || selector.startsWith('.doc-tab') || selector.startsWith('.import-progress'),
        `unscoped doctab selector: ${selector}`,
      );
    }
  }
  const outside = css.slice(0, start) + css.slice(end);
  assert.equal(outside.includes('doctabs'), false, 'no doctabs rule leaks out of the strip block');
  assert.equal(outside.includes('doc-tab'), false, 'no doc-tab rule leaks out of the strip block');

  // No invented catalog keys: every literal t() key in the component and every
  // menu item key exists in both catalogs, and the component's key set is fixed
  // (no new key, no catalog total hardcoded).
  const componentKeys = [...new Set(literalKeys(component))].sort();
  assert.deepEqual(componentKeys, [
    'doctabs.close',
    'doctabs.label',
    'doctabs.start',
    'doctabs.start_unavailable',
    'import.cancel',
    'import.panel',
    'scene.load.complete',
    'start.title',
  ]);
  const menuKeys = docTabMenu(() => true).sections.flatMap(section => section.items.map(item => item.key));
  for (const key of new Set([...componentKeys, ...menuKeys])) {
    assert.equal(typeof zh[key], 'string', `zh-CN has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
    assert.ok(zh[key].trim().length > 0, `${key} is non-empty in zh-CN`);
    assert.ok(en[key].trim().length > 0, `${key} is non-empty in en`);
  }
});
