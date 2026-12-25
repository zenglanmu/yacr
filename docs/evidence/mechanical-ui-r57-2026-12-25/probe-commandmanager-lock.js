(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() {
    var tab = document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 }));
  }
  function itemByText(prefix) {
    return Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf(prefix) >= 0; });
  }
  function isFloating() { return ((document.querySelector('.domain-ribbon') || {}).className || '').indexOf('domain-ribbon--floating') >= 0; }
  async function openCustomize() {
    openMenu();
    await sleep(250);
    var cust = itemByText('自定义 CommandManager');
    if (cust) cust.click();
    await sleep(400);
    var tool = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; });
    if (tool) tool.click();
    await sleep(300);
  }
  async function closeCustomize() {
    var close = document.querySelector('.cm-customize__head button');
    if (close) close.click();
    await sleep(300);
  }
  return (async function () {
    await sleep(1500);
    openMenu();
    await sleep(300);
    var float = itemByText('浮动 CommandManager');
    if (float) float.click();
    await sleep(350);
    box.floatingBeforeLock = isFloating();
    await openCustomize();
    var lockLabel = Array.from(document.querySelectorAll('.cm-customize__check')).find(function (l) { return l.textContent.trim().indexOf('锁定 CommandManager') >= 0; });
    var lockInput = lockLabel ? lockLabel.querySelector('input') : null;
    box.lockFound = !!lockInput;
    if (lockInput) lockInput.click();
    await sleep(250);
    await closeCustomize();
    openMenu();
    await sleep(300);
    var dock = itemByText('停靠 CommandManager');
    box.dockFound = !!dock;
    box.dockDisabled = dock ? (!!dock.disabled || dock.getAttribute('aria-disabled') === 'true') : null;
    if (dock) dock.click();
    await sleep(300);
    box.stillFloating = isFloating();
    await openCustomize();
    var lockLabel2 = Array.from(document.querySelectorAll('.cm-customize__check')).find(function (l) { return l.textContent.trim().indexOf('锁定 CommandManager') >= 0; });
    var lockInput2 = lockLabel2 ? lockLabel2.querySelector('input') : null;
    if (lockInput2) lockInput2.click();
    await sleep(250);
    await closeCustomize();
    openMenu();
    await sleep(300);
    var dock2 = itemByText('停靠 CommandManager');
    box.dockDisabledAfterUnlock = dock2 ? (!!dock2.disabled || dock2.getAttribute('aria-disabled') === 'true') : null;
    if (dock2) dock2.click();
    await sleep(350);
    box.dockedAfterUnlock = !isFloating();
    return 'r57-a-probe';
  })();
})();
