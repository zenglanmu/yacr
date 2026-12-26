(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    async function attempt(command) {
      try { await internals.invoke('cad_command', { command: command }); } catch (e) { /* status carries the error */ }
      await sleep(550);
      var status = await internals.invoke('cad_status');
      return status.error ? String(status.error).slice(0, 200) : 'no error';
    }
    box.openArg = await attempt('LOFT OPEN');
    box.closedTwoTokens = await attempt('LOFT CLOSED X');
    box.closedNoSelection = await attempt('LOFT CLOSED');
    box.closedLower = await attempt('loft closed');
    return 'loft-closed-probe';
  })();
})();
