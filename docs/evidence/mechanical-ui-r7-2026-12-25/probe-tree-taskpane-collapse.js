(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function styleOf(el) { return el ? el.getAttribute('style') : null; }
  return (async function () {
    await sleep(1500);
    var internals = window.__TAURI_INTERNALS__;
    box.folders = Array.from(document.querySelectorAll('.sw-tree__folder .sw-tree__name')).map(function (e) { return e.textContent.trim(); });
    box.featureRows = Array.from(document.querySelectorAll('.sw-tree__row')).map(function (r) { return r.innerText.replace(/\s+/g, ' ').trim(); });
    var pane = document.querySelector('.sw-taskpane');
    box.taskpaneEntries = pane ? Array.from(pane.querySelectorAll('.sw-taskpane__button')).map(function (b) { return b.getAttribute('title'); }) : [];
    var toggle = pane ? pane.querySelector('.sw-taskpane__toggle, button[aria-expanded]') : null;
    box.toggleTitle = toggle ? toggle.getAttribute('title') : null;
    if (toggle) {
      toggle.click(); await sleep(250);
      box.collapsedClass = pane.className.includes('is-collapsed');
      box.entriesAfterCollapse = pane.querySelectorAll('.sw-taskpane__button').length;
      toggle.click(); await sleep(250);
      box.expandedClass = !pane.className.includes('is-collapsed');
      box.entriesAfterExpand = pane.querySelectorAll('.sw-taskpane__button').length;
    }
    try {
      var tree = await internals.invoke('cad_mechanical_tree');
      var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
      var body = rows.find(function (r) { return r.kind === 'body'; }) || rows.find(function (r) { return r.kind === 'feature'; });
      if (body) {
        var ack = await internals.invoke('cad_select_entities', { entityIds: [body.id] });
        box.selectAck = ack;
        await sleep(1600);
        var bc = document.querySelector('.sw-breadcrumbs');
        box.breadcrumbPresent = !!bc;
        box.breadcrumbStyleBefore = styleOf(bc);
        window.dispatchEvent(new PointerEvent('pointermove', { clientX: 520, clientY: 330, bubbles: true }));
        window.dispatchEvent(new KeyboardEvent('keydown', { key: 'd', bubbles: true, cancelable: true }));
        await sleep(300);
        box.breadcrumbStyleAtPointer = styleOf(bc);
        box.breadcrumbRect = bc ? (function () { var r = bc.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y) }; })() : null;
      }
    } catch (err) { box.error = String(err); }
    return 'r7-a-probe';
  })();
})();
