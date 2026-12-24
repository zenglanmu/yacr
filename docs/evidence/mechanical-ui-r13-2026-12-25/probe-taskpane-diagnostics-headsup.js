(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function icons() {
    return Array.from(document.querySelectorAll('.sw-tree__row')).map(function (r) {
      var icon = r.querySelector('.sw-tree__row-icon, .sw-tree__feature-icon');
      if (!icon) return null;
      return { label: (r.querySelector('.sw-tree__name') || {}).textContent || '', cls: icon.getAttribute('class'), color: getComputedStyle(icon).color };
    }).filter(Boolean);
  }
  return (async function () {
    await sleep(1500);
    box.headsup = Array.from(document.querySelectorAll('.sw-headsup button')).map(function (b) { return { title: b.getAttribute('title'), disabled: !!b.disabled }; });
    var hideShow = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '隐藏/显示'; });
    box.hideShowFound = !!hideShow;
    if (hideShow) {
      hideShow.click();
      await sleep(350);
      box.hideShowMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: !!b.disabled }; });
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
      await sleep(250);
    }
    box.treeIcons = icons();
    var pane = document.querySelector('.sw-taskpane');
    function clickEntry(title) {
      var b = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (x) { return x.getAttribute('title') === title; }) : null;
      if (b) b.click();
      return !!b;
    }
    box.clickedDiagnostics = clickEntry('诊断');
    await sleep(700);
    var drawer = document.querySelector('.sw-taskpane__drawer');
    box.diagTitle = drawer && drawer.querySelector('.sw-taskpane__drawer-title') ? drawer.querySelector('.sw-taskpane__drawer-title').textContent : null;
    box.diagPanel = !!(drawer && drawer.querySelector('.diagnostics'));
    box.diagInnerHead = drawer && drawer.querySelector('.palette__head') ? getComputedStyle(drawer.querySelector('.palette__head')).display : null;
    box.diagClose = drawer && drawer.querySelector('.diagnostics__close') ? getComputedStyle(drawer.querySelector('.diagnostics__close')).display : null;
    box.diagText = drawer ? drawer.innerText.replace(/\s+/g, ' ').trim().slice(0, 260) : null;
    box.clickedRecorder = clickEntry('动作录制器');
    await sleep(500);
    var d2 = document.querySelector('.sw-taskpane__drawer');
    box.recTitle = d2 && d2.querySelector('.sw-taskpane__drawer-title') ? d2.querySelector('.sw-taskpane__drawer-title').textContent : null;
    box.recPanel = !!(d2 && d2.querySelector('.recorder'));
    box.recInnerHead = d2 && d2.querySelector('.palette__head') ? getComputedStyle(d2.querySelector('.palette__head')).display : null;
    clickEntry('诊断');
    await sleep(500);
    box.returnedTitle = (document.querySelector('.sw-taskpane__drawer-title') || {}).textContent || null;
    return 'r13-a-probe';
  })();
})();
