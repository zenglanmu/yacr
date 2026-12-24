(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function tabs() { return Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); }); }
  function items() { return Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim().replace(/^✓/, '').trim(), ariaDisabled: b.getAttribute('aria-disabled'), icon: !!b.querySelector('.context-menu__icon') }; }); }
  function openTabMenu() { var tab = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 170 })); }
  function clickItem(label) { var b = Array.from(document.querySelectorAll('.context-menu__item')).find(function (x) { return x.textContent.trim().replace(/^✓/, '').trim() === label; }); if (b) b.click(); return !!b; }
  return (async function () {
    await sleep(1500);
    box.tabsStart = tabs();
    openTabMenu(); await sleep(250); box.clickMoveRight = clickItem('向右移动页签'); await sleep(400);
    openTabMenu(); await sleep(250); box.clickHideSketch = clickItem('草图'); await sleep(400);
    openTabMenu(); await sleep(250); box.clickCompact = clickItem('使用大按钮带文字'); await sleep(400);
    box.modified = { tabs: tabs(), compact: document.querySelector('.domain-ribbon').className.includes('compact-buttons') };
    openTabMenu(); await sleep(300);
    box.resetMenu = items();
    box.clickReset = clickItem('恢复默认页签设置');
    await sleep(600);
    box.afterReset = { tabs: tabs(), compact: document.querySelector('.domain-ribbon').className.includes('compact-buttons'), menuOpen: !!document.querySelector('.context-menu') };
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    if (row) row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 420 }));
    await sleep(350);
    box.featureMenu = items();
    return 'r15-a-probe';
  })();
})();
