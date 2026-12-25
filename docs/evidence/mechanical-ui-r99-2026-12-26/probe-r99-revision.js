(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function labels() {
    return Array.from(document.querySelectorAll('.drawing-revisions .sw-tree__row')).map(function (row) {
      var l = row.querySelector('.sw-tree__label');
      var n = row.querySelector('.sw-tree__name');
      return (l ? l.textContent.trim() : '') + ':' + (n ? n.textContent.trim() : '');
    });
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件切割清单'; })[0];
    box.tablesButton = !!btn;
    if (btn) btn.click();
    await sleep(900);
    box.section = !!document.querySelector('.drawing-revisions');
    var desc = document.querySelector('.drawing-revisions input[aria-label="修订说明"]');
    box.descInput = !!desc;
    if (desc) {
      setInput(desc, 'Initial release');
      await sleep(250);
      var add = Array.from(document.querySelectorAll('.drawing-revisions button'))
        .filter(function (b) { return b.textContent.trim() === '添加修订'; })[0];
      box.addButton = !!add;
      if (add) add.click();
      await sleep(800);
      setInput(desc, 'Tightened tolerance');
      await sleep(250);
      if (add) add.click();
      await sleep(800);
    }
    box.rows = labels();
    var before = await internals.invoke('cad_status');
    box.beforeEntities = before.entityCount;
    var write = Array.from(document.querySelectorAll('.drawing-revisions button'))
      .filter(function (b) { return b.textContent.trim() === '写入修订表'; })[0];
    box.writeButton = !!write;
    if (write) write.click();
    await sleep(900);
    var after = await internals.invoke('cad_status');
    box.afterEntities = after.entityCount;
    var alert = document.querySelector('.drawing-revisions [role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 200) : null;
    var del = Array.from(document.querySelectorAll('.drawing-revisions .sw-tree__row button'))
      .filter(function (b) { return b.textContent.trim() === '删除'; })[1];
    box.deleteButton = !!del;
    if (del) del.click();
    await sleep(800);
    box.rowsAfterDelete = labels();
    return 'revision-probe';
  })();
})();
