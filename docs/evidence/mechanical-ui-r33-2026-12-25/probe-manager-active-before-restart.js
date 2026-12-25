(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return (b.getAttribute('title') || '') === '显示管理器'; });
    box.foundTab = !!tab;
    if (tab) tab.click();
    await sleep(500);
    box.active = Array.from(document.querySelectorAll('.sw-tray__tab')).filter(function (b) { return b.classList.contains('is-active'); }).map(function (b) { return b.getAttribute('title') || ''; });
    box.stored = localStorage.getItem('yacr.mechanical.managerActive');
    return 'r33-p1';
  })();
})();
