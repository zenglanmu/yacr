(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function names() {
    return Array.from(document.querySelectorAll('.configuration-manager__name')).map(function (e) { return e.textContent.trim(); });
  }
  return (async function () {
    await sleep(1300);
    var internals = window.__TAURI_INTERNALS__;
    box.acks = [];
    for (var name of ['C10', 'C2', 'Alpha']) {
      try {
        box.acks.push(JSON.stringify(await internals.invoke('cad_command', { command: '-PARAMETERS CONFIGNEW ' + name })).slice(0, 60));
      } catch (e) { box.acks.push('ERR ' + String(e).slice(0, 120)); }
      await sleep(200);
    }
    var manager = document.querySelector('[data-manager-id="mechanical.configurations"]');
    box.manager = !!manager;
    if (manager) manager.click();
    await sleep(900);
    box.historyOrder = names();
    var trigger = document.querySelector('.configuration-manager__order-trigger');
    box.trigger = !!trigger;
    if (trigger) {
      trigger.click();
      await sleep(300);
      box.options = Array.from(document.querySelectorAll('.configuration-manager__order-option'))
        .map(function (b) { return b.textContent.trim(); });
      function pick(text) {
        var b = Array.from(document.querySelectorAll('.configuration-manager__order-option'))
          .filter(function (el) { return el.textContent.trim().indexOf(text) >= 0; })[0];
        if (b) b.click();
        return !!b;
      }
      box.pickNumeric = pick('数字');
      await sleep(500);
      box.numericOrder = names();
      trigger.click();
      await sleep(300);
      box.pickLiteral = pick('字面');
      await sleep(500);
      box.literalOrder = names();
      trigger.click();
      await sleep(300);
      box.pickManual = pick('手动');
      await sleep(600);
      box.manualOrder = names();
      var down = Array.from(document.querySelectorAll('.configuration-manager__move'))
        .filter(function (b) { return (b.getAttribute('aria-label') || '').indexOf('下移') >= 0; })[0];
      box.moveButton = !!down;
      if (down) { down.click(); await sleep(600); box.afterMove = names(); }
    }
    return 'order-probe';
  })();
})();
