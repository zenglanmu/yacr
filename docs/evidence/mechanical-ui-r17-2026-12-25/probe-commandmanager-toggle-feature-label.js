(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function menuItems() { return Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); }); }
  function clickMenuButton(label) {
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === label; });
    if (b) b.click();
    return !!b;
  }
  function clickMenuLabel(label) {
    var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === label; });
    var btn = row ? row.closest('button') : null;
    if (btn) btn.click();
    return !!btn;
  }
  return (async function () {
    await sleep(1500);
    box.ribbonBefore = !!document.querySelector('.domain-ribbon');
    box.openedView = clickMenuButton('视图');
    await sleep(350);
    box.viewMenu = menuItems();
    box.clickedToggleOff = clickMenuLabel('显示/隐藏 CommandManager');
    await sleep(500);
    box.ribbonAfterOff = !!document.querySelector('.domain-ribbon');
    box.tabsAfterOff = Array.from(document.querySelectorAll('.ribbon-tab')).length;
    box.openedViewAgain = clickMenuButton('视图');
    await sleep(350);
    box.clickedToggleOn = clickMenuLabel('显示/隐藏 CommandManager');
    await sleep(600);
    box.ribbonAfterOn = !!document.querySelector('.domain-ribbon');
    box.tabsAfterOn = Array.from(document.querySelectorAll('.ribbon-tab')).length;
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    if (row) row.click();
    await sleep(800);
    var label = document.querySelector('.sw-feature-toolbar__label');
    box.featureLabel = label ? { text: label.textContent, title: label.getAttribute('title'), aria: label.getAttribute('aria-label') } : null;
    box.featureToolbar = !!document.querySelector('.sw-feature-toolbar');
    return 'r17-a-probe';
  })();
})();
