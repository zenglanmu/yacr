#!/usr/bin/env python3
"""Contract test for the static yacr landing page and its deployment path.

Standard library only. It deliberately does not run any network call, browser or
Cloudflare command: it checks the committed page/manifest shape and the
fail-closed fragments of the two deployment scripts and the manual workflow.

Run: python3 scripts/test-landing-site.py
"""
from __future__ import annotations

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LANDING = ROOT / "apps" / "landing"
DEPLOY = ROOT / "scripts" / "deploy-landing-pages.sh"
UPLOAD = ROOT / "scripts" / "upload-r2-downloads.sh"
PUBLISH = ROOT / ".github" / "workflows" / "publish-release.yml"
WORKFLOW = ROOT / ".github" / "workflows" / "site.yml"
BUILD_CHANGELOG = ROOT / "scripts" / "build-landing-changelog.py"
CHANGELOG = LANDING / "changelog.json"
RELEASE_NOTES = ROOT / "docs" / "release-notes"
HEADERS = LANDING / "_headers"

RELEASE = "v0.1.27"
GITHUB_BASE = "https://github.com/zenglanmu/yacr/releases/download/v0.1.27/"
# v0.1.27 is mirrored to the R2 bucket custom domain by the Landing site
# workflow; the committed manifest carries the same base as the deployed page.
CDN_BASE = "https://dl-yacr.snakeheartgo.top/releases/v0.1.27"
KNOWN_ASSETS = {
    "linux": ("yacr-0.1.27-linux-x86_64.flatpak", 146950712),
    "windows": ("yacr-0.1.27-windows-x86_64.zip", 133697064),
    "macos": ("yacr-0.1.27-macos-universal.tar.gz", 198953800),
    "android": ("app-universal-release.apk", 145668363),
    "ios": ("Yacr-0.1.27-ios-release-unsigned.ipa", 86787359),
}

# The page shows five genuine product screenshots (one hero plate plus a
# gallery of four); every asset must exist, be a PNG and keep the declared
# pixel size (the <img width/height> derive from it).
SCREENSHOT_DIR = LANDING / "assets" / "screenshots"
SCREENSHOTS = {
    "01-desktop-hero.png": (1600, 904),
    "02-gltf-helmet.png": (1600, 904),
    "03-step-3d.png": (1600, 904),
    "06-skp-preview.png": (1600, 904),
    "07-rvt-preview.png": (1600, 904),
}


def check_screenshots(errors: list[str]) -> None:
    for name, expected in SCREENSHOTS.items():
        path = SCREENSHOT_DIR / name
        if not path.is_file():
            fail(f"missing screenshot asset: {path.relative_to(ROOT)}", errors)
            continue
        data = path.read_bytes()
        if data[:8] != b"\x89PNG\r\n\x1a\n":
            fail(f"{name} is not a PNG", errors)
            continue
        if len(data) < 24:
            fail(f"{name} is truncated", errors)
            continue
        width = int.from_bytes(data[16:20], "big")
        height = int.from_bytes(data[20:24], "big")
        if (width, height) != expected:
            fail(
                f"{name} is {width}x{height}; page/contract expect "
                f"{expected[0]}x{expected[1]}",
                errors,
            )


def fail(message: str, errors: list[str]) -> None:
    errors.append(message)


def non_empty(path: pathlib.Path, errors: list[str]) -> str | None:
    if not path.is_file():
        fail(f"missing file: {path.relative_to(ROOT)}", errors)
        return None
    text = path.read_text(encoding="utf-8")
    if not text.strip():
        fail(f"empty file: {path.relative_to(ROOT)}", errors)
        return None
    return text


