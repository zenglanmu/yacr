(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() { var tab = document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 })); }
  function item(prefix) { return Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf(prefix) >= 0; }); }
  return (async function () {
    await sleep(1500);
    openMenu(); await sleep(250); var c = item('自定义 CommandManager'); if (c) c.click(); await sleep(400);
    var t = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; }); if (t) t.click(); await sleep(300);
    var row = Array.from(document.querySelectorAll('.cm-customize__check')).find(function (el) { return el.textContent.trim() === '显示快速配置'; });
    var input = row ? row.querySelector('input') : null;
    box.found = !!input;
    box.initial = input ? !!input.checked : null;
    if (input) input.click();
    await sleep(250);
    box.afterUncheck = input ? !!input.checked : null;
    var close = document.querySelector('.cm-customize__head button'); if (close) close.click(); await sleep(300);
    var treeRow = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    if (treeRow) treeRow.click();
    await sleep(600);
    box.quickRoot = !!document.querySelector('.sw-breadcrumbs__quick-configurations');
    return 'r64-a-probe';
  })();
})();
