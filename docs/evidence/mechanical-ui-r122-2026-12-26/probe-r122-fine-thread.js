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
      var text = status.error ? String(status.error) : 'no error';
      return text.slice(0, 260);
    }
    box.unknownFine = await attempt('HOLE FACE 5 12 THREAD M8x1.5');
    box.fineLower = await attempt('HOLE FACE 5 12 THREAD m8x1');
    box.fineUpper = await attempt('HOLE FACE 7 12 THREAD M8X1');
    return 'fine-thread-probe';
  })();
})();
