(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function names() {
    return Array.from(document.querySelectorAll('.sw-cameras__name')).map(function (e) { return e.textContent.trim(); });
  }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    try {
      box.saveAck = JSON.stringify(await internals.invoke('cad_command', { command: 'VIEW SAVE "cam1"' })).slice(0, 160);
    } catch (e) { box.saveError = String(e).slice(0, 200); }
    await sleep(600);
    var s = await internals.invoke('cad_status');
    box.views = (s.views || []).map(function (v) { return v.name; });
    var manager = document.querySelector('[data-manager-id="mechanical.display"]');
    box.manager = !!manager;
    if (manager) manager.click();
    await sleep(500);
    var dm = Array.from(document.querySelectorAll('.sw-display-manager__tab')).filter(function (t) { return t.textContent.trim() === '相机'; })[0];
    box.camerasTab = !!dm;
    if (dm) dm.click();
    await sleep(500);
    box.body = !!document.querySelector('.sw-display-manager__cameras');
    box.names = names();
    var row = document.querySelector('.sw-cameras__row');
    var restore = row ? Array.from(row.querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '设为当前'; })[0] : null;
    box.restoreButton = !!restore;
    if (restore) restore.click();
    await sleep(1000);
    var notice = document.querySelector('.sw-cameras__notice');
    var error = document.querySelector('.sw-cameras__error');
    box.notice = notice ? notice.textContent.trim() : null;
    box.error = error ? error.textContent.trim() : null;
    var input = document.querySelector('.sw-cameras__input');
    box.input = !!input;
    if (input) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, 'cam2');
      input.dispatchEvent(new Event('input', { bubbles: true }));
      var save = Array.from(document.querySelectorAll('.sw-cameras__save button')).filter(function (b) { return b.textContent.trim() === '保存当前视图'; })[0];
      box.saveButton = !!save;
      if (save) save.click();
      await sleep(1000);
      box.namesAfterSave = names();
      var notice2 = document.querySelector('.sw-cameras__notice');
      box.notice2 = notice2 ? notice2.textContent.trim() : null;
    }
    return 'cameras-probe';
  })();
})();
