(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function clickEntry(title) {
    var pane = document.querySelector('.sw-taskpane');
    var b = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (x) { return x.getAttribute('title') === title; }) : null;
    if (b) b.click();
    return !!b;
  }
  return (async function () {
    await sleep(1500);
    box.entries = Array.from(document.querySelectorAll('.sw-taskpane__button')).map(function (b) { return b.getAttribute('title'); });
    box.clickedViewPalette = clickEntry('视图调色板');
    await sleep(600);
    var drawer = document.querySelector('.sw-taskpane__drawer');
    box.viewDrawerText = drawer ? drawer.innerText.replace(/\s+/g, ' ').trim().slice(0, 500) : null;
    box.viewDrawerDevWords = drawer ? /宿主|尚未实现|未实现|未建模|未接线/.test(drawer.innerText) : null;
    box.clickedParameters = clickEntry('参数管理器');
    await sleep(700);
    var d2 = document.querySelector('.sw-taskpane__drawer');
    box.paramsTitle = d2 && d2.querySelector('.sw-taskpane__drawer-title') ? d2.querySelector('.sw-taskpane__drawer-title').textContent : null;
    box.paramsPanel = !!(d2 && d2.querySelector('.params'));
    box.paramsInnerHeadDisplay = d2 && d2.querySelector('.palette__head') ? getComputedStyle(d2.querySelector('.palette__head')).display : null;
    box.paramsDrawerText = d2 ? d2.innerText.replace(/\s+/g, ' ').trim().slice(0, 400) : null;
    var r = d2 ? d2.getBoundingClientRect() : null;
    box.drawerRect = r ? { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) } : null;
    return 'r9-a-probe';
  })();
})();
