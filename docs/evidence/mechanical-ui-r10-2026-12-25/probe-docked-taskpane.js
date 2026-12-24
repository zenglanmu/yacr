(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function rect(sel) { var el = document.querySelector(sel); if (!el) return null; var r = el.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height), right: Math.round(r.right) }; }
  function overlap(a, b) { return !!a && !!b && a.x < b.right && b.x < a.right && a.y < b.y + b.h && b.y < a.y + a.h; }
  return (async function () {
    await sleep(1500);
    var canvas0 = rect('.workspace__canvas');
    var rail0 = rect('.sw-taskpane');
    var dock0 = rect('.sw-taskpane-dock');
    box.before = { canvas: canvas0, rail: rail0, dock: dock0, viewcube: rect('.viewcube') };
    var pane = document.querySelector('.sw-taskpane');
    var paramsBtn = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '参数管理器'; }) : null;
    if (paramsBtn) paramsBtn.click();
    await sleep(700);
    var canvas1 = rect('.workspace__canvas');
    var rail1 = rect('.sw-taskpane');
    var drawer = rect('.sw-taskpane__drawer');
    var cube = rect('.viewcube');
    box.after = { canvas: canvas1, rail: rail1, drawer: drawer, dock: rect('.sw-taskpane-dock'), viewcube: cube };
    box.railLeftOfDrawer = !!rail1 && !!drawer && rail1.x + rail1.w <= drawer.x + 1;
    box.drawerOverlapsCanvas = overlap(drawer, canvas1);
    box.drawerOverlapsViewCube = overlap(drawer, cube);
    box.canvasShrank = !!canvas0 && !!canvas1 && canvas1.w < canvas0.w;
    box.drawerTitle = (document.querySelector('.sw-taskpane__drawer-title') || {}).textContent || null;
    box.paramsPanel = !!document.querySelector('.sw-taskpane__drawer .params');
    return 'r10-a-probe';
  })();
})();
