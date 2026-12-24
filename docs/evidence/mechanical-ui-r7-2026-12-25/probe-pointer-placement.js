(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var internals = window.__TAURI_INTERNALS__;
    var tree = await internals.invoke('cad_mechanical_tree');
    var rows = tree && Array.isArray(tree.rows) ? tree.rows : [];
    var body = rows.find(function (r) { return r.kind === 'body'; });
    if (body) await internals.invoke('cad_select_entities', { entityIds: [body.id] });
    await sleep(1600);
    var bc = document.querySelector('.sw-breadcrumbs');
    var target = document.activeElement && document.activeElement !== document.body ? document.activeElement : document.body;
    box.activeTag = target.tagName;
    var input = document.querySelector('#cad-command');
    box.commandBefore = input ? input.value : null;
    window.dispatchEvent(new PointerEvent('pointermove', { clientX: 520, clientY: 330, bubbles: true }));
    target.dispatchEvent(new KeyboardEvent('keydown', { key: 'd', bubbles: true, cancelable: true }));
    await sleep(400);
    box.breadcrumbStyle = bc ? bc.getAttribute('style') : null;
    box.commandAfter = input ? input.value : null;
    return 'd-probe';
  })();
})();
