(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function rect(sel) { var el = document.querySelector(sel); if (!el) return null; var r = el.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height), right: Math.round(r.right), bottom: Math.round(r.bottom) }; }
  function overlap(a, b) { return !!a && !!b && a.x < b.right && b.x < a.right && a.y < b.bottom && b.y < a.bottom; }
  function featureIcons() {
    return Array.from(document.querySelectorAll('.sw-tree__row')).map(function (r) {
      var icon = r.querySelector('.sw-tree__feature-icon');
      if (!icon) return null;
      return { label: (r.querySelector('.sw-tree__name') || {}).textContent || '', cls: icon.getAttribute('class'), color: getComputedStyle(icon).color };
    }).filter(Boolean);
  }
  function headsup() { return Array.from(document.querySelectorAll('.sw-headsup button')).map(function (b) { return { title: b.getAttribute('title'), disabled: !!b.disabled }; }); }
  return (async function () {
    await sleep(1500);
    var workspace = rect('.workspace');
    box.before = { canvas: rect('.workspace__canvas'), rail: rect('.sw-taskpane'), dock: rect('.sw-taskpane-dock'), navdock: rect('.navdock') };
    var pane = document.querySelector('.sw-taskpane');
    var vp = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '视图调色板'; }) : null;
    if (vp) vp.click();
    await sleep(700);
    box.after = { workspace: workspace, canvas: rect('.workspace__canvas'), rail: rect('.sw-taskpane'), drawer: rect('.sw-taskpane__drawer'), dock: rect('.sw-taskpane-dock'), navdock: rect('.navdock'), viewcube: rect('.viewcube'), drawerTitle: (document.querySelector('.sw-taskpane__drawer-title') || {}).textContent || null };
    box.railLeftOfDrawer = !!box.after.rail && !!box.after.drawer && box.after.rail.x + box.after.rail.w <= box.after.drawer.x + 1;
    box.navdockOverlapsDrawer = overlap(box.after.navdock, box.after.drawer);
    box.navdockOverlapsRail = overlap(box.after.navdock, box.after.rail);
    box.drawerOverlapsViewCube = overlap(box.after.drawer, box.after.viewcube);
    box.treeIcons = featureIcons();
    box.headsupNoSelection = headsup();
    try {
      var tree = await window.__TAURI_INTERNALS__.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; });
      if (body) await window.__TAURI_INTERNALS__.invoke('cad_select_entities', { entityIds: [body.id] });
      await sleep(700);
      box.headsupWithSelection = headsup();
    } catch (err) { box.error = String(err); }
    return 'r12-a-probe';
  })();
})();
