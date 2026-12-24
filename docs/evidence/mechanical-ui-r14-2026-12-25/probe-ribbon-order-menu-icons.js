(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function tabs() { return Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); }); }
  function menuItems() { return Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: !!b.disabled, ariaDisabled: b.getAttribute('aria-disabled'), icon: !!b.querySelector('.context-menu__icon') }; }); }
  return (async function () {
    await sleep(1500);
    box.tabsBefore = tabs();
    var tab = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 170 }));
    await sleep(350);
    box.tabMenu = menuItems();
    var moveRight = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '向右移动页签'; });
    box.moveRightFound = !!moveRight;
    if (moveRight) moveRight.click();
    await sleep(500);
    box.tabsAfter = tabs();
    box.activeAfter = (document.querySelector('.ribbon-tab.is-active') || {}).textContent || null;
    var cube = document.querySelector('.viewcube');
    if (cube) cube.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1450, clientY: 300 }));
    await sleep(350);
    box.viewcubeMenu = menuItems();
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    await sleep(250);
    var hideShow = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '隐藏/显示'; });
    if (hideShow) hideShow.click();
    await sleep(350);
    box.hideShowMenu = menuItems();
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    await sleep(250);
    if (cube) cube.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1450, clientY: 300 }));
    await sleep(300);
    return 'r14-a-probe';
  })();
})();
