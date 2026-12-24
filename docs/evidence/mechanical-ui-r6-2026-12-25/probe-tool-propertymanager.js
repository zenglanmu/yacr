(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var internals = window.__TAURI_INTERNALS__;
    box.managerBefore = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    var ack = await internals.invoke('cad_command', { command: 'LINE' });
    box.lineAck = ack;
    await sleep(1200);
    var pm = document.querySelector('.mechanical-tool-property');
    box.toolPmPresent = !!pm;
    box.toolPmTitle = pm && pm.querySelector('.mechanical-tool-property__title') ? pm.querySelector('.mechanical-tool-property__title').textContent : null;
    box.toolPmRows = pm ? pm.querySelectorAll('.mechanical-tool-property__row').length : 0;
    box.toolPmText = pm ? pm.innerText.replace(/\s+/g, ' ').trim().slice(0, 400) : null;
    box.managerDuringTool = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    var corner = document.querySelector('.sw-confirmation-corner');
    box.cornerPresent = !!corner;
    box.cornerButtons = corner ? Array.from(corner.querySelectorAll('button')).map(function (b) { return b.getAttribute('title'); }) : [];
    return 'toolpm-probe-open';
  })();
})();
