(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openCustomize() {
    var tab = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 170 }));
    return sleep(300).then(function () {
      var item = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.indexOf('自定义 CommandManager') >= 0; });
      if (item) item.click();
      return sleep(400);
    });
  }
  function prefCheckbox() {
    return Array.from(document.querySelectorAll('.cm-customize input[type="checkbox"]')).find(function (i) {
      var label = i.closest('label');
      return label && label.textContent.indexOf('在选择时显示上下文工具栏') >= 0;
    }) || null;
  }
  function closeDialog() {
    var btn = Array.from(document.querySelectorAll('.cm-customize__footer button')).find(function (b) { return b.textContent.trim() === '关闭'; });
    if (btn) btn.click();
    return sleep(350);
  }
  return (async function () {
    await sleep(1500);
    try {
      var tree = await window.__TAURI_INTERNALS__.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; });
      if (body) await window.__TAURI_INTERNALS__.invoke('cad_select_entities', { entityIds: [body.id] });
      await sleep(900);
    } catch (err) { box.error = String(err); }
    box.before = !!document.querySelector('.sw-breadcrumbs__toolbar');
    await openCustomize();
    var cb = prefCheckbox();
    box.prefFound = !!cb;
    box.prefInitiallyChecked = cb ? cb.checked : null;
    if (cb) cb.click();
    await sleep(400);
    box.prefAfterClick = prefCheckbox() ? prefCheckbox().checked : null;
    await closeDialog();
    box.afterOff = !!document.querySelector('.sw-breadcrumbs__toolbar');
    await openCustomize();
    var cb2 = prefCheckbox();
    if (cb2) cb2.click();
    await sleep(400);
    box.prefAfterReenable = prefCheckbox() ? prefCheckbox().checked : null;
    await closeDialog();
    box.afterOn = !!document.querySelector('.sw-breadcrumbs__toolbar');
    return 'r20-b-probe';
  })();
})();
