(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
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
      catch (e) { errors.push(command + ' => ' + String(e).slice(0, 140)); }
      await sleep(600);
    }
    async function state() {
      var list = await internals.invoke('cad_param_list');
      return {
        configs: (list.configurations || []).map(function (c) { return c.name + '<' + (c.parent === null || c.parent === undefined ? '-' : c.parent); }),
        rows: (list.rows || []).map(function (row) {
          return row.name + '=' + row.value + '[' + (row.configs || []).map(function (c) { return c.name + ':' + c.value + ':' + c.status; }).join(',') + ']';
        }),
      };
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW Base');
    await send('-PARAMETERS CONFIGNEW Child');
    await send('-PARAMETERS CONFIGSET Base r 12');
    var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0];
    }
    box.managerTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    var selects = Array.from(document.querySelectorAll('.configuration-manager__parent-select'));
    box.parentSelects = selects.map(function (s) { return { label: s.getAttribute('aria-label'), value: s.value }; });
    box.createParentSelect = !!document.querySelector('.configuration-manager__create select');
    box.before = await state();
    var child = selects.filter(function (s) { return (s.getAttribute('aria-label') || '').indexOf('Child') >= 0; })[0];
    if (child) { setSelect(child, 'Base'); await sleep(1300); }
    box.afterParent = await state();
    selects = Array.from(document.querySelectorAll('.configuration-manager__parent-select'));
    var child2 = selects.filter(function (s) { return (s.getAttribute('aria-label') || '').indexOf('Child') >= 0; })[0];
    if (child2) { setSelect(child2, ''); await sleep(1300); }
    box.afterNone = await state();
    box.errors = errors;
    return 'config-parent-ui-probe';
  })();
})();
