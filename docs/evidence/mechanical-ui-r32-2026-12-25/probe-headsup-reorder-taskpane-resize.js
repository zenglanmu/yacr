(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, y) { var ev = new Event(type, { bubbles: true, cancelable: true }); Object.defineProperty(ev, 'dataTransfer', { value: dt }); if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y }); el.dispatchEvent(ev); }
  function hsTitles() { return Array.from(document.querySelectorAll('.sw-headsup__button')).map(function (b) { return b.getAttribute('title') || ''; }); }
  return (async function () {
    await sleep(1500);
    box.hsBefore = hsTitles();
    var btns = Array.from(document.querySelectorAll('.sw-headsup__button'));
    var first = btns[0]; var last = btns[btns.length - 1];
    var dt = makeDT();
    fire(first, 'dragstart', dt);
    await sleep(120);
    var rect = last.getBoundingClientRect();
    fire(last, 'dragover', dt, rect.top + rect.height * 0.9);
    await sleep(80);
    box.hsDropClass = last.className;
    fire(last, 'drop', dt, rect.top + rect.height * 0.9);
    await sleep(500);
    box.hsAfter = hsTitles();
    box.hsStored = localStorage.getItem('yacr.mechanical.headsupOrder');
    var prop = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '属性'; });
    if (prop) prop.click();
    await sleep(500);
    var sep = document.querySelector('.sw-taskpane__resize');
    box.sep = !!sep;
    box.widthBefore = sep ? Number(sep.getAttribute('aria-valuenow')) : null;
    if (sep) {
      sep.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true }));
      await sleep(250);
      box.widthAfterLeft = Number(sep.getAttribute('aria-valuenow'));
      sep.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true }));
      await sleep(250);
      box.widthAfterLeft2 = Number(sep.getAttribute('aria-valuenow'));
    }
    box.widthStored = localStorage.getItem('yacr.mechanical.taskPaneWidth');
    box.drawerWidth = (document.querySelector('.sw-taskpane__drawer') || {}).getBoundingClientRect ? Math.round(document.querySelector('.sw-taskpane__drawer').getBoundingClientRect().width) : null;
    return 'r32-a-probe';
  })();
})();
