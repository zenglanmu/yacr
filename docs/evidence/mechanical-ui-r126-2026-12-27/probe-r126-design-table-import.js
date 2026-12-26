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
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); } catch (e) { /* status carries the error */ }
      await sleep(550);
    }
    async function statusError() {
      var status = await internals.invoke('cad_status');
      return status.error ? String(status.error).slice(0, 240) : 'no error';
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    await send('-PARAMETERS CONFIGSET small r 12');
    await send('-PARAMETERS CONFIGNEW large');
    await send('-PARAMETERS CONFIGSET large r 30');
    await send('DESIGNTABLEEXPORT /tmp/r126-export.csv');
    box.exportStatus = await statusError();
    await send('-PARAMETERS CONFIGSET small r 99');
    await send('DESIGNTABLEEXPORT /tmp/r126-modified.csv');
    box.modifiedStatus = await statusError();
    var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0];
    }
    if (tab) { tab.click(); await sleep(1000); }
    var row = document.querySelector('.design-table__import');
    box.importRow = !!row;
    box.rowText = row ? (row.textContent || '').trim().slice(0, 60) : null;
    var input = row ? row.querySelector('input') : null;
    var button = row ? row.querySelector('button') : null;
    if (input && button) {
      setInput(input, '/tmp/r126-export.csv');
      await sleep(250);
      button.click();
      await sleep(1500);
    }
    box.importStatus = await statusError();
    await send('DESIGNTABLEEXPORT /tmp/r126-after.csv');
    box.afterStatus = await statusError();
    await send('DESIGNTABLEIMPORT /tmp/r126-missing.csv');
    box.missingStatus = await statusError();
    return 'design-table-import-probe';
  })();
})();
