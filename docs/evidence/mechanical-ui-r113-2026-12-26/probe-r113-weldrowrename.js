(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    try { await internals.invoke('cad_command', { command: 'WELDPROFILE ADD P1 RECT 40 60' }); }
    catch (e) { errors.push(String(e).slice(0, 120)); }
    await sleep(700);
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件'; })[0];
    if (btn) btn.click();
    await sleep(900);
    var row = document.querySelector('.weldment-panel__profile-row');
    box.rowButtons = row ? Array.from(row.querySelectorAll('button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); }) : [];
    var rename = row ? Array.from(row.querySelectorAll('button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '重命名 P1'; })[0] : null;
    box.renameButton = !!rename;
    if (rename) { rename.click(); await sleep(500); }
    function inputNear(text) {
      var label = Array.from(document.querySelectorAll('.weldment-panel label')).filter(function (l) { return l.textContent.indexOf(text) >= 0; })[0];
      return label ? label.querySelector('input') : null;
    }
    var renameFrom = inputNear('当前名称');
    var renameTo = inputNear('新名称');
    box.values = { renameFrom: renameFrom ? renameFrom.value : null, renameTo: renameTo ? renameTo.value : null };
    box.focused = document.activeElement ? (document.activeElement.getAttribute('aria-label') || document.activeElement.tagName) : null;
    box.errors = errors;
    return 'weldrowrename-probe';
  })();
})();
