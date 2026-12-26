(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    try { await internals.invoke('cad_command', { command: 'WELDPROFILE ADD P1 RECT 40 60' }); } catch (e) { box.addError = String(e).slice(0, 120); }
    await sleep(700);
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件'; })[0];
    if (btn) btn.click();
    await sleep(900);
    function row() {
      return document.querySelector('.weldment-panel__profile-row');
    }
    function labels() {
      return Array.from(row().querySelectorAll('button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); });
    }
    box.initialButtons = labels();
    var del = Array.from(row().querySelectorAll('button')).filter(function (b) { return (b.getAttribute('aria-label') || '') === '删除 P1'; })[0];
    if (del) del.click();
    await sleep(500);
    box.armedButtons = labels();
    var statusArmed = await internals.invoke('cad_status');
    box.armedProfiles = (statusArmed.weldProfiles || []).map(function (p) { return p.name; });
    var cancel = Array.from(row().querySelectorAll('button')).filter(function (b) { return (b.getAttribute('aria-label') || '') === '取消 P1'; })[0];
    if (cancel) cancel.click();
    await sleep(500);
    box.afterCancelButtons = labels();
    var del2 = Array.from(row().querySelectorAll('button')).filter(function (b) { return (b.getAttribute('aria-label') || '') === '删除 P1'; })[0];
    if (del2) del2.click();
    await sleep(400);
    var confirm = Array.from(row().querySelectorAll('button')).filter(function (b) { return (b.getAttribute('aria-label') || '') === '确认删除 P1'; })[0];
    if (confirm) confirm.click();
    await sleep(900);
    var statusAfter = await internals.invoke('cad_status');
    box.afterConfirmProfiles = (statusAfter.weldProfiles || []).map(function (p) { return p.name; });
    box.error = statusAfter.error ? String(statusAfter.error).slice(0, 160) : null;
    box.rowGone = !row();
    return 'weldrowdelete-probe';
  })();
})();
