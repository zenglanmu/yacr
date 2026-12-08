"""File-association and SAF document-picker checks for `scripts/test-android-host.py`.

Split out of the entry script so each code file stays under the 500-line bound.
`file_association_problems` stays a pure function so the self-test can mutate a
copy and prove it still fails.
"""
from __future__ import annotations

import copy
import json
import re

from .paths import (
    CONF,
    DWG_MIME_TYPES,
    FORMATS,
    GEN_ANDROID,
    ROOT,
    read,
)


def _association_extensions(association: dict) -> list[str]:
    """The association's extensions, normalized the way the manifest pathPatterns use."""
    return [str(ext).lstrip(".").lower() for ext in association.get("ext") or []]


def file_association_problems(associations: list, formats: dict) -> list[str]:
    """The `bundle.fileAssociations` -> manifest VIEW-filter contract.

    Android's system "Open with" list comes *only* from the intent filters
    tauri-build injects, so the association set must cover the whole importer
    surface declared by `packaging/mime/formats.json` (the single authority):

      (a) every canonical extension is declared by some association and nothing
          else is — an unknown extension would claim files this app cannot import;
      (b) every canonical mime type carries exactly its canonical extension list.
          Tauri emits one `<intent-filter>` per (association, mimeType) with one
          `<data android:pathPattern>` per ext, so a lost ext silently removes a
          format from the "Open with" list;
      (c) `application/octet-stream` lists **all** canonical extensions: content
          providers routinely report CAD files as octet-stream, and without that
          wildcard those files never match;
      (d) every association filters on the lowercase `view` action. Tauri writes
          the value verbatim into `android.intent.action.VIEW`, so a capitalised
          `VIEW` produces a filter that never fires;
      (e) the pinned `.dwg` provider mime names survive (see `DWG_MIME_TYPES`).

    `mimeType` is mandatory: Tauri's no-mime fallback infers a type from the
    extension (or emits a scheme-less filter that never matches), which is the
    opposite of an honest association. The in-app SAF picker is a different
    contract and stays `*/*` in `DocumentPicker.kt`; these filters only drive the
    system file-opened surface.
    """
    problems: list[str] = []
    if not associations:
        return ["tauri.conf.json: bundle.fileAssociations must declare the importer mime set"]

    canonical = [str(ext).lstrip(".").lower() for ext in formats.get("extensions") or []]
    declared = formats.get("mimeTypes") or []
    extras = [str(mime) for mime in formats.get("androidExtraMimeTypes") or []]
    if not canonical or not declared or not extras:
        return [
            f"{FORMATS.relative_to(ROOT)}: extensions, mimeTypes and "
            "androidExtraMimeTypes must all be non-empty"
        ]
    canonical_set = set(canonical)

    by_mime: dict[str, list] = {}
    for association in associations:
        mime = association.get("mimeType")
        if not mime:
            problems.append(
                "tauri.conf.json: every file association needs an explicit 'mimeType' "
                f"(got ext {_association_extensions(association)}); Tauri's no-mime "
                "fallback emits a filter that never matches"
            )
            continue
        by_mime.setdefault(str(mime), []).append(association)

    # (d) ACTION_VIEW, spelled the way Tauri writes it into the manifest.
    for association in associations:
        actions = [str(action) for action in association.get("androidIntentActionFilters") or []]
        if "view" not in actions:
            problems.append(
                "tauri.conf.json: each file association must filter on ACTION_VIEW as the "
                "lowercase action 'view' (`androidIntentActionFilters: [\"view\"]`); "
                f"'{association.get('mimeType') or _association_extensions(association)}' "
                f"has {actions}"
            )

    # (a) the union of declared extensions is exactly the canonical importer set.
    covered = {ext for association in associations for ext in _association_extensions(association)}
    if covered != canonical_set:
        problems.append(
            "tauri.conf.json: bundle.fileAssociations must cover exactly the extensions in "
            f"{FORMATS.relative_to(ROOT)} (missing {sorted(canonical_set - covered)}, "
            f"unexpected {sorted(covered - canonical_set)})"
        )

    # (b) every canonical mime type -> exactly its canonical extension list.
    for entry in declared:
        mime = str(entry.get("type"))
        expected = [str(ext).lstrip(".").lower() for ext in entry.get("extensions") or []]
        matches = by_mime.get(mime) or []
        if not matches:
            problems.append(f"tauri.conf.json: the file associations must keep mimeType '{mime}'")
            continue
        for association in matches:
            actual = _association_extensions(association)
            if actual != expected:
                problems.append(
                    f"tauri.conf.json: '{mime}' must declare ext {expected}, got {actual}"
                )

    # (e) the historical .dwg provider set, asserted independently of the JSON so
    # that shrinking the JSON itself is caught here too.
    for mime in DWG_MIME_TYPES:
        if mime not in by_mime:
            problems.append(
                f"tauri.conf.json: the .dwg file associations must keep mimeType '{mime}'"
            )

    # (c) the extra (wildcard) types must list the whole canonical set.
    for mime in extras:
        matches = by_mime.get(mime) or []
        if not matches:
            problems.append(
                f"tauri.conf.json: the '{mime}' wildcard association is required: content "
                "providers routinely report CAD files as octet-stream, and without it "
                "'Open with' never matches those files"
            )
            continue
        for association in matches:
            actual = _association_extensions(association)
            if sorted(actual) != sorted(canonical):
                problems.append(
                    f"tauri.conf.json: the '{mime}' wildcard must list exactly the "
                    f"{len(canonical)} canonical extensions, got {actual}"
                )
    return problems


