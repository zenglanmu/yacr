(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function menu() { return Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), ariaDisabled: b.getAttribute('aria-disabled'), cls: b.className }; }); }
  return (async function () {
    await sleep(1500);
    var btn = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '隐藏/显示'; });
    if (btn) btn.click();
    await sleep(350);
    box.menuNoSelection = menu();
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    await sleep(250);
    try {
      var tree = await window.__TAURI_INTERNALS__.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; });
      if (body) await window.__TAURI_INTERNALS__.invoke('cad_select_entities', { entityIds: [body.id] });
      await sleep(800);
    } catch (err) { box.error = String(err); }
    if (btn) btn.click();
    await sleep(350);
    box.menuWithSelection = menu();
    return 'r13-b-probe';
  })();
})();
