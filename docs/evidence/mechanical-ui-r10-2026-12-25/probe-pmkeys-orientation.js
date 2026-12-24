(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function featureRow() { return Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; }); }
  function managerTab(title) { return Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return b.getAttribute('title') === title; }); }
  return (async function () {
    await sleep(1500);
    var row = featureRow();
    if (row) row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(800);
    var pm = document.querySelector('.mechanical-property');
    box.pmOpened = !!pm;
    var input = pm ? pm.querySelector('input[type="number"][step="any"]') : null;
    if (input) {
      input.focus();
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
      await sleep(500);
    }
    box.pmAfterEscape = !!document.querySelector('.mechanical-property');
    var fm = managerTab('FeatureManager');
    if (fm) fm.click();
    await sleep(500);
    var row2 = featureRow();
    if (row2) row2.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(800);
    var pm2 = document.querySelector('.mechanical-property');
    var input2 = pm2 ? pm2.querySelector('input[type="number"][step="any"]') : null;
    if (input2) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input2, '24');
      input2.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(200);
      input2.focus();
      input2.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
      await sleep(1700);
    }
    box.pmAfterEnter = !!document.querySelector('.mechanical-property');
    box.statusErrorAfterEnter = (document.querySelector('.statusbar__error') || {}).textContent || null;
    if (fm) fm.click();
    await sleep(700);
    var row3 = featureRow();
    box.featureAfterEnter = row3 ? row3.innerText.replace(/\s+/g, ' ').trim() : null;
    var orient = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '等轴测'; });
    box.orientFound = !!orient;
    if (orient) orient.click();
    await sleep(400);
    box.headsupMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: b.disabled }; });
    return 'r10-b-probe';
  })();
})();