def self_test_file_associations() -> list[str]:
    """Mutate each clause of `file_association_problems`; every mutation must be reported.

    The real check runs against the committed conf, so a guard that has stopped
    working would stay green forever. Same pattern as `scripts/test-macos-host.py`.
    """
    problems: list[str] = []
    if not FORMATS.is_file() or not CONF.is_file():
        return problems  # the real check already reports the missing file
    formats = json.loads(read(FORMATS))
    baseline = json.loads(read(CONF)).get("bundle", {}).get("fileAssociations") or []
    wildcard = (formats.get("androidExtraMimeTypes") or [None])[0]

    def without(mime: str) -> list[dict]:
        return [association for association in baseline if association.get("mimeType") != mime]

    def with_field(mime: str, field: str, value: object) -> list[dict]:
        return [
            {**association, field: value} if association.get("mimeType") == mime else association
            for association in baseline
        ]

    mutations: list[tuple[str, list[dict]]] = [
        # (b)+(e): a canonical type disappears.
        ("a canonical mime type dropped", without("application/x-ifc")),
        # (b): a grouped type loses one of its extensions.
        ("a mime type's extension list shortened", with_field("model/step", "ext", ["step"])),
        # (d): the schema's action vocabulary is case-sensitive in the manifest.
        ("a capitalised intent action", with_field("image/vnd.dwg", "androidIntentActionFilters", ["VIEW"])),
        ("a missing ACTION_VIEW filter", with_field("image/vnd.dwg", "androidIntentActionFilters", [])),
        # (b): mimeType is mandatory on Android.
        ("an association without mimeType", with_field("image/vnd.dwg", "mimeType", None)),
        # (e): the oldest pinned DWG name.
        ("a pinned .dwg mime type dropped", without("application/autocad_dwg")),
    ]
    if wildcard:
        # (a)+(c): the wildcard carries the canonical set even though every ext is
        # also named by a type-specific association.
        mutations.append(("the octet-stream wildcard dropped", without(wildcard)))
        trimmed = copy.deepcopy(baseline)
        for association in trimmed:
            if association.get("mimeType") == wildcard:
                association["ext"] = _association_extensions(association)[:-1]
        mutations.append(("the octet-stream wildcard missing an extension", trimmed))

    for label, mutated in mutations:
        if not file_association_problems(mutated, formats):
            problems.append(f"self-test: file-association mutation not detected ({label})")
    return problems

