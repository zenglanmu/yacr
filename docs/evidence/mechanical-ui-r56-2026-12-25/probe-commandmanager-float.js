(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() {
    var tab = document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 }));
  }
  return (async function () {
    await sleep(1500);
    openMenu();
    await sleep(300);
    box.menuLabels = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    var float = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('浮动 CommandManager') >= 0; });
    box.foundFloat = !!float;
    if (float) float.click();
    await sleep(450);
    box.floatingClass = (document.querySelector('.domain-ribbon') || {}).className || null;
    openMenu();
    await sleep(300);
    var dock = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('停靠 CommandManager') >= 0; });
    box.foundDock = !!dock;
    if (dock) dock.click();
    await sleep(400);
    box.dockedClass = (document.querySelector('.domain-ribbon') || {}).className || null;
    openMenu();
    await sleep(300);
    var float2 = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('浮动 CommandManager') >= 0; });
    if (float2) float2.click();
    await sleep(450);
    box.floatingAgain = ((document.querySelector('.domain-ribbon') || {}).className || '').indexOf('domain-ribbon--floating') >= 0;
    return 'r56-a-probe';
  })();
})();
