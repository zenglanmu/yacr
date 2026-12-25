(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, y) {
    var ev = new Event(type, { bubbles: true, cancelable: true });
    Object.defineProperty(ev, 'dataTransfer', { value: dt });
    if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y });
    el.dispatchEvent(ev);
  }
  return (async function () {
    await sleep(1500);
    var entry = document.querySelector('.sw-taskpane__entries .sw-taskpane__button');
    if (entry) entry.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1570, clientY: 330 }));
    await sleep(300);
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(500);
    var rows = Array.from(document.querySelectorAll('.sw-taskpane-customize__row'));
    box.orderBefore = rows.map(function (r) { return r.getAttribute('data-entry-id'); });
    box.draggable = rows.map(function (r) { return r.getAttribute('draggable'); });
    var first = rows[0]; var last = rows[rows.length - 1];
    var dt = makeDT();
    fire(first, 'dragstart', dt);
    await sleep(150);
    var rect = last.getBoundingClientRect();
    fire(last, 'dragover', dt, rect.top + rect.height * 0.9);
    await sleep(100);
    box.dropClass = last.className;
    fire(last, 'drop', dt, rect.top + rect.height * 0.9);
    await sleep(500);
    box.orderAfter = Array.from(document.querySelectorAll('.sw-taskpane-customize__row')).map(function (r) { return r.getAttribute('data-entry-id'); });
    box.stored = localStorage.getItem('yacr.mechanical.taskPaneTabs');
    return 'r29-b-probe';
  })();
})();
