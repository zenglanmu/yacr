(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function selectedRows() { return Array.from(document.querySelectorAll('.sw-tree__row.is-selected')).map(function (r) { return r.innerText.replace(/\s+/g, ' ').trim(); }); }
  return (async function () {
    await sleep(1500);
    var internals = window.__TAURI_INTERNALS__;
    box.selectionBefore = selectedRows();
    var pane = document.querySelector('.sw-taskpane');
    box.entries = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).map(function (b) { return b.getAttribute('title'); }) : [];
    var vp = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '视图调色板'; }) : null;
    if (vp) vp.click();
    await sleep(600);
    var drawer = document.querySelector('.sw-taskpane__drawer');
    box.drawerPresent = !!drawer;
    box.drawerTitle = drawer && drawer.querySelector('.sw-taskpane__drawer-title') ? drawer.querySelector('.sw-taskpane__drawer-title').textContent : null;
    box.drawerViewPalette = !!(drawer && drawer.querySelector('.drawing-view-palette'));
    box.drawerText = drawer ? drawer.innerText.replace(/\s+/g, ' ').trim().slice(0, 300) : null;
    try {
      var tree = await internals.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; });
      if (body) {
        await internals.invoke('cad_select_entities', { entityIds: [body.id] });
        await sleep(1300);
        box.selectionAfterBody = selectedRows();
        box.bodySelected = Array.from(document.querySelectorAll('.sw-tree__row.is-selected')).map(function (r) { return r.getAttribute('data-row-key'); });
        var shellRow = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('抽壳') >= 0; });
        if (shellRow) {
          shellRow.click();
          await sleep(1000);
          box.selectedAfterClick = selectedRows();
          box.selectedKeysAfterClick = Array.from(document.querySelectorAll('.sw-tree__row.is-selected')).map(function (r) { return r.getAttribute('data-row-key'); });
        }
      }
    } catch (err) { box.error = String(err); }
    return 'r8-probe';
  })();
})();
