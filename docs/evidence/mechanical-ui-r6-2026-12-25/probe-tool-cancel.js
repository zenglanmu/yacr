(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    box.managerBefore = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    await internals.invoke('cad_command', { command: 'LINE' });
    await sleep(1200);
    var pm = document.querySelector('.mechanical-tool-property');
    box.toolPmPresent = !!pm;
    box.toolPmTitle = pm && pm.querySelector('.mechanical-tool-property__title') ? pm.querySelector('.mechanical-tool-property__title').textContent : null;
    box.toolPmRows = pm ? pm.querySelectorAll('.mechanical-tool-property__row').length : 0;
    box.managerDuringTool = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    var corner = document.querySelector('.sw-confirmation-corner');
    box.cornerPresent = !!corner;
    box.cornerButtons = corner ? Array.from(corner.querySelectorAll('button')).map(function (b) { return b.getAttribute('title'); }) : [];
    var cancel = corner && corner.querySelector('.sw-confirmation-corner__cancel');
    if (cancel) cancel.click();
    await sleep(1400);
    box.toolPmAfterCancel = !!document.querySelector('.mechanical-tool-property');
    box.cornerAfterCancel = !!document.querySelector('.sw-confirmation-corner');
    box.managerAfterCancel = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    return 'toolpm-probe-cancel';
  })();
})();
