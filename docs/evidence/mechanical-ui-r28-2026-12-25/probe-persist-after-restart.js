(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.managerStored = localStorage.getItem('yacr.mechanical.managerPaneTabs');
    box.taskStored = localStorage.getItem('yacr.mechanical.taskPaneTabs');
    box.managerTabs = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return b.getAttribute('title') || ''; });
    box.taskEntries = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; });
    return 'r28-p2';
  })();
})();
