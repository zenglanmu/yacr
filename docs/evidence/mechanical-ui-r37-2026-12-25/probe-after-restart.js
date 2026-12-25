(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var dock = document.querySelector('.sw-taskpane-dock');
    box.floatClass = dock ? dock.className : null;
    box.left = dock ? dock.style.left : null;
    box.top = dock ? dock.style.top : null;
    box.floatStored = localStorage.getItem('yacr.mechanical.taskPaneFloat');
    var splitter = document.querySelector('.sw-tray__splitter');
    box.width = splitter ? splitter.getAttribute('aria-valuenow') : null;
    box.widthStored = localStorage.getItem('yacr.mechanical.managerWidth');
    return 'r37-p2';
  })();
})();
