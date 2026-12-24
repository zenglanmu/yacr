(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function manager() { return (document.querySelector('.sw-tray__tab.is-active') || {}).title || null; }
  return (async function () {
    await sleep(1500);
    var internals = window.__TAURI_INTERNALS__;
    box.managerBefore = manager();
    await internals.invoke('cad_command', { command: 'LINE' });
    await sleep(1200);
    var pm = document.querySelector('.mechanical-tool-property');
    box.toolPm = !!pm;
    box.headerButtons = pm ? Array.from(pm.querySelectorAll('.mechanical-tool-property__action')).map(function (b) { return b.getAttribute('title'); }) : [];
    box.managerDuringTool = manager();
    var cancel = pm && pm.querySelector('.mechanical-tool-property__cancel');
    if (cancel) cancel.click();
    await sleep(1300);
    box.toolPmAfterCancel = !!document.querySelector('.mechanical-tool-property');
    box.cornerAfterCancel = !!document.querySelector('.sw-confirmation-corner');
    box.managerAfterCancel = manager();
    var cube = document.querySelector('.viewcube');
    if (cube) {
      cube.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1450, clientY: 300 }));
      await sleep(400);
    }
    box.viewcubeMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: b.disabled }; });
    return 'r9-b-probe';
  })();
})();
