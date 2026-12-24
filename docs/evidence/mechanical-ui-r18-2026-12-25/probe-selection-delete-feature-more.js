(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function buttons(sel) { return Array.from(document.querySelectorAll(sel)).map(function (b) { return { title: b.getAttribute('title'), disabled: b.disabled || b.getAttribute('aria-disabled') === 'true', item: b.getAttribute('data-feature-menu-item') || b.getAttribute('data-selection-toolbar-entry') }; }); }
  return (async function () {
    await sleep(1500);
    try {
      var tree = await window.__TAURI_INTERNALS__.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; });
      if (body) await window.__TAURI_INTERNALS__.invoke('cad_select_entities', { entityIds: [body.id] });
      await sleep(900);
      box.selectionToolbar = buttons('.sw-breadcrumbs__tool');
    } catch (err) { box.error1 = String(err); }
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    if (row) row.click();
    await sleep(900);
    box.featureButtons = buttons('.sw-feature-toolbar button[data-feature-menu-item]');
    box.moreButton = buttons('[data-feature-toolbar-more]');
    var more = document.querySelector('[data-feature-toolbar-more]');
    if (more) more.click();
    await sleep(450);
    box.menuItems = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), ariaDisabled: b.getAttribute('aria-disabled'), icon: !!b.querySelector('.context-menu__icon') }; });
    box.featureToolbarWhileMenu = !!document.querySelector('.sw-feature-toolbar');
    return 'r18-a-probe';
  })();
})();
