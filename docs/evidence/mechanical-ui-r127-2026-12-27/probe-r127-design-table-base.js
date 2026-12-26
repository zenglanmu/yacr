(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); } catch (e) { /* status carries the error */ }
      await sleep(550);
    }
    async function statusError() {
      var status = await internals.invoke('cad_status');
      return status.error ? String(status.error).slice(0, 220) : 'no error';
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    await send('-PARAMETERS CONFIGSET small r 12');
    await send('-PARAMETERS CONFIGNEW large');
    await send('-PARAMETERS CONFIGSET large r 30');
    await send('-PARAMETERS CONFIG small');
    box.activeStatus = await statusError();
    await send('DESIGNTABLEEXPORT /tmp/r127-export.csv');
    box.exportStatus = await statusError();
    await send('DESIGNTABLEIMPORT /tmp/r127-export.csv');
    box.importStatus = await statusError();
    var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0];
    }
    if (tab) { tab.click(); await sleep(1000); }
    var rows = Array.from(document.querySelectorAll('.design-table__matrix tr')).slice(0, 3);
    box.matrix = rows.map(function (row) {
      return Array.from(row.children).map(function (cell) { return (cell.textContent || '').trim().slice(0, 24); });
    });
    var baseHead = document.querySelector('.design-table__base-head');
    var baseCell = document.querySelector('.design-table__base-cell');
    box.baseHead = baseHead ? baseHead.textContent.trim() : null;
    box.baseCell = baseCell ? baseCell.textContent.trim() : null;
    return 'design-table-base-probe';
  })();
})();
