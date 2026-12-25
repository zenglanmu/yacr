(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var prop = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '属性'; });
    if (prop) prop.click();
    await sleep(450);
    var head = document.querySelector('.sw-taskpane__drawer-head');
    if (head) head.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(500);
    var dock = document.querySelector('.sw-taskpane-dock');
    box.floatClass = dock ? dock.className : null;
    box.left = dock ? dock.style.left : null;
    box.top = dock ? dock.style.top : null;
    box.dockButton = !!document.querySelector('.sw-taskpane__drawer-dock');
    return 'r36-c-probe';
  })();
})();