def check_manifest(text: str, errors: list[str]) -> None:
    try:
        data = json.loads(text)
    except json.JSONDecodeError as exc:
        fail(f"downloads.json is not valid JSON: {exc}", errors)
        return
    if not isinstance(data, dict):
        fail("downloads.json must be a JSON object", errors)
        return

    if data.get("release") != RELEASE:
        fail(f"downloads.json release must be {RELEASE!r}", errors)
    if data.get("githubBase") != GITHUB_BASE:
        fail(f"downloads.json githubBase must be {GITHUB_BASE!r}", errors)
    if data.get("cdnBase") != CDN_BASE:
        fail(
            f"downloads.json cdnBase must be {CDN_BASE!r} (null = GitHub Release "
            "fallback, otherwise the CDN base the R2 mirror wrote)",
            errors,
        )

    cdn_base = data.get("cdnBase")
    if cdn_base is not None and not (
        isinstance(cdn_base, str) and cdn_base.startswith("https://")
    ):
        fail("downloads.json cdnBase must be null or an https:// URL", errors)

    assets = data.get("assets")
    if not isinstance(assets, dict):
        fail("downloads.json assets must be an object", errors)
        return
    for label, (filename, size) in KNOWN_ASSETS.items():
        entry = assets.get(label)
        if not isinstance(entry, dict):
            fail(f"downloads.json assets.{label} is missing", errors)
            continue
        if entry.get("file") != filename:
            fail(
                f"downloads.json assets.{label}.file must be {filename!r}",
                errors,
            )
        if entry.get("size") != size:
            fail(f"downloads.json assets.{label}.size must be {size}", errors)
        sha256 = entry.get("sha256")
        # The committed fallback manifest may omit hashes; when the R2 mirror
        # rewrites it (`upload-r2-downloads.sh`) every asset carries one.
        if sha256 is not None and (
            not isinstance(sha256, str)
            or re.fullmatch(r"[0-9a-fA-F]{64}", sha256) is None
        ):
            fail(f"downloads.json assets.{label}.sha256 is not a SHA-256 digest", errors)


def check_changelog(text: str, release: str | None, errors: list[str]) -> None:
    try:
        data = json.loads(text)
    except json.JSONDecodeError as exc:
        fail(f"changelog.json is not valid JSON: {exc}", errors)
        return
    if not isinstance(data, dict):
        fail("changelog.json must be a JSON object", errors)
        return
    if data.get("generatedFrom") != "docs/release-notes":
        fail("changelog.json generatedFrom must be 'docs/release-notes'", errors)
    releases = data.get("releases")
    if not isinstance(releases, list) or not releases:
        fail("changelog.json releases must be a non-empty array", errors)
        return

    keys: list[tuple[int, int, int]] = []
    versions: list[str] = []
    for index, entry in enumerate(releases):
        where = f"changelog.json releases[{index}]"
        if not isinstance(entry, dict):
            fail(f"{where} must be an object", errors)
            continue
        version = entry.get("version")
        if not isinstance(version, str) or re.fullmatch(r"v\d+\.\d+\.\d+", version) is None:
            fail(f"{where}.version must be vMAJOR.MINOR.PATCH", errors)
        else:
            versions.append(version)
            keys.append(tuple(int(part) for part in version[1:].split(".")))  # type: ignore[arg-type]
        if not isinstance(entry.get("title"), str) or not entry["title"].strip():
            fail(f"{where}.title must be a non-empty string", errors)
        url = entry.get("url")
        if not isinstance(url, str) or not url.startswith(
            "https://github.com/zenglanmu/yacr/releases/tag/"
        ):
            fail(f"{where}.url must be a GitHub release tag URL", errors)
        date = entry.get("date")
        if date is not None and (
            not isinstance(date, str) or re.fullmatch(r"\d{4}-\d{2}-\d{2}", date) is None
        ):
            fail(f"{where}.date must be null or YYYY-MM-DD", errors)
        sections = entry.get("sections")
        if not isinstance(sections, list) or not sections:
            fail(f"{where}.sections must be a non-empty array", errors)
            continue
        has_en_note = (
            isinstance(version, str)
            and (RELEASE_NOTES / "en" / f"{version}.md").is_file()
        )
        for section_index, section in enumerate(sections):
            section_where = f"{where}.sections[{section_index}]"
            if not isinstance(section, dict):
                fail(f"{where}.sections entries must be objects", errors)
                continue
            if not isinstance(section.get("heading"), str) or not section["heading"].strip():
                fail(f"{where}.sections[].heading must be a non-empty string", errors)
            heading_en = section.get("headingEn")
            if heading_en is not None and (
                not isinstance(heading_en, str) or not heading_en.strip()
            ):
                fail(f"{section_where}.headingEn must be a non-empty string", errors)
            items = section.get("items")
            if not isinstance(items, list) or not items:
                fail(f"{where}.sections[].items must be a non-empty array", errors)
                continue
            if any(not isinstance(item, str) or not item.strip() for item in items):
                fail(f"{where}.sections[].items must be non-empty strings", errors)
            items_en = section.get("itemsEn")
            if items_en is not None:
                if not isinstance(items_en, list) or len(items_en) != len(items):
                    fail(
                        f"{section_where}.itemsEn must pair one-to-one with items",
                        errors,
                    )
                elif any(
                    not isinstance(item, str) or not item.strip() for item in items_en
                ):
                    fail(f"{section_where}.itemsEn must be non-empty strings", errors)
            if has_en_note and (heading_en is None or items_en is None):
                fail(
                    f"{section_where} must carry headingEn/itemsEn because "
                    f"docs/release-notes/en/{version}.md exists",
                    errors,
                )

    if len(versions) != len(set(versions)):
        fail("changelog.json releases contain duplicate versions", errors)
    if keys and keys != sorted(keys, reverse=True):
        fail("changelog.json releases must be newest-first", errors)
    if release is not None and versions and versions[0] != release:
        fail(
            f"changelog.json latest release {versions[0]!r} must match "
            f"downloads.json release {release!r}",
            errors,
        )


