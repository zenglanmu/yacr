(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    try {
      box.createAck = JSON.stringify(await internals.invoke('cad_command', { command: '-PARAMETERS CONFIGNEW C2' })).slice(0, 80);
    } catch (e) { box.createError = String(e).slice(0, 160); }
    await sleep(700);
    var manager = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (manager) manager.click();
    await sleep(900);
    var row = Array.from(document.querySelectorAll('.configuration-manager__row'))
      .filter(function (r) {
        var n = r.querySelector('.configuration-manager__name');
        return n && n.textContent.trim() === 'C2';
      })[0];
    box.rowFound = !!row;
    if (row) {
      var edit = Array.from(row.querySelectorAll('button'))
        .filter(function (b) { return (b.getAttribute('aria-label') || '') === '编辑描述'; })[0];
      box.editButton = !!edit;
      if (edit) edit.click();
      await sleep(400);
      var input = document.querySelector('input[aria-label="编辑描述"]');
      box.editor = !!input;
      if (input) {
        setInput(input, 'Wall thickness variant');
        await sleep(200);
        var save = Array.from(document.querySelectorAll('.configuration-manager__row button'))
          .filter(function (b) { return b.textContent.trim() === '保存'; })[0];
        box.saveButton = !!save;
        if (save) save.click();
        await sleep(900);
      }
    }
    var descs = Array.from(document.querySelectorAll('.configuration-manager__description')).map(function (e) { return e.textContent.trim(); });
    box.descriptions = descs;
    try {
      var list = await internals.invoke('cad_param_list');
      box.listDescriptions = (list.configurations || []).map(function (c) { return c.name + '=' + (c.description || ''); });
    } catch (e) { box.listError = String(e).slice(0, 160); }
    return 'configdesc-probe';
  })();
})();
