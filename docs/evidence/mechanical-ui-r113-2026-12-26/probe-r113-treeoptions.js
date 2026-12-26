(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var button = document.querySelector('.sw-tree__options-button');
    box.button = !!button;
    box.buttonLabel = button ? button.getAttribute('aria-label') : null;
    if (button) { button.click(); await sleep(400); }
    var menu = document.querySelector('.sw-tree__options-menu');
    box.menu = !!menu;
    var item = document.querySelector('[data-tree-option="scroll-selected"]');
    box.itemLabel = item ? item.textContent.trim() : null;
    box.checkedBefore = item ? item.getAttribute('aria-checked') : null;
    if (item) { item.click(); await sleep(500); }
    box.checkedAfter = item ? item.getAttribute('aria-checked') : null;
    box.menuClosed = document.querySelector('.sw-tree__options-menu') === null;
    try { box.stored = localStorage.getItem('yacr.mechanical.treeOptions'); } catch (e) { box.stored = 'unavailable: ' + String(e).slice(0, 80); }
    var button2 = document.querySelector('.sw-tree__options-button');
    if (button2) { button2.click(); await sleep(300); }
    var item2 = document.querySelector('[data-tree-option="scroll-selected"]');
    box.checkedReopened = item2 ? item2.getAttribute('aria-checked') : null;
    return 'treeoptions-probe';
  })();
})();