def check_changelog_freshness(errors: list[str]) -> None:
    """The committed changelog must equal a fresh build from the release notes."""
    try:
        completed = subprocess.run(
            [sys.executable, str(BUILD_CHANGELOG), "--check"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
    except OSError as exc:
        fail(f"could not run scripts/build-landing-changelog.py: {exc}", errors)
        return
    if completed.returncode != 0:
        detail = (completed.stderr or completed.stdout).strip()
        fail(
            "apps/landing/changelog.json is stale; run "
            f"scripts/build-landing-changelog.py ({detail})",
            errors,
        )


def check_headers(text: str, errors: list[str]) -> None:
    """`/downloads.json` must stay cross-origin readable by the desktop/web app.

    The in-app update check fetches this manifest from `tauri://localhost` /
    `http://tauri.localhost` / the web bundle origin, so the landing deployment
    has to send `Access-Control-Allow-Origin: *`. The rest of the site stays
    same-origin-only (`connect-src 'self'`).
    """
    blocks: dict[str, list[str]] = {}
    current: str | None = None
    for line in text.splitlines():
        if line and not line[0].isspace():
            current = line.strip()
            blocks[current] = []
        elif current is not None:
            blocks[current].append(line.strip())
    manifest = blocks.get("/downloads.json")
    if manifest is None:
        fail("apps/landing/_headers has no /downloads.json block", errors)
        return
    headers = [line for line in manifest if line]
    if "Access-Control-Allow-Origin: *" not in headers:
        fail(
            "apps/landing/_headers /downloads.json must send "
            "'Access-Control-Allow-Origin: *' for the in-app update check",
            errors,
        )
    if "Content-Type: application/json; charset=utf-8" not in headers:
        fail("apps/landing/_headers /downloads.json must declare JSON content type", errors)


def check_index(text: str, errors: list[str]) -> None:
    for fragment in (
        "yacr.pages.dev",
        "yacr-examples.pages.dev",
        "REAL SCREENSHOT",
        "725K",
        "979",
        "981",
        "289",
        "690",
        "690 partial, 2 not implemented",
        "Rust",
        "React",
        "Tauri",
        "AGPL",
        "Cloudflare",
    ):
        if fragment not in text:
            fail(f"apps/landing/index.html is missing {fragment!r}", errors)

    # The showcase must reference exactly the five checked captures — no stale
    # Chinese-UI asset and no undeclared screenshot file.
    referenced = set(re.findall(r"assets/screenshots/[A-Za-z0-9._-]+", text))
    expected = {f"assets/screenshots/{name}" for name in SCREENSHOTS}
    for path in sorted(expected - referenced):
        fail(f"apps/landing/index.html does not reference {path!r}", errors)
    for path in sorted(referenced - expected):
        fail(
            f"apps/landing/index.html references an undeclared screenshot: {path!r}",
            errors,
        )


def check_main_js(text: str, errors: list[str]) -> None:
    for fragment in ("downloads.json", "changelog.json", "cdnBase"):
        if fragment not in text:
            fail(f"apps/landing/main.js is missing {fragment!r}", errors)
    if "catch" not in text and "githubBase" not in text:
        fail(
            "apps/landing/main.js has no fallback path when the manifest fetch fails "
            "(expected `catch` or `githubBase`)",
            errors,
        )


def check_scripts(errors: list[str]) -> None:
    deploy = non_empty(DEPLOY, errors)
    if deploy is not None:
        for fragment in (
            "set -euo pipefail",
            "wrangler",
            "pages deploy",
            "yacr",
            "CLOUDFLARE_API_TOKEN",
            "CLOUDFLARE_ACCOUNT_ID",
            "node --check",
            "downloads.json",
            "build-landing-changelog.py",
        ):
            if fragment not in deploy:
                fail(f"scripts/deploy-landing-pages.sh is missing {fragment!r}", errors)

    upload = non_empty(UPLOAD, errors)
    if upload is not None:
        for fragment in (
            "set -euo pipefail",
            "domains/managed",
            "result.domain",
            "--remote",
            "sha256sum -c",
            "releases/",
            "downloads.json",
            "app-universal-release.apk",
            "Yacr-${VER}-ios-release-unsigned.ipa",
            "*.ipa",
            "R2_PUBLIC_BASE",
            "dl-yacr.snakeheartgo.top",
            "R2_PRUNE_OLD_RELEASES",
            "R2_KEEP_RELEASES",
            "R2 still has objects outside",
        ):
            if fragment not in upload:
                fail(f"scripts/upload-r2-downloads.sh is missing {fragment!r}", errors)

    # GitHub Releases are the archive and must never be pruned; R2 is only the
    # live mirror of the newest release.
    if "gh release delete" in upload:
        fail(
            "scripts/upload-r2-downloads.sh must not delete GitHub Releases or "
            "assets; only R2 is pruned",
            errors,
        )


def check_workflow(errors: list[str]) -> None:
    text = non_empty(WORKFLOW, errors)
    if text is None:
        return
    for fragment in (
        "workflow_dispatch",
        "upload_downloads",
        "scripts/upload-r2-downloads.sh",
        "scripts/deploy-landing-pages.sh",
        "CLOUDFLARE_API_TOKEN",
        "secrets.CLOUDFLARE_ACCOUNT_ID",
        "R2_PUBLIC_BASE",
        "public_base",
        "prune_old_releases",
        "keep_releases",
        "R2_KEEP_RELEASES",
        "concurrency",
        "timeout-minutes",
    ):
        if fragment not in text:
            fail(f".github/workflows/site.yml is missing {fragment!r}", errors)

    # Manual-only: a tag push can race `publish-release.yml` before the release
    # assets exist, so this workflow must not gain a `v*` tag trigger.
    if "refs/tags/v" in text:
        fail(
            ".github/workflows/site.yml must stay workflow_dispatch-only; a tag "
            "trigger can race publish-release.yml before assets exist",
            errors,
        )
    if re.search(r"continue-on-error\s*:\s*true\b", text, re.IGNORECASE):
        fail(".github/workflows/site.yml must not use continue-on-error: true", errors)
    if "gh release" in text:
        fail(
            ".github/workflows/site.yml must not publish a GitHub Release "
            "(publish-release.yml is the only entry point)",
            errors,
        )


def check_release_retention(errors: list[str]) -> None:
    """GitHub Releases keep every published version.

    R2 is pruned to the live release by `upload-r2-downloads.sh`, but the
    public archive is GitHub: neither the publisher nor the landing workflow may
    delete a release or its assets.
    """
    for label, path in (
        ("publish-release.yml", PUBLISH),
        ("site.yml", WORKFLOW),
    ):
        text = non_empty(path, errors)
        if text is None:
            continue
        for forbidden in ("gh release delete", "--delete-assets"):
            if forbidden in text:
                fail(
                    f".github/workflows/{label} must keep every GitHub release "
                    f"(found {forbidden!r}); only R2 is pruned",
                    errors,
                )


def main() -> int:
    errors: list[str] = []
    texts: dict[str, str] = {}
    for name in (
        "index.html",
        "styles.css",
        "main.js",
        "downloads.json",
        "changelog.json",
    ):
        text = non_empty(LANDING / name, errors)
        if text is not None:
            texts[name] = text
    release: str | None = None
    if "downloads.json" in texts:
        check_manifest(texts["downloads.json"], errors)
        try:
            parsed = json.loads(texts["downloads.json"])
        except json.JSONDecodeError:
            parsed = None
        if isinstance(parsed, dict) and isinstance(parsed.get("release"), str):
            release = parsed["release"]
    if "changelog.json" in texts:
        check_changelog(texts["changelog.json"], release, errors)
    check_changelog_freshness(errors)
    if "index.html" in texts:
        check_index(texts["index.html"], errors)
    check_screenshots(errors)
    if "main.js" in texts:
        check_main_js(texts["main.js"], errors)
    headers = non_empty(HEADERS, errors)
    if headers is not None:
        check_headers(headers, errors)
    check_scripts(errors)
    check_workflow(errors)
    check_release_retention(errors)

    if errors:
        print(f"FAIL: {len(errors)} landing-site contract problem(s):", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1
    print("OK: landing page, download manifest and deployment entry points satisfy the contract")
    return 0


if __name__ == "__main__":
    sys.exit(main())
