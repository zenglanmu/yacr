(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function buttons(sel) { return Array.from(document.querySelectorAll(sel)).map(function (b) { return { title: b.getAttribute('title'), disabled: b.disabled || b.getAttribute('aria-disabled') === 'true', item: b.getAttribute('data-feature-menu-item') || b.getAttribute('data-selection-toolbar-entry') }; }); }
  function rect(sel) { var el = document.querySelector(sel); if (!el) return null; var r = el.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }; }
  return (async function () {
    await sleep(1500);
    try {
      var tree = await window.__TAURI_INTERNALS__.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; });
      if (body) await window.__TAURI_INTERNALS__.invoke('cad_select_entities', { entityIds: [body.id] });
      await sleep(900);
      box.selectionToolbar = buttons('.sw-breadcrumbs__tool');
      box.selectionToolbarRect = rect('.sw-breadcrumbs__toolbar');
      box.breadcrumbsRect = rect('.sw-breadcrumbs');
    } catch (err) { box.error1 = String(err); }
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    if (row) row.click();
    await sleep(900);
    box.featureToolbar = buttons('.sw-feature-toolbar button');
    box.featureToolbarRect = rect('.sw-feature-toolbar');
    box.selectionToolbarAfterFeature = buttons('.sw-breadcrumbs__tool');
    box.selectionToolbarAfterRect = rect('.sw-breadcrumbs__toolbar');
    return 'r16-b-probe';
  })();
})();
