(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, x, y) { var ev = new Event(type, { bubbles: true, cancelable: true }); if (dt) Object.defineProperty(ev, 'dataTransfer', { value: dt }); if (x !== undefined) Object.defineProperty(ev, 'clientX', { value: x }); if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y }); el.dispatchEvent(ev); }
  function titles() { return Array.from(document.querySelectorAll('.sw-headsup__button')).map(function (b) { return b.getAttribute('title') || ''; }); }
  return (async function () {
    await sleep(1500);
    box.before = titles();
    var first = document.querySelector('.sw-headsup__button');
    var rect = first.getBoundingClientRect();
    var dt = makeDT();
    fire(first, 'dragstart', dt, rect.left + rect.width / 2, rect.top + rect.height / 2);
    await sleep(150);
    fire(first, 'dragend', dt, 10, 10);
    await sleep(500);
    box.after = titles();
    box.stored = localStorage.getItem('yacr.mechanical.headsupHidden');
    return 'r36-b-probe';
  })();
})();
