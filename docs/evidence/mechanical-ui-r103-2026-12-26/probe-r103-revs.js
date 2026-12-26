(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function rows() {
    return Array.from(document.querySelectorAll('.drawing-revisions .sw-tree__row')).map(function (r) {
      return Array.from(r.querySelectorAll('span')).map(function (s) { return s.textContent.trim(); }).filter(function (t) { return t !== '删除'; }).join('|');
    });
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    if (tab) { tab.click(); await sleep(900); }
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件切割清单'; })[0];
    box.tablesButton = !!btn;
    if (btn) btn.click();
    await sleep(900);
    var scope = document.querySelector('.drawing-revisions');
    box.section = !!scope;
    var desc = scope && scope.querySelector('input[aria-label="修订说明"]');
    var date = scope && scope.querySelector('input[aria-label="修订日期"]');
    var approved = scope && scope.querySelector('input[aria-label="批准人"]');
    box.inputs = { desc: !!desc, date: !!date, approved: !!approved };
    var add = scope && Array.from(scope.querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '添加修订'; })[0];
    if (desc && add) {
      setInput(desc, 'Initial release'); setInput(date, '2026-12-26'); setInput(approved, 'QA');
      await sleep(250); add.click(); await sleep(800);
      setInput(desc, 'Tightened tolerance'); setInput(date, ''); setInput(approved, 'Lead');
      await sleep(250); add.click(); await sleep(800);
    }
    box.rows = rows();
    var status = await internals.invoke('cad_status');
    box.statusRevisions = (status.revisions || []).map(function (r) { return r.label + ':' + r.description + ':' + (r.date || '') + ':' + (r.approved || ''); });
    var before = status.entityCount;
    var write = scope && Array.from(scope.querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '写入修订表'; })[0];
    if (write) { write.click(); await sleep(900); }
    var after = await internals.invoke('cad_status');
    box.entities = [before, after.entityCount];
    box.error = after.error;
    return 'revs-probe';
  })();
})();
