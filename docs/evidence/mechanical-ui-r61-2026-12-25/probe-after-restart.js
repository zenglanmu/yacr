(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var band = document.querySelector('.domain-ribbon');
    box.stored = localStorage.getItem('yacr.mechanical.ribbonFloat');
    box.className = band ? band.className : null;
    box.style = band ? { left: band.style.left, top: band.style.top } : null;
    return 'r61-b2';
  })();
})();
