(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var prop = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '属性'; });
    if (prop) prop.click();
    await sleep(400);
    var head = document.querySelector('.sw-taskpane__drawer-head');
    if (head) head.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(450);
    var dock = document.querySelector('.sw-taskpane-dock');
    box.floatClass = dock ? dock.className : null;
    box.floatStored = localStorage.getItem('yacr.mechanical.taskPaneFloat');
    var splitter = document.querySelector('.sw-tray__splitter');
    box.widthBefore = splitter ? splitter.getAttribute('aria-valuenow') : null;
    if (splitter) splitter.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }));
    await sleep(300);
    splitter = document.querySelector('.sw-tray__splitter');
    box.widthAfter = splitter ? splitter.getAttribute('aria-valuenow') : null;
    box.widthStored = localStorage.getItem('yacr.mechanical.managerWidth');
    return 'r37-p1';
  })();
})();