def check_document_picker_wiring() -> list[str]:
    """The Kotlin half of the SAF document contract (open + save/export).

    The native host drives Kotlin through instance JNI on `MainActivity`:
    `documentLaunchOpen(initialUri)`, `documentLaunchSave(defaultName)`,
    `documentReadUri(uri)`, `documentStagingPath()`,
    `documentWriteUriFromPath(uri, path)`, `documentReadUriSyncToPath(uri)`,
    `documentWriteSiblingBackupFromPath(uri, path)` and `documentSnapshot()`.
    `DocumentPicker.kt` must own the picker/read plumbing so
    the Activity keeps holding no document state (iron rule 8), and the picker must
    be registered through `registerForActivityResult` — never `onActivityResult`.
    What is pinned here is only the wiring: no APK is built and no device is run.

    `bundle.fileAssociations` is pinned as well: tauri-build turns each entry into
    the activity's VIEW intent filters at build time, so the committed
    `AndroidManifest.xml` deliberately has no hand-edited association block.
    """
    problems: list[str] = []
    java_dir = GEN_ANDROID / "app" / "src" / "main" / "java" / "io" / "github" / "zenglanmu" / "yacr"
    activity_path = java_dir / "MainActivity.kt"
    picker_path = java_dir / "DocumentPicker.kt"
    if not activity_path.is_file():
        return [f"missing {activity_path.relative_to(ROOT)}"]
    if not picker_path.is_file():
        return [
            f"missing {picker_path.relative_to(ROOT)} "
            "(the SAF picker/read slot must not be folded into MainActivity)"
        ]
    activity = read(activity_path)
    picker = read(picker_path)

    # Picker plumbing lives in DocumentPicker.kt.
    for fragment in (
        "Intent.ACTION_OPEN_DOCUMENT",
        "Intent.ACTION_CREATE_DOCUMENT",
        "Intent.CATEGORY_OPENABLE",
        "contentResolver.openInputStream(",
        "contentResolver.openOutputStream(",
        '"wt"',
        "File.createTempFile(",
        "output.fd.sync()",
        "DocumentsContract.createDocument(",
        "takePersistableUriPermission(",
        "FLAG_GRANT_READ_URI_PERMISSION",
        "FLAG_GRANT_WRITE_URI_PERMISSION",
        "FLAG_GRANT_PERSISTABLE_URI_PERMISSION",
        "registerForActivityResult(",
        "ActivityResultContracts.StartActivityForResult()",
        "ActivityResultLauncher<Intent>",
        "Intent.EXTRA_TITLE",
        '"application/octet-stream"',
        '"*/*"',
        "OpenableColumns.DISPLAY_NAME",
        "generation",
    ):
        if fragment not in picker:
            problems.append(f"DocumentPicker.kt: SAF wiring missing '{fragment}'")
    if "Intent.ACTION_GET_CONTENT" in picker:
        problems.append(
            "DocumentPicker.kt: use ACTION_OPEN_DOCUMENT (SAF grant), never ACTION_GET_CONTENT"
        )
    if "override fun onActivityResult" in activity or "override fun onActivityResult" in picker:
        problems.append(
            "MainActivity.kt: picker results must arrive through registerForActivityResult, "
            "not an onActivityResult override"
        )
    # 64 KiB read buffer: the whole document is streamed, never a truncated read.
    if not re.search(r"64 \* 1024", picker):
        problems.append("DocumentPicker.kt: document reads must use a 64 KiB buffer")
    # The state codes are the cross-language transport contract (NONE..FAILED).
    for name, value in (
        ("STATE_NONE", 0),
        ("STATE_LOADING", 1),
        ("STATE_OK", 2),
        ("STATE_CANCELLED", 3),
        ("STATE_FAILED", 4),
    ):
        if not re.search(rf"const val {name} = {value}\b", picker):
            problems.append(f"DocumentPicker.kt: `const val {name} = {value}` must stay declared")
    # Terminal results are consumed exactly once; a poll must not replay them.
    if "slot = EMPTY" not in picker:
        problems.append("DocumentPicker.kt: terminal snapshot results must be consumed (slot = EMPTY)")

    # The eight JNI entry points are on the Activity (that is what Rust calls).
    for signature in (
        "fun documentLaunchOpen(initialUri: String?)",
        "fun documentLaunchSave(defaultName: String)",
        "fun documentReadUri(uri: String)",
        "fun documentStagingPath(): String",
        "fun documentWriteUriFromPath(uri: String, path: String)",
        "fun documentReadUriSyncToPath(uri: String): String?",
        "fun documentWriteSiblingBackupFromPath(uri: String, path: String): Boolean",
        "fun documentSnapshot(): Array<Any?>",
    ):
        if signature not in activity:
            problems.append(f"MainActivity.kt: Rust-facing document entry point missing: `{signature}`")
    for delegation in (
        "documentPicker.documentLaunchOpen(initialUri)",
        "documentPicker.documentLaunchSave(defaultName)",
        "documentPicker.documentReadUri(uri)",
        "documentPicker.documentStagingPath()",
        "documentPicker.documentWriteUriFromPath(uri, path)",
        "documentPicker.documentReadUriSyncToPath(uri)",
        "documentPicker.documentWriteSiblingBackupFromPath(uri, path)",
        "documentPicker.documentSnapshot()",
    ):
        if delegation not in activity:
            problems.append(f"MainActivity.kt: the document entry points must delegate to DocumentPicker ({delegation})")
    # External "Open with": onCreate and onNewIntent both arm the same read slot.
    if "override fun onNewIntent(intent: Intent)" not in activity:
        problems.append("MainActivity.kt: external 'Open with' must be handled in onNewIntent")
    if "setIntent(intent)" not in activity:
        problems.append("MainActivity.kt: onNewIntent must setIntent(intent) so the carrier sees the document")
    if activity.count("handleIncomingIntent(intent)") < 2:
        problems.append(
            "MainActivity.kt: both onCreate and onNewIntent must arm the incoming-document read"
        )

    # fileAssociations -> tauri-build injects the VIEW filters into the manifest.
    # The association *set* is derived from the single authority
    # (`packaging/mime/formats.json`), not from this file: `file_association_problems`
    # is a pure function so the self-test below can prove it still fails.
    if not FORMATS.is_file():
        problems.append(f"missing {FORMATS.relative_to(ROOT)} (file-association authority)")
    else:
        conf = json.loads(read(CONF))
        associations = conf.get("bundle", {}).get("fileAssociations") or []
        problems.extend(file_association_problems(associations, json.loads(read(FORMATS))))

    # Release R8 obfuscation: the five Java methods are called from Rust by exact
    # name/descriptor, so they must be pinned. This is not theoretical: a release
    # build without the keep block silently removed `documentLaunchOpen` from
    # classes.dex (R8 saw no Java caller) and every picker call would fail at
    # runtime with NoSuchMethodError.
    proguard = read(GEN_ANDROID / "app" / "proguard-rules.pro")
    if "-keepclassmembers class io.github.zenglanmu.yacr.MainActivity" not in proguard:
        problems.append(
            "gen/android/app/proguard-rules.pro: the JNI document methods need a "
            "-keepclassmembers class io.github.zenglanmu.yacr.MainActivity block"
        )
    for descriptor in (
        "void documentLaunchOpen(java.lang.String);",
        "void documentLaunchSave(java.lang.String);",
        "void documentReadUri(java.lang.String);",
        "java.lang.String documentStagingPath();",
        "void documentWriteUriFromPath(java.lang.String, java.lang.String);",
        "java.lang.String documentReadUriSyncToPath(java.lang.String);",
        "boolean documentWriteSiblingBackupFromPath(java.lang.String, java.lang.String);",
        "java.lang.Object[] documentSnapshot();",
    ):
        if descriptor not in proguard:
            problems.append(
                f"proguard-rules.pro: JNI method must be kept verbatim: `{descriptor}`"
            )
    return problems
