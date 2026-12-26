(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); }
      catch (e) { errors.push(command + ' => ' + String(e).slice(0, 140)); }
      await sleep(600);
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    await send('-PARAMETERS CONFIGSET small r 12');
    await send('-PARAMETERS CONFIG small');
    var list = await internals.invoke('cad_param_list');
    box.errors = errors;
    box.active = list.active;
    box.overrides = (list.configurations || []).map(function (c) { return c.name + ':' + c.overrides; });
    box.rows = (list.rows || []).map(function (row) { return row.name + '=' + row.value; });
    await send('-PARAMETERS CONFIGUNSET small r');
    var list2 = await internals.invoke('cad_param_list');
    box.afterUnset = (list2.configurations || []).map(function (c) { return c.name + ':' + c.overrides; });
    box.rowsAfterUnset = (list2.rows || []).map(function (row) { return row.name + '=' + row.value; });
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    return 'configset-probe';
  })();
})();
