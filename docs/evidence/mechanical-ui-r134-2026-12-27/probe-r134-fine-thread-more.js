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
      return status.error ? String(status.error).slice(0, 260) : 'no error';
    }
    box.m3 = await attempt('HOLE FACE 2.5 12 THREAD M3x0.35');
    box.m14 = await attempt('HOLE FACE 12.5 12 THREAD m14x1.5');
    box.m18 = await attempt('HOLE FACE 16.5 12 THREAD M18X1.5');
    box.unknown = await attempt('HOLE FACE 5 12 THREAD M3x0.5');
    return 'fine-thread-more-probe';
  })();
})();
