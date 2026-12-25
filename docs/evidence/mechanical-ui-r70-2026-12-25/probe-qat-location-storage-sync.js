(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function fire(location) { var p = JSON.stringify({ version: 1, location: location }); localStorage.setItem('yacr.mechanical.qatLocation', p); window.dispatchEvent(new StorageEvent('storage', { key: 'yacr.mechanical.qatLocation', newValue: p })); }
  function counts() { return { titleQat: document.querySelectorAll('.titlebar .qat').length, bandQat: document.querySelectorAll('.domain-ribbon .qat').length }; }
  return (async function () {
    await sleep(1500);
    box.initial = counts();
    fire('commandManager');
    await sleep(450);
    box.afterCommandManager = counts();
    fire('menuBar');
    await sleep(450);
    box.afterMenuBar = counts();
    return 'r70-a-probe';
  })();
})();
