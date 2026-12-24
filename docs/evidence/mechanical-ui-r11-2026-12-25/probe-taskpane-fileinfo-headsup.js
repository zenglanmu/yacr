(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.headsupTitles = Array.from(document.querySelectorAll('.sw-headsup button')).map(function (b) { return b.getAttribute('title'); });
    var orient = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '标准视图'; });
    box.orientHaspopup = orient ? orient.getAttribute('aria-haspopup') : null;
    box.orientExpandedBefore = orient ? orient.getAttribute('aria-expanded') : null;
    var appearance = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '外观'; });
    box.appearanceFound = !!appearance;
    var pane = document.querySelector('.sw-taskpane');
    var fileBtn = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '文件信息'; }) : null;
    box.fileButtonFound = !!fileBtn;
    if (fileBtn) fileBtn.click();
    await sleep(700);
    var drawer = document.querySelector('.sw-taskpane__drawer');
    box.drawerTitle = drawer && drawer.querySelector('.sw-taskpane__drawer-title') ? drawer.querySelector('.sw-taskpane__drawer-title').textContent : null;
    box.fileInfo = !!(drawer && drawer.querySelector('.fileinfo'));
    box.innerHeaderDisplay = drawer && drawer.querySelector('.palette__head') ? getComputedStyle(drawer.querySelector('.palette__head')).display : null;
    box.drawerText = drawer ? drawer.innerText.replace(/\s+/g, ' ').trim().slice(0, 300) : null;
    box.entryTitles = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).map(function (b) { return b.getAttribute('title'); }) : [];
    if (orient) {
      orient.click();
      await sleep(300);
      box.orientExpandedOpen = orient.getAttribute('aria-expanded');
      box.orientationMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    }
    return 'r11-a-probe';
  })();
})();
