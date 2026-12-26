(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); } catch (e) { errors.push(command + ' => ' + String(e).slice(0, 120)); }
      await sleep(600);
    }
    async function statusError() {
      var status = await internals.invoke('cad_status');
      return status.error ? String(status.error).slice(0, 200) : null;
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    await send('-PARAMETERS CONFIGSET small r 12');
    await send('-PARAMETERS CONFIGNEW large');
    await send('-PARAMETERS CONFIGSET large r 30');
    var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0];
    }
    box.managerTab = !!tab;
    if (tab) { tab.click(); await sleep(1000); }
    var row = document.querySelector('.design-table__export');
    box.exportRow = !!row;
    var input = row ? row.querySelector('input') : null;
    var button = row ? row.querySelector('button') : null;
    box.label = row ? (row.textContent || '').trim().slice(0, 80) : null;
    box.button = button ? button.textContent.trim() : null;
    if (input && button) {
      setInput(input, '/tmp/r123-ui-export.csv');
      await sleep(250);
      button.click();
      await sleep(1500);
    }
    box.uiStatusError = await statusError();
    await send('DESIGNTABLEEXPORT /tmp/r123-typed-export.csv');
    box.typedStatusError = await statusError();
    box.errors = errors;
    return 'design-table-export-probe';
  })();
})();
