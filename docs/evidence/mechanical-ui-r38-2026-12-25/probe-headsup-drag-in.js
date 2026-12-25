(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, x, y) { var ev = new Event(type, { bubbles: true, cancelable: true }); if (dt) Object.defineProperty(ev, 'dataTransfer', { value: dt }); if (x !== undefined) Object.defineProperty(ev, 'clientX', { value: x }); if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y }); el.dispatchEvent(ev); }
  return (async function () {
    await sleep(1500);
    // hide fit via drag-out
    var first = document.querySelector('.sw-headsup__button');
    var r = first.getBoundingClientRect();
    var dt = makeDT();
    fire(first, 'dragstart', dt, r.left + r.width / 2, r.top + r.height / 2);
    await sleep(120);
    fire(first, 'dragend', dt, 10, 10);
    await sleep(400);
    box.afterHide = document.querySelectorAll('.sw-headsup__button').length;
    // open customize dialog
    var btn = document.querySelector('.sw-headsup__button');
    if (btn) btn.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 800, clientY: 230 }));
    await sleep(300);
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(450);
    var row = document.querySelector('.sw-headsup-customize__row[data-headsup-id="mechanical.headsup.fit"]');
    box.rowFound = !!row;
    box.rowDraggable = row ? row.getAttribute('draggable') : null;
    var input = row ? row.querySelector('input') : null;
    box.checkedBefore = input ? input.checked : null;
    var toolbar = document.querySelector('.sw-headsup');
    var tr = toolbar.getBoundingClientRect();
    var dt2 = makeDT();
    if (row) fire(row, 'dragstart', dt2, 800, 300);
    await sleep(150);
    var backdrop = document.querySelector('.sw-headsup-customize__backdrop');
    if (backdrop) {
      fire(backdrop, 'dragover', dt2, tr.left + tr.width / 2, tr.top + tr.height / 2);
      await sleep(80);
      fire(backdrop, 'drop', dt2, tr.left + tr.width / 2, tr.top + tr.height / 2);
    }
    await sleep(500);
    row = document.querySelector('.sw-headsup-customize__row[data-headsup-id="mechanical.headsup.fit"]');
    input = row ? row.querySelector('input') : null;
    box.checkedAfter = input ? input.checked : null;
    box.afterShow = document.querySelectorAll('.sw-headsup__button').length;
    box.hiddenStored = localStorage.getItem('yacr.mechanical.headsupHidden');
    return 'r38-a-probe';
  })();
})();
