(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    for (var command of ['WELDPROFILE ADD P1 RECT 40 60', 'WELDPROFILE ADD T1 TUBE 50 3']) {
      try { await internals.invoke('cad_command', { command: command }); }
      catch (e) { errors.push(String(e).slice(0, 140)); }
      await sleep(700);
    }
    box.addErrors = errors;
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    box.weldProfiles = (status.weldProfiles || []).map(function (p) { return p.name + ':' + p.kind + ':' + p.width + 'x' + p.height + ':' + (p.wall === null || p.wall === undefined ? '-' : p.wall); });
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件'; })[0];
    if (btn) btn.click();
    await sleep(900);
    var rows = Array.from(document.querySelectorAll('.weldment-panel__profile-row'));
    box.listRows = rows.map(function (r) { return r.textContent.trim(); });
    var select = rows[0] ? Array.from(rows[0].querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '选择'; })[0] : null;
    box.selectButton = !!select;
    if (select) { select.click(); await sleep(500); }
    function inputNear(text) {
      var label = Array.from(document.querySelectorAll('.weldment-panel label')).filter(function (l) { return l.textContent.indexOf(text) >= 0; })[0];
      return label ? label.querySelector('input') : null;
    }
    var renameFrom = inputNear('当前名称');
    var delBtn = Array.from(document.querySelectorAll('.weldment-panel button'))
      .filter(function (b) { return b.textContent.trim() === '删除型材'; })[0];
    var deleteName = delBtn ? delBtn.closest('.weldment-panel__group').querySelector('input') : null;
    box.prefill = { renameFrom: renameFrom ? renameFrom.value : null, deleteName: deleteName ? deleteName.value : null };
    return 'weldprofile-probe';
  })();
})();
