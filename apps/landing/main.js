/* yacr landing — progressive enhancement only.
   No frameworks, no external requests, no inline styles. */
(() => {
  'use strict';

  const LANG_KEY = 'yacr-landing-lang';
  const DEFAULT_LANG = 'zh-CN';

  const STRINGS = {
    'zh-CN': {
      title: 'yacr — Yet Another CAD in Rust · 用 Rust 写的开源 CAD',
      description:
        'yacr 是一个开源 CAD：Rust 核心负责图纸、几何、命令与 wgpu 渲染，一套 React 界面跑在 Linux、Windows、macOS、Android 上，浏览器端提供只读查看器。预览构建可直接下载，尚非生产级 CAD。',
      ogTitle: 'yacr — Yet Another CAD in Rust',
      ogDescription:
        '一个 Rust 核心，一套 React 界面，五种载体。原生的 .ymodel 保存只重编码被改动的分片。预览构建可直接下载，尚非生产级 CAD。',
      twitterDescription:
        '开源 CAD：Rust 核心加一套 React 界面，跑在 Linux、Windows、macOS、Android 上，浏览器端是只读查看器。预览构建可直接下载。',
      navOpen: '打开导航菜单',
      navClose: '关闭导航菜单',
      copied: '命令已复制',
      copyFailed: '复制失败，请手动选择命令'
    },
    en: {
      title: 'yacr — Yet Another CAD in Rust · Open-source CAD',
      description:
        'yacr is an open-source CAD application: a Rust core owns drawings, geometry, commands and wgpu rendering, and one React interface runs on Linux, Windows, macOS, Android and as a read-only web viewer. Preview builds are downloadable; not yet production-grade.',
      ogTitle: 'yacr — Yet Another CAD in Rust',
      ogDescription:
        'One Rust core, one React interface, five surfaces. Native .ymodel saves only re-encode the shards that changed. Preview builds are downloadable; not yet production-grade.',
      twitterDescription:
        'Open-source CAD with a Rust core and one React interface on Linux, Windows, macOS and Android, plus a read-only web viewer. Preview builds are downloadable.',
      navOpen: 'Open navigation menu',
      navClose: 'Close navigation menu',
      copied: 'Command copied',
      copyFailed: 'Copy failed — select the command manually'
    }
  };

  const doc = document;
  const root = doc.documentElement;
  const liveRegion = doc.getElementById('live-region');
  const navToggle = doc.querySelector('.nav-toggle');
  const siteNav = doc.getElementById('site-nav');
  const header = doc.querySelector('.site-header');
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  const currentLang = () => (root.dataset.lang === 'en' ? 'en' : 'zh-CN');
  const strings = () => STRINGS[currentLang()];

  /* ---------------------------------------------------------------- language */

  function readStoredLanguage() {
    try {
      const stored = window.localStorage.getItem(LANG_KEY);
      return stored === 'en' || stored === 'zh-CN' ? stored : null;
    } catch (_error) {
      return null;
    }
  }

  function storeLanguage(lang) {
    try {
      window.localStorage.setItem(LANG_KEY, lang);
    } catch (_error) {
      /* localStorage can be unavailable under file:// or private modes. */
    }
  }

  function setMeta(attribute, name, value) {
    const element = doc.head.querySelector(`meta[${attribute}="${name}"]`);
    if (element) element.setAttribute('content', value);
  }

  function setAriaLabels(lang) {
    doc.querySelectorAll('[data-aria-zh]').forEach((element) => {
      if (element === navToggle) return;
      const value = lang === 'en' ? element.dataset.ariaEn : element.dataset.ariaZh;
      if (value) element.setAttribute('aria-label', value);
    });
  }

  function setNavToggleLabel() {
    if (!navToggle) return;
    const open = navToggle.getAttribute('aria-expanded') === 'true';
    navToggle.setAttribute('aria-label', open ? strings().navClose : strings().navOpen);
  }

  function setAltText(lang) {
    doc.querySelectorAll('[data-alt-zh]').forEach((element) => {
      const value = lang === 'en' ? element.dataset.altEn : element.dataset.altZh;
      if (value) element.setAttribute('alt', value);
    });
  }

  function applyLanguage(lang, persist) {
    const normalized = lang === 'en' ? 'en' : 'zh-CN';
    const copy = STRINGS[normalized];

    root.lang = normalized === 'en' ? 'en' : 'zh-CN';
    root.dataset.lang = normalized;

    doc.title = copy.title;
    setMeta('name', 'description', copy.description);
    setMeta('property', 'og:title', copy.ogTitle);
    setMeta('property', 'og:description', copy.ogDescription);
    setMeta('property', 'og:locale', normalized === 'en' ? 'en_US' : 'zh_CN');
    setMeta('name', 'twitter:title', copy.ogTitle);
    setMeta('name', 'twitter:description', copy.twitterDescription);

    doc.querySelectorAll('[data-lang-set]').forEach((button) => {
      button.setAttribute('aria-pressed', String(button.dataset.langSet === normalized));
    });

    setAriaLabels(normalized);
    setAltText(normalized);
    setNavToggleLabel();

    if (persist) storeLanguage(normalized);
  }

  doc.querySelectorAll('[data-lang-set]').forEach((button) => {
    button.addEventListener('click', () => {
      applyLanguage(button.dataset.langSet, true);
    });
  });

  applyLanguage(readStoredLanguage() || DEFAULT_LANG, false);

  /* -------------------------------------------------------------------- nav */

  function setNav(open, restoreFocus) {
    if (!navToggle || !siteNav) return;
    navToggle.setAttribute('aria-expanded', String(open));
    siteNav.dataset.open = open ? 'true' : 'false';
    doc.body.classList.toggle('nav-open', open);
    setNavToggleLabel();
    if (!open && restoreFocus) navToggle.focus();
  }

  if (navToggle && siteNav) {
    setNav(false, false);

    navToggle.addEventListener('click', () => {
      const open = navToggle.getAttribute('aria-expanded') !== 'true';
      setNav(open, false);
    });

    siteNav.addEventListener('click', (event) => {
      if (event.target.closest('a')) setNav(false, false);
    });

    doc.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && navToggle.getAttribute('aria-expanded') === 'true') {
        setNav(false, true);
      }
    });

    doc.addEventListener('click', (event) => {
      if (navToggle.getAttribute('aria-expanded') !== 'true') return;
      if (siteNav.contains(event.target) || navToggle.contains(event.target)) return;
      setNav(false, false);
    });

    window.addEventListener('resize', () => {
      if (window.innerWidth > 900) setNav(false, false);
    });
  }

  /* ----------------------------------------------------------------- header */

  let lastScrolled = false;
  function onScroll() {
    if (!header) return;
    const scrolled = window.scrollY > 8;
    if (scrolled !== lastScrolled) {
      lastScrolled = scrolled;
      header.classList.toggle('is-scrolled', scrolled);
    }
  }
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  /* --------------------------------------------------------------- scrollspy */

  const navLinks = Array.from(doc.querySelectorAll('[data-nav]'));
  const spySections = navLinks
    .map((link) => doc.getElementById(link.dataset.nav))
    .filter(Boolean);

  if ('IntersectionObserver' in window && spySections.length) {
    const spy = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          const id = entry.target.id;
          navLinks.forEach((link) => {
            if (link.dataset.nav === id) link.setAttribute('aria-current', 'true');
            else link.removeAttribute('aria-current');
          });
        });
      },
      { rootMargin: '-38% 0px -54% 0px', threshold: 0 }
    );
    spySections.forEach((section) => spy.observe(section));
  }

  /* ----------------------------------------------------------------- reveal */

  const revealItems = doc.querySelectorAll('.reveal');
  if (revealItems.length && 'IntersectionObserver' in window && !prefersReducedMotion.matches) {
    root.classList.add('has-reveal');
    const revealObserver = new IntersectionObserver(
      (entries, observer) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          entry.target.classList.add('is-visible');
          observer.unobserve(entry.target);
        });
      },
      { threshold: 0.12, rootMargin: '0px 0px -6% 0px' }
    );
    revealItems.forEach((item) => revealObserver.observe(item));
  }

  /* ------------------------------------------------------- release metadata */

  function normalizeBase(value) {
    if (typeof value !== 'string') return '';
    const trimmed = value.trim().replace(/\/+$/, '');
    return /^https:\/\//i.test(trimmed) ? trimmed : '';
  }

  function assetUrl(base, file) {
    const safeFile = String(file)
      .split('/')
      .map((part) => encodeURIComponent(part))
      .join('/');
    return `${base}/${safeFile}`;
  }

  function httpsUrl(value) {
    if (typeof value !== 'string' || !value.trim()) return '';
    try {
      const url = new URL(value.trim());
      return url.protocol === 'https:' ? url.href : '';
    } catch (_error) {
      return '';
    }
  }

  function releaseTagUrl(release) {
    if (typeof release !== 'string' || !release.trim()) return '';
    return `https://github.com/zenglanmu/yacr/releases/tag/${encodeURIComponent(release.trim())}`;
  }

  function formatMiB(bytes) {
    return (bytes / 1048576).toFixed(1);
  }

  function setReleaseVersion(value) {
    if (typeof value !== 'string' || !value.trim()) return;
    const version = value.trim();
    doc.querySelectorAll('[data-release-version]').forEach((node) => {
      node.textContent = version;
    });
  }

  function setReleaseDate(value) {
    if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value.trim())) return;
    const date = value.trim();
    doc.querySelectorAll('[data-release-date]').forEach((node) => {
      node.textContent = date;
      node.setAttribute('datetime', date);
    });
  }

  function setReleaseUrl(value) {
    const url = httpsUrl(value);
    if (!url) return;
    doc.querySelectorAll('[data-release-url]').forEach((node) => {
      node.href = url;
    });
  }

  function setReleaseCount(count) {
    if (!Number.isFinite(count) || count <= 0) return;
    doc.querySelectorAll('[data-release-assets]').forEach((node) => {
      node.textContent = String(count);
    });
  }

  function setReleaseTotal(bytes) {
    if (!Number.isFinite(bytes) || bytes <= 0) return;
    doc.querySelectorAll('[data-release-total]').forEach((node) => {
      node.textContent = `≈ ${formatMiB(bytes)} MiB`;
    });
  }

  function updateCommandTemplates(assets) {
    doc.querySelectorAll('[data-cmd-template]').forEach((code) => {
      const asset = assets[code.dataset.cmdFile];
      if (!asset || typeof asset.file !== 'string' || !asset.file) return;
      code.textContent = code.dataset.cmdTemplate.replace('{file}', asset.file);
      const command = code.closest('.cmd');
      const button = command ? command.querySelector('.copy-btn') : null;
      if (button) button.dataset.copy = code.textContent;
    });
  }

  /* `changelog.js` (a classic script loaded first) renders the fetched list; it
     reads these helpers when the fetch resolves. */
  window.YacrLanding = { doc, httpsUrl, setReleaseVersion, setReleaseDate, setReleaseUrl };

  /* -------------------------------------------------------------- downloads */

  async function hydrateDownloads() {
    let data;
    try {
      const response = await fetch('./downloads.json', { cache: 'no-store' });
      if (!response.ok) return;
      data = await response.json();
    } catch (_error) {
      /* file://, offline, or 404: keep the GitHub URLs written in the HTML. */
      return;
    }

    if (!data || typeof data !== 'object' || !data.assets || typeof data.assets !== 'object') {
      return;
    }

    const cdnBase = normalizeBase(data.cdnBase);
    const githubBase = normalizeBase(data.githubBase);
    const assets = data.assets;
    const release = typeof data.release === 'string' ? data.release.trim() : '';

    if (release) {
      setReleaseVersion(release);
      setReleaseUrl(releaseTagUrl(release));
    }

    const assetKeys = Object.keys(assets);
    setReleaseCount(assetKeys.length);

    const totalBytes = assetKeys.reduce((sum, key) => {
      const asset = assets[key];
      const size = asset ? Number(asset.size) : NaN;
      return Number.isFinite(size) && size > 0 ? sum + size : sum;
    }, 0);
    setReleaseTotal(totalBytes);

    doc.querySelectorAll('[data-file-for]').forEach((node) => {
      const asset = assets[node.dataset.fileFor];
      if (asset && typeof asset.file === 'string' && asset.file) {
        node.textContent = asset.file;
      }
    });

    doc.querySelectorAll('[data-size-for]').forEach((node) => {
      const asset = assets[node.dataset.sizeFor];
      const size = asset ? Number(asset.size) : NaN;
      if (!Number.isFinite(size) || size <= 0) return;
      const strong = doc.createElement('strong');
      strong.textContent = size.toLocaleString('en-US');
      const label = doc.createElement('span');
      label.textContent = `bytes · ≈ ${formatMiB(size)} MiB`;
      node.replaceChildren(strong, doc.createTextNode(' '), label);
    });

    doc.querySelectorAll('[data-sha-for]').forEach((node) => {
      const asset = assets[node.dataset.shaFor];
      const digest = asset && typeof asset.sha256 === 'string' ? asset.sha256.trim() : '';
      if (!/^[0-9a-f]{64}$/i.test(digest)) return;
      node.textContent = digest;
      const block = node.closest('.dl-hash');
      const button = block ? block.querySelector('.copy-btn') : null;
      if (button) button.dataset.copy = digest;
    });

    if (githubBase) {
      doc.querySelectorAll('[data-github]').forEach((link) => {
        const asset = assets[link.dataset.github];
        if (!asset || typeof asset.file !== 'string' || !asset.file) return;
        link.href = assetUrl(githubBase, `${asset.file}${link.dataset.githubSuffix || ''}`);
      });

      doc.querySelectorAll('[data-github-file]').forEach((link) => {
        if (link.dataset.githubFile) link.href = assetUrl(githubBase, link.dataset.githubFile);
      });
    }

    const primaryBase = cdnBase || githubBase;
    if (primaryBase) {
      doc.querySelectorAll('[data-download]').forEach((link) => {
        const asset = assets[link.dataset.download];
        if (!asset || typeof asset.file !== 'string' || !asset.file) return;
        link.href = assetUrl(primaryBase, asset.file);

        const badge = link.querySelector('.cdn-badge');
        if (badge) badge.hidden = !cdnBase;
      });
    }

    if (githubBase) {
      doc.querySelectorAll('[data-sha]').forEach((link) => {
        const asset = assets[link.dataset.sha];
        if (!asset || typeof asset.file !== 'string' || !asset.file) return;
        link.href = assetUrl(githubBase, `${asset.file}.sha256`);
      });
    }

    updateCommandTemplates(assets);
  }

  hydrateDownloads();

  /* -------------------------------------------------------------- changelog */


  async function hydrateChangelog() {
    let data;
    try {
      const response = await fetch('./changelog.json', { cache: 'no-store' });
      if (!response.ok) {
        window.YacrLandingRender.showFallback();
        return;
      }
      data = await response.json();
    } catch (_error) {
      window.YacrLandingRender.showFallback();
      return;
    }

    window.YacrLandingRender.render(data && Array.isArray(data.releases) ? data.releases : []);
  }

  hydrateChangelog();

  /* -------------------------------------------------------------- copy text */

  function announce(message) {
    if (!liveRegion) return;
    liveRegion.textContent = '';
    window.setTimeout(() => {
      liveRegion.textContent = message;
    }, 20);
  }

  async function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      try {
        await navigator.clipboard.writeText(text);
        return true;
      } catch (_error) {
        /* Fall through to the selection-based fallback. */
      }
    }

    const helper = doc.createElement('textarea');
    helper.className = 'copy-helper';
    helper.value = text;
    helper.setAttribute('readonly', '');
    helper.setAttribute('aria-hidden', 'true');
    doc.body.appendChild(helper);
    helper.select();
    helper.setSelectionRange(0, helper.value.length);

    let copied = false;
    try {
      copied = doc.execCommand('copy');
    } catch (_error) {
      copied = false;
    }
    helper.remove();
    return copied;
  }

  doc.querySelectorAll('[data-copy]').forEach((button) => {
    button.addEventListener('click', async () => {
      const copied = await copyText(button.dataset.copy || '');
      if (copied) {
        button.classList.add('is-copied');
        announce(strings().copied);
        window.clearTimeout(button._copyTimer);
        button._copyTimer = window.setTimeout(() => {
          button.classList.remove('is-copied');
        }, 1900);
      } else {
        announce(strings().copyFailed);
      }
    });
  });
})();
