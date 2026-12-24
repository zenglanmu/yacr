(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function tabs() { return Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); }); }
  function openTabMenu() {
    var tab = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 100, clientY: 170 }));
  }
  function menuItems() { return Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: !!b.disabled }; }); }
  function clickMenuItem(prefix) {
    var item = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().replace(/^✓/, '').trim() === prefix; });
    if (item) item.click();
    return !!item;
  }
  return (async function () {
    await sleep(1500);
    box.tabsBefore = tabs();
    openTabMenu();
    await sleep(300);
    box.menuBefore = menuItems();
    box.hidSketch = clickMenuItem('草图');
    await sleep(500);
    box.tabsAfterHide = tabs();
    openTabMenu();
    await sleep(300);
    box.menuAfterHide = menuItems();
    box.clickedShowAll = clickMenuItem('显示全部页签');
    await sleep(500);
    box.tabsAfterShowAll = tabs();
    return 'r11-b-probe';
  })();
})();
