(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var manager = document.querySelector('[data-manager-id="mechanical.display"]');
    box.manager = !!manager;
    if (manager) manager.click();
    await sleep(900);
    box.tabs = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (t) { return t.textContent.trim(); });
    var lights = Array.from(document.querySelectorAll('.sw-display-manager__tab'))
      .filter(function (t) { return t.textContent.trim() === '灯光'; })[0];
    box.lightsTab = !!lights;
    if (lights) lights.click();
    await sleep(800);
    var body = document.querySelector('.concept-displaypanels');
    box.body = !!body;
    box.labels = Array.from(document.querySelectorAll('.concept-displaypanels__sectionTitle, .concept-displaypanels__label')).map(function (e) { return e.textContent.trim(); }).slice(0, 12);
    box.values = Array.from(document.querySelectorAll('.concept-displaypanels__value')).map(function (e) { return e.textContent.trim(); }).slice(0, 6);
    box.checkboxes = Array.from(document.querySelectorAll('.concept-displaypanels input[type="checkbox"]')).length;
    box.inputs = Array.from(document.querySelectorAll('.concept-displaypanels input')).map(function (i) { return i.value; }).slice(0, 6);
    return 'lights-probe';
  })();
})();
