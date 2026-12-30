// Contract tests for the Quick Access Toolbar customise dropdown.
//
// The menu is a real AutoCAD-style customise menu, not a placeholder button:
// every row dispatches the existing owner of that state (`-TOOLBAR HIDE`/
// `TOOLBAR` through the shared command funnel, `setRibbonCollapsed`,
// `setCommandLineOpen`, `runAction('cleanScreen')`). The component is a
// portalled fixed popover with the shortcut menu's flip/clamp placement and
// capture-phase keyboard/dismissal rules. No React DOM is rendered: the
// component and CSS contracts are source assertions, the same style the other
// chrome suites use.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

test('the QAT customise catalog keys exist in both locales and the disabled button is gone', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'qat.customize',
    'draw.kind.toolbar',
    'ribbon.collapse',
    'ribbon.expand',
    'status.command_line',
    'status.clean_screen',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `${key} is empty in zh-CN`);
    assert.ok(en[key].trim().length > 0, `${key} is empty in en`);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs share one key set');

  const titlebar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  assert.ok(titlebar.includes("import { QuickAccessToolbar } from './QuickAccessToolbar.tsx';"));
  assert.ok(titlebar.includes('<QuickAccessToolbar />'), 'the title row mounts the shared toolbar');
  assert.ok(qat.includes("import { QatCustomizeMenu } from './QatCustomizeMenu.tsx';"));
  assert.ok(qat.includes('<QatCustomizeMenu />'), 'the trigger is the real customise menu');
  assert.equal(
    /<IconButton[^>]*icon="chevronDown"[^>]*disabled/.test(qat),
    false,
    'the permanently disabled chevron button is removed',
  );
  assert.equal(
    qat.includes("label={t('qat.customize')} size=\"sm\" disabled"),
    false,
    'no disabled customize IconButton remains',
  );
});

test('QuickAccessToolbar keeps the menu inside the QAT strip and viewer mode unchanged', async () => {
  const titlebar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  assert.ok(qat.includes('return shell.toolbarVisible ? ('), 'QAT strip still owns toolbar visibility');
  assert.ok(
    qat.indexOf('return shell.toolbarVisible ? (') < qat.indexOf('<QatCustomizeMenu />'),
    'the customize trigger lives inside the TOOLBAR strip (hiding the strip hides the trigger)',
  );
  assert.ok(qat.includes('{viewer ? null : ('), 'viewer branch remains');
  assert.ok(
    qat.indexOf('{viewer ? null : (') < qat.indexOf('<QatCustomizeMenu />'),
    'the customize menu is inside the viewer-hidden branch',
  );
  assert.equal(qat.includes("viewer ? null : <QatCustomizeMenu"), false);
  // Existing title-row features remain intact.
  assert.ok(titlebar.includes('<ThemeToggle />'));
  assert.ok(titlebar.includes('className="field-inline titlebar__language"'));
  assert.ok(titlebar.includes('{shell.mobile ? null : <InfoCenter onOpenChange={setInfoCenterOpen} />}'));
  for (const id of ['NEW', 'OPEN', 'SAVE', 'UNDO', 'REDO']) {
    assert.ok(qat.includes(`action: () => shell.runCommand('${id}')`), id);
  }
});

test('every menu row dispatches the real shell owner and uses existing catalog keys', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  assert.ok(
    source.includes("run: () => shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"),
    'toolbar visibility uses the real -TOOLBAR HIDE / TOOLBAR command pair',
  );
  assert.ok(
    source.includes('run: () => shell.setRibbonCollapsed(!shell.ribbonCollapsed)'),
    'collapse/expand toggles the shell ribbon state',
  );
  assert.ok(
    source.includes('run: () => shell.setCommandLineOpen(!shell.commandLineOpen)'),
    'command line row toggles the real chrome flag',
  );
  assert.ok(
    source.includes("run: () => shell.runAction('cleanScreen')"),
    'clean screen reuses the existing single-owner shell action',
  );

  for (const key of [
    'qat.customize',
    'draw.kind.toolbar',
    'ribbon.expand',
    'ribbon.collapse',
    'status.command_line',
    'status.clean_screen',
  ]) {
    assert.ok(source.includes(`'${key}'`), `component uses catalog key ${key}`);
  }

  // Toggles carry a real checked state; ribbon collapse is a plain action item.
  assert.ok(source.includes("role={toggle ? 'menuitemcheckbox' : 'menuitem'}"));
  assert.ok(source.includes('aria-checked={toggle ? Boolean(item.checked) : undefined}'));
  assert.ok(source.includes("kind: 'toggle'"));
  assert.ok(source.includes("kind: 'action'"));
  assert.ok(source.includes("role=\"separator\""), 'a separator divides QAT/ribbon from chrome toggles');

  // Unavailable rows are disabled and never run through to a silent no-op.
  assert.ok(source.includes('const available = !shell.viewerMode;'));
  assert.equal((source.match(/enabled: available/g) ?? []).length, 4, 'every row is gated by availability');
  assert.ok(source.includes('disabled={disabled}'));
  assert.ok(source.includes('if (!item || !item.enabled) return;'));
  assert.ok(source.includes('onClick={() => activate(item)}'));

  // Hiding the strip unmounts this trigger; the tooltip names the restore token.
  assert.ok(source.includes('(TOOLBAR)'), 'toolbar row tooltip carries the RESTORE command');
});

