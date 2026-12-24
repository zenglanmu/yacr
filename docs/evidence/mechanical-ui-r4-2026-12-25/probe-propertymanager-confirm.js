(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function featureRow() { return Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; }); }
  return (async function () {
    await sleep(1500);
    var row = featureRow();
    if (!row) { box.error = 'no feature row'; box.tree = Array.from(document.querySelectorAll('.sw-tree__row')).map(function(r){return r.innerText.replace(/\s+/g,' ').trim();}); return; }
    row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(900);
    var pm = document.querySelector('.mechanical-property');
    box.pmOpened = !!pm;
    var inputs = pm ? pm.querySelectorAll('input') : [];
    box.beforeValue = inputs[1] ? inputs[1].value : null;
    if (inputs.length >= 2) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(inputs[1], '20');
      inputs[1].dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(250);
      var confirm = pm.querySelector('.mechanical-property__confirm');
      if (confirm) confirm.click();
      await sleep(1800);
    }
    box.pmAfterConfirm = !!document.querySelector('.mechanical-property');
    box.statusError = (document.querySelector('.statusbar__error') || {}).textContent || null;
    var fm = Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return b.getAttribute('title') === 'FeatureManager'; });
    if (fm) fm.click();
    await sleep(900);
    var after = featureRow();
    box.treeTextAfterConfirm = after ? after.innerText.replace(/\s+/g, ' ').trim() : null;
    box.activeManagerAfter = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    return 'confirm2-done';
  })();
})();
