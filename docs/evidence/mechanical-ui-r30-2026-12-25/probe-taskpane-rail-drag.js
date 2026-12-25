(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, y) { var ev = new Event(type, { bubbles: true, cancelable: true }); Object.defineProperty(ev, 'dataTransfer', { value: dt }); if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y }); el.dispatchEvent(ev); }
  function entries() { return Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; }); }
  return (async function () {
    await sleep(1500);
    box.before = entries();
    var btns = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button'));
    box.draggable = btns.map(function (b) { return b.getAttribute('draggable'); });
    var first = btns[0]; var last = btns[btns.length - 1];
    var dt = makeDT();
    fire(first, 'dragstart', dt);
    await sleep(150);
    var rect = last.getBoundingClientRect();
    fire(last, 'dragover', dt, rect.top + rect.height * 0.9);
    await sleep(100);
    box.dropClass = last.className;
    fire(last, 'drop', dt, rect.top + rect.height * 0.9);
    await sleep(500);
    box.after = entries();
    box.stored = localStorage.getItem('yacr.mechanical.taskPaneTabs');
    return 'r30-a-probe';
  })();
})();
