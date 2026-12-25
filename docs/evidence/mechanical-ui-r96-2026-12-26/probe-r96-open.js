(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var TARGET = 'mechanical-shell.ymodel';
  var DIR = '/home/zenglanmu/sources/rust/yacr/apps/desktop-ui/test/fixtures';
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(input, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1000);
    var internals = window.__TAURI_INTERNALS__;
    var before = await internals.invoke('cad_status');
    box.beforeLabel = before.documentLabel;
    if (!document.querySelector('.sw-taskpane__entries')) {
      var toggle = document.querySelector('.sw-taskpane__toggle');
      box.expandedPane = !!toggle;
      if (toggle) toggle.click();
      await sleep(400);
    }
    var entry = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button[data-entry-id]'))
      .filter(function (b) { return b.getAttribute('data-entry-id') === 'file_explorer'; })[0];
    box.entry = !!entry;
    if (entry) entry.click();
    await sleep(300);
    var input = document.querySelector('.sw-taskpane__file-explorer-input');
    box.input = !!input;
    if (input) {
      setInput(input, DIR);
      var form = input.closest('form');
      var btn = form ? form.querySelector('button') : null;
      if (btn) btn.click();
    }
    await sleep(900);
    var files = Array.from(document.querySelectorAll('.sw-taskpane__file-explorer-row--file'));
    box.fileCount = files.length;
    var target = files.filter(function (row) {
      var n = row.querySelector('.sw-taskpane__file-explorer-name');
      return n && n.textContent.trim() === TARGET;
    })[0];
    box.target = !!target;
    box.targetDisabled = target ? !!target.disabled : null;
    if (target) target.click();
    for (var i = 0; i < 20; i++) {
      await sleep(400);
      var s = await internals.invoke('cad_status');
      box.afterLabel = s.documentLabel;
      box.afterKind = s.documentKind;
      box.afterDomain = s.applicationDomain;
      box.afterError = s.error;
      if (s.documentLabel && s.documentLabel.indexOf('mechanical-shell') >= 0) break;
    }
    var alert = document.querySelector('.sw-taskpane__file-explorer-open-error');
    box.openError = alert ? alert.textContent.trim().slice(0, 200) : null;
    return 'open-probe';
  })();
})();
