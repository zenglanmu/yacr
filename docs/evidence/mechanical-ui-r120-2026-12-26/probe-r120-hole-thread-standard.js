(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    async function attempt(command) {
      try { await internals.invoke('cad_command', { command: command }); } catch (e) { /* status carries the error */ }
      await sleep(600);
      var status = await internals.invoke('cad_status');
      var text = status.error ? String(status.error) : 'no error';
      return { kind: text === 'no error' ? 'none' : 'error', text: text.slice(0, 220) };
    }
    box.unknownStandard = await attempt('HOLE FACE 5 12 THREAD M7');
    box.knownStandardLower = await attempt('HOLE FACE 5 12 THREAD m6');
    box.numericThread = await attempt('HOLE 10 10 5 12 THREAD 6');
    box.knownStandardExplicit = await attempt('HOLE 10 10 5 12 THREAD M6');
    return 'hole-thread-standard-probe';
  })();
})();
