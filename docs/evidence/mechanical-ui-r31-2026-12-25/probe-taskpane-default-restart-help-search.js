(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.stored = localStorage.getItem('yacr.mechanical.taskPaneTabs');
    box.drawerTitle = (document.querySelector('.sw-taskpane__drawer-title') || {}).textContent || null;
    box.drawer = !!document.querySelector('.sw-taskpane__drawer');
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'F1', bubbles: true, cancelable: true }));
    await sleep(600);
    var input = document.querySelector('.sw-help-center__search-input');
    if (input) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, 'DISTANCE / ANGLE / AREA');
      input.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(400);
    }
    box.helpRows = Array.from(document.querySelectorAll('.sw-help-center__row-label')).map(function (e) { return e.textContent.trim(); });
    box.helpHints = Array.from(document.querySelectorAll('.sw-help-center__row-hint')).map(function (e) { return e.textContent.trim().slice(0, 100); });
    return 'r31-p2';
  })();
})();