test('trigger is an accessible menu button opened by Enter, Space or ArrowDown', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  assert.ok(source.includes('IconButton'));
  assert.ok(source.includes('size="sm"'));
  assert.ok(source.includes('active={open}'));
  assert.ok(source.includes('aria-haspopup="menu"'));
  assert.ok(source.includes('aria-expanded={open}'));
  assert.ok(source.includes('aria-controls={MENU_ID}'));
  assert.ok(source.includes('className="ui-icon-button qat-customize__trigger"'));

  // Click toggles; Enter/Space/ArrowDown open with focus on the first enabled row.
  assert.ok(source.includes('if (open) closeMenu(true);'));
  assert.ok(source.includes("else openMenu('first');"));
  assert.ok(source.includes("key === 'ArrowDown' || key === 'ArrowUp'"));
  assert.ok(source.includes("key === 'Enter' || key === ' ' || key === 'Spacebar'"));
  assert.ok(source.includes("openMenu(key === 'ArrowUp' ? 'last' : 'first')"));
  assert.ok(source.includes('setActiveIndex(edgeEnabledIndex(items, edge));'));
  assert.ok(source.includes('node?.focus?.({ preventScroll: true });'));
  assert.ok(source.includes('Focus lands on the first enabled row'));
});

test('keyboard model moves over enabled rows and runs with Enter/Space', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true)"), 'capture-phase keydown listener');
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(source.includes('event.stopPropagation();'), 'menu keys do not leak to the shell');
  assert.ok(source.includes("key === 'Escape' || key === 'Tab'"));
  assert.ok(source.includes('closeMenu(true);'), 'keyboard close restores trigger focus');
  assert.ok(source.includes('nextEnabledIndex(items, activeIndex'), 'arrows skip disabled rows');
  assert.ok(source.includes("key === 'ArrowDown' || key === 'ArrowUp'"));
  assert.ok(source.includes("key === 'Home' || key === 'End'"));
  assert.ok(source.includes("edgeEnabledIndex(items, key === 'Home' ? 'first' : 'last')"));
  assert.ok(source.includes("key === 'Enter' || key === ' ' || key === 'Spacebar'"));
  assert.ok(source.includes('activate(items[activeIndex]);'));
  assert.ok(source.includes('itemRefs.current[index]?.focus?.({ preventScroll: true });'));
  assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'), 'IME guard');
});

test('outside press, blur, resize and scroll dismiss without swallowing the press', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  for (const marker of [
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
    'if (!inside(event.target)) dismiss();',
    'triggerRef.current?.focus?.({ preventScroll: true })',
  ]) {
    assert.ok(source.includes(marker), `expected ${marker}`);
  }
  assert.ok(source.includes('closeMenu(false)'), 'outside dismissal does not steal focus');
  const pointerStart = source.indexOf('const onPointerDown');
  const pointerLine = source.slice(pointerStart, source.indexOf('\n', pointerStart));
  assert.equal(pointerLine.includes('preventDefault'), false, 'the outside press still reaches the target');
  assert.equal(pointerLine.includes('stopPropagation'), false, 'the outside press still reaches the target');
});

