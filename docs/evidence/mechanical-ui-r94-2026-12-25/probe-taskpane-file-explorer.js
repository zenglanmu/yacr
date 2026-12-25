(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function setInput(input, value) { var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; setter.call(input, value); input.dispatchEvent(new Event('input', { bubbles: true })); }
  return (async function () {
    await sleep(1500);
    var entry = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '文件资源管理器'; });
    box.entry = !!entry;
    if (entry) entry.click();
    await sleep(500);
    box.root = !!document.querySelector('.sw-taskpane__file-explorer');
    var input = document.querySelector('.sw-taskpane__file-explorer-input');
    box.input = !!input;
    if (input) {
      setInput(input, '/tmp');
      var form = input.closest('form') || input.closest('.sw-taskpane__file-explorer-pathrow');
      var btn = form ? form.querySelector('button') : null;
      if (btn) btn.click(); else input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    }
    await sleep(900);
    box.phase = document.querySelector('.sw-taskpane__file-explorer') ? document.querySelector('.sw-taskpane__file-explorer').innerText.replace(/\s+/g, ' ').trim().slice(0, 220) : null;
    box.folders = Array.from(document.querySelectorAll('.sw-taskpane__file-explorer-row--folder .sw-taskpane__file-explorer-name')).slice(0, 8).map(function (e) { return e.textContent.trim(); });
    box.files = Array.from(document.querySelectorAll('.sw-taskpane__file-explorer-row--file .sw-taskpane__file-explorer-name')).slice(0, 8).map(function (e) { return e.textContent.trim(); });
    return 'r94-a-probe';
  })();
})();
