(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1200);
    localStorage.setItem('yacr.mechanical.ribbonFloat', JSON.stringify({ version: 1, floating: true, locked: false, position: { x: 3000, y: 3000 } }));
    box.set = localStorage.getItem('yacr.mechanical.ribbonFloat');
    return 'r61-b1';
  })();
})();
