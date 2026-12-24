(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var pane = document.querySelector('.sw-taskpane');
    var vp = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '视图调色板'; }) : null;
    if (vp) vp.click();
    await sleep(700);
    var body = document.querySelector('.sw-taskpane__drawer .drawing-view-palette');
    box.viewPalette = !!body;
    box.tiles = Array.from(document.querySelectorAll('.drawing-view-palette__view')).map(function (b) { return b.textContent.trim(); });
    box.grid = !!document.querySelector('.drawing-view-palette__views');
    var hint = document.querySelector('.drawing-view-palette__hint');
    box.hint = hint ? { text: hint.textContent.trim(), bg: getComputedStyle(hint).backgroundColor } : null;
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    if (row) row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 420 }));
    await sleep(450);
    box.featureMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), icon: !!b.querySelector('.context-menu__icon') }; });
    return 'r19-b-probe';
  })();
})();