test('menu is portalled and placed by the shared context-menu placement rule', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  assert.ok(source.includes("import { createPortal } from 'react-dom';"));
  assert.ok(source.includes('createPortal('));
  assert.ok(source.includes('document.body'));
  assert.ok(source.includes('open && anchor && typeof document'), 'portal only while open and anchored');
  assert.ok(source.includes("from '../commands/context-menu.ts'"));
  assert.ok(source.includes('placeContextMenu({'));
  assert.ok(source.includes('window.innerWidth') && source.includes('window.innerHeight'));
  assert.ok(source.includes('anchor.bottom + MENU_GAP'));
  assert.ok(source.includes('anchor.top - MENU_GAP - size.height'));
  assert.ok(source.includes('is-unplaced'), 'first measurement frame stays invisible');
});

test('component and stylesheet carry no hardcoded CJK', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  const css = await readModule('components/qat-customize.css');
  const titlebar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  assert.equal(CJK.test(source), false, 'QatCustomizeMenu.tsx has no hardcoded CJK');
  assert.equal(CJK.test(css), false, 'qat-customize.css has no hardcoded CJK');
  assert.equal(CJK.test(titlebar), false, 'TitleBar.tsx has no hardcoded CJK');
  assert.equal(CJK.test(qat), false, 'QuickAccessToolbar.tsx has no hardcoded CJK');
});

test('qat-customize.css uses chrome tokens and leaves the 30px title row untouched', async () => {
  const css = await readModule('components/qat-customize.css');
  const source = await readModule('components/QatCustomizeMenu.tsx');
  assert.ok(source.includes("import './qat-customize.css';"), 'the component imports its own stylesheet');

  const menuRule = css.match(/\.qat-customize-menu\s*\{([^}]*)\}/);
  assert.ok(menuRule, 'the menu rule exists');
  assert.match(menuRule[1], /position:\s*fixed;/);
  assert.match(menuRule[1], /min-width:\s*min\(220px,\s*calc\(100vw - 16px\)\);/);
  assert.match(menuRule[1], /max-width:\s*min\(320px,\s*calc\(100vw - 16px\)\);/);
  assert.match(menuRule[1], /max-height:/);
  assert.match(menuRule[1], /overflow-y:\s*auto;/);
  assert.match(menuRule[1], /background:\s*var\(--chrome-2\);/);
  assert.match(menuRule[1], /border:\s*1px solid var\(--line-soft\);/);
  assert.match(menuRule[1], /border-radius:\s*var\(--radius\);/);
  assert.match(menuRule[1], /box-shadow:.*var\(--shadow-rgb\)/);

  const itemRule = css.match(/\.qat-customize-menu__item\s*\{([^}]*)\}/);
  assert.ok(itemRule, 'the item rule exists');
  assert.match(itemRule[1], /padding:\s*5px 8px;/);
  assert.match(itemRule[1], /color:\s*var\(--text-dim\);/);

  const checkRule = css.match(/\.qat-customize-menu__check\s*\{([^}]*)\}/);
  assert.ok(checkRule, 'the check column rule exists');
  assert.match(checkRule[1], /width:\s*16px;/);

  assert.match(css, /\.qat-customize-menu__item:hover:not\(:disabled\)[\s\S]*background:\s*var\(--hover\);/);
  assert.match(css, /\.qat-customize-menu__item:focus-visible\s*\{[^}]*var\(--focus\)/);
  assert.match(css, /\.qat-customize-menu__item:disabled[\s\S]*color:\s*var\(--text-disabled\);/);
  assert.match(css, /\.qat-customize-menu__separator\s*\{[^}]*background:\s*var\(--line-soft\);/);
  assert.match(css, /\.qat-customize__trigger\[aria-expanded='true'\]\s*\{[^}]*background:\s*var\(--pressed\);/);

  for (const token of [
    '--chrome-2', '--line-soft', '--hover', '--pressed', '--text', '--text-dim',
    '--text-disabled', '--focus', '--radius', '--shadow-rgb',
  ]) {
    assert.ok(css.includes(`var(${token})`), `stylesheet uses ${token}`);
  }

  // The stylesheet never redefines the title bar or pins a raw 30px row height.
  assert.equal(/\.titlebar\b/.test(css), false, 'qat-customize.css does not touch .titlebar');
  assert.equal(/height:\s*30px/.test(css), false, 'no titlebar height change');
  assert.equal(/rgba\(\s*0\s*,\s*0\s*,\s*0/.test(css), false, 'shadows use --shadow-rgb');
});
