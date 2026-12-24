(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    var internals = window.__TAURI_INTERNALS__;
    await sleep(1500);
    var rect = function (sel) { var el = document.querySelector(sel); if (!el) return null; var r = el.getBoundingClientRect(); return { top: Math.round(r.top), height: Math.round(r.height), left: Math.round(r.left), width: Math.round(r.width) }; };
    box.topbar = {
      menubar: rect('.domain-menubar'),
      titlebar: rect('.titlebar'),
      ribbon: rect('.domain-ribbon'),
      brand: (document.querySelector('.domain-menubar__brand-label') || {}).textContent || null,
      qat: Array.from(document.querySelectorAll('.qat button')).map(function (b) { return b.getAttribute('title'); })
    };
    box.treeRoot = {
      name: (document.querySelector('.sw-tree__root .sw-tree__name') || {}).textContent || null,
      title: (document.querySelector('.sw-tree__root') || {}).getAttribute ? document.querySelector('.sw-tree__root').getAttribute('title') : null
    };
    var unitChip = document.querySelector('.statusbar__mech-unit');
    box.unitChip = unitChip ? unitChip.textContent.trim() : null;
    var sep = document.querySelector('.sw-tray__splitter');
    var aside = document.querySelector('.sw-tray');
    if (sep && aside) {
      box.splitterBefore = Math.round(aside.getBoundingClientRect().width);
      sep.focus();
      sep.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }));
      await sleep(200);
      box.splitterAfter = Math.round(aside.getBoundingClientRect().width);
      sep.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true }));
      await sleep(200);
      box.splitterRestored = Math.round(aside.getBoundingClientRect().width);
    } else {
      box.splitter = null;
    }
    try {
      var tree = await internals.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var candidate = rows.find(function (r) { return r.kind === 'body'; }) || rows.find(function (r) { return r.kind === 'feature'; });
      if (candidate) {
        var ack = await internals.invoke('cad_select_entities', { entityIds: [candidate.id] });
        box.selectAck = ack;
        await sleep(1600);
        var selChip = document.querySelector('.statusbar__mech-selection');
        box.selectionChip = selChip ? selChip.textContent.trim() : null;
        var bc = document.querySelector('.sw-breadcrumbs');
        box.breadcrumb = bc ? bc.innerText.replace(/\s+/g, ' ').trim() : null;
      }
    } catch (err) { box.selectionError = String(err); }
    // Right-click menu: hide the active tab, verify fallback, restore it, then
    // reopen the menu so the capture shows the real checkable list.
    function openMenu() {
      var active = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab');
      if (!active) return false;
      active.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 180, clientY: 170 }));
      return true;
    }
    function menuItem(labelPart) {
      return Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.indexOf(labelPart) >= 0; });
    }
    if (openMenu()) {
      await sleep(300);
      box.menuItems = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), checked: b.getAttribute('aria-checked'), disabled: b.disabled }; });
      var featureItem = menuItem('特征');
      if (featureItem) { featureItem.click(); await sleep(400); }
      box.activeAfterHide = (document.querySelector('.ribbon-tab.is-active') || {}).textContent || null;
      box.visibleTabsAfterHide = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (b) { return b.textContent.trim(); });
      openMenu();
      await sleep(300);
      var restoreItem = menuItem('特征');
      if (restoreItem) { restoreItem.click(); await sleep(400); }
      box.visibleTabsAfterRestore = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (b) { return b.textContent.trim(); });
      var activeNow = document.querySelector('.ribbon-tab.is-active');
      if (activeNow) activeNow.click();
      await sleep(300);
      openMenu();
      await sleep(300);
      box.menuOpenAtCapture = !!document.querySelector('.context-menu');
    }
    return 'round3-probe-done';
  })();
})();
