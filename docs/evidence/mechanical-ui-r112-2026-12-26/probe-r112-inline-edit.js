(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function setSelect(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('change', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); }
      catch (e) { errors.push(command + ' => ' + String(e).slice(0, 120)); }
      await sleep(600);
    }
    async function cells() {
      var list = await internals.invoke('cad_param_list');
      return (list.rows || []).map(function (row) {
        return row.name + '=' + row.value + '[' + (row.configs || []).map(function (c) { return c.name + ':' + c.value + ':' + c.status; }).join(',') + ']';
      });
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    box.errors = errors;
    function openConfigManager() {
      var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
      if (!tab) {
        var more = document.querySelector('.sw-tray__more-toggle');
        if (more) more.click();
      }
      return tab;
    }
    var tab = openConfigManager();
    if (!tab) { await sleep(400); tab = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0]; }
    if (tab) { tab.click(); await sleep(900); }
    box.before = await cells();
    var editBtn = document.querySelector('.design-table__cell-edit');
    box.editButton = editBtn ? editBtn.textContent.trim() : null;
    if (editBtn) editBtn.click();
    await sleep(500);
    var input = document.querySelector('.design-table__edit-input');
    box.editInput = !!input;
    if (input) { setInput(input, '14'); await sleep(250); }
    var apply = Array.from(document.querySelectorAll('.design-table button'))
      .filter(function (b) { return b.textContent.trim() === '应用'; })[0];
    box.applyButton = !!apply;
    if (apply) apply.click();
    await sleep(1100);
    box.afterApply = await cells();
    var matrix = Array.from(document.querySelectorAll('.design-table__cell')).map(function (c) { return c.getAttribute('data-status') || 'none'; });
    box.matrixStatus = matrix;
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    return 'inline-edit-probe';
  })();
})();
