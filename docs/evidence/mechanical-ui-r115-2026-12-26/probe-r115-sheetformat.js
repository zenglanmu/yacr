(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); }
      catch (e) { errors.push(command + ' => ' + String(e).slice(0, 160)); }
      await sleep(700);
    }
    await send('MAKEDRAWING');
    box.afterMakeDrawing = errors.slice();
    await send('SHEETFORMAT A3');
    box.afterSheetFormatA3 = errors.slice();
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    box.errors = errors;
    return 'sheetformat-probe';
  })();
})();
