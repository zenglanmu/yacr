(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    async function attempt(command) {
      try { await internals.invoke('cad_command', { command: command }); } catch (e) { /* status carries the error */ }
      await sleep(450);
      var status = await internals.invoke('cad_status');
      var text = status.error ? String(status.error) : 'no error';
      return text.slice(0, 170);
    }
    box.bare = await attempt('MATEFLIP');
    box.zeroAfterBare = await attempt('MATEFLIP 0');
    box.indexOne = await attempt('MATEFLIP 1');
    box.wordAfterIndex = await attempt('MATEFLIP abc');
    box.resetBare = await attempt('MATEFLIP');
    box.twoTokensAfterBare = await attempt('MATEFLIP 1 2');
    return 'mateflip-index-probe';
  })();
})();
