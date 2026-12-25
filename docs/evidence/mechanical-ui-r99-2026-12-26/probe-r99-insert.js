(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(labelText, value) {
    var labels = Array.from(document.querySelectorAll('.mechanical-insert-component label'));
    var label = labels.filter(function (l) { return l.textContent.indexOf(labelText) >= 0; })[0];
    if (!label) return false;
    var input = label.querySelector('input');
    if (!input) return false;
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var before = await internals.invoke('cad_status');
    box.beforeLabel = before.documentLabel;
    box.beforeKind = before.documentKind;
    box.beforeEntities = before.entityCount;
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '插入零部件'; })[0];
    box.ribbonButton = !!btn;
    if (btn) btn.click();
    await sleep(700);
    var rows = Array.from(document.querySelectorAll('.mechanical-insert-component__row'));
    box.rows = rows.map(function (r) {
      var n = r.querySelector('.mechanical-insert-component__name');
      return n ? n.textContent.trim() : '';
    });
    if (rows.length) {
      rows[0].click();
      await sleep(250);
      box.zInput = setInput('插入点 Z', '5');
      box.rotInput = setInput('旋转', '30');
      await sleep(150);
      var insert = Array.from(document.querySelectorAll('.mechanical-insert-component button'))
        .filter(function (b) { return b.textContent.trim() === '插入'; })[0];
      box.insertButton = !!insert;
      if (insert) insert.click();
      await sleep(1300);
      var after = await internals.invoke('cad_status');
      box.afterEntities = after.entityCount;
      box.afterError = after.error;
    }
    var alert = document.querySelector('.mechanical-insert-component [role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 200) : null;
    return 'insert-probe';
  })();
})();
