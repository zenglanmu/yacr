package io.github.zenglanmu.yacr

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.util.Log
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts
import java.io.File
import java.io.FileInputStream
import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.io.IOException

/**
 * Storage Access Framework (SAF) open/save mediation for the native-below Android
 * host.
 *
 * This class owns **no** CAD/document state (`AGENTS.md` iron rule 8): it owns one
 * *interaction slot* — the state of the one picker/read the native host asked for
 * and, at the very most, the bytes of one finished read. The Rust CAD session is the
 * only document authority; it drives this class through `MainActivity`'s five
 * `document*` methods (instance JNI) and **consumes** every terminal result with
 * [documentSnapshot], so a value here can never be mistaken for a second copy of the
 * document.
 *
 * The transport states are mirrored by the Rust side. Cancellation is a distinct
 * state, never a failure: a user who backs out of the picker produced no error, and
 * the host must be able to tell "cancelled" from "failed". A failure is always an
 * explicit [STATE_FAILED] with a message — there is no empty success and no
 * fabricated byte array.
 *
 * ## Why the open picker uses the wildcard MIME type
 *
 * `.dwg` providers routinely report `application/octet-stream` (or a vendor type)
 * instead of a drawing MIME type, so a narrow filter would grey out the very files
 * this host exists to open. `ACTION_OPEN_DOCUMENT` (not `ACTION_GET_CONTENT`) is the
 * SAF action: it returns a `content://` URI with a per-URI grant, which is exactly
 * what [documentReadUri] reads and [documentWriteUriFromPath] writes.
 */
class DocumentPicker(private val activity: MainActivity) {
  /** One immutable observation of the interaction slot. */
  private class Slot(
    val state: Int,
    val uri: String?,
    val name: String?,
    val error: String?,
    val bytes: ByteArray?,
    /**
     * App-private cache file holding an opened document, when the read was too
     * large to keep in the Java heap. Rust owns the file after the snapshot is
     * consumed and deletes it after reading. A save target has neither [bytes]
     * nor [path].
     */
    val path: String?,
  )

  companion object {
    /** No interaction pending. */
    const val STATE_NONE = 0
    /** A read is in flight; `uri`/`name` are already known. */
    const val STATE_LOADING = 1
    /** Terminal: a read produced `bytes`, or a save destination was chosen. */
    const val STATE_OK = 2
    /** Terminal: the user backed out of the picker (not an error). */
    const val STATE_CANCELLED = 3
    /** Terminal: the interaction failed; `error` says why. */
    const val STATE_FAILED = 4

    private const val TAG = "yacr"
    /** Read in 64 KiB chunks: one buffer for the whole document, no growth per read. */
    private const val READ_BUFFER_BYTES = 64 * 1024
    private const val READ_WORKER_NAME = "yacr-document-read"

    /** Nothing pending; shared because slots are immutable. */
    private val EMPTY = Slot(STATE_NONE, null, null, null, null, null)
  }

  /** Guards [generation] and every field of [slot] (JNI reads/writes cross threads). */
  private val lock = Any()

  /**
   * Monotonic interaction counter. A background read captures its value and only
   * publishes if it still matches, so a stale read can never overwrite a newer
   * picker/intent result.
   */
  private var generation = 0L

  private var slot = EMPTY

  /**
   * Whether the pending picker result is a save destination. Owned by the launch
   * calls and read once when the result arrives; the *purpose* of the interaction
   * otherwise stays on the Rust side (the two sides cannot disagree about it).
   */
  private var pendingSave = false

  private var launcher: ActivityResultLauncher<Intent>? = null

  /**
   * Registers the picker launcher. Must run in `MainActivity.onCreate` after
   * `super.onCreate` and before the activity is STARTED; `onActivityResult` is
   * deliberately not overridden.
   */
  fun register() {
    if (launcher != null) {
      Log.w(TAG, "document picker: register() called twice; keeping the first launcher")
      return
    }
    launcher = activity.registerForActivityResult(
      ActivityResultContracts.StartActivityForResult(),
    ) { result -> onPickerResult(result.resultCode, result.data) }
  }

  // ---------------------------------------------------------------------------
  // Rust -> Kotlin launch calls (one interaction at a time; Rust gates open/save)
  // ---------------------------------------------------------------------------

  /** Launches the SAF open picker (`ACTION_OPEN_DOCUMENT`), replacing the slot. */
  fun documentLaunchOpen(initialUri: String?) {
    resetSlot(save = false)
    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
      addCategory(Intent.CATEGORY_OPENABLE)
      // Bare `*/*` is intentional: `.dwg` is usually reported as
      // `application/octet-stream`, and a MIME filter would grey those files out.
      type = "*/*"
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
      // Start in the last opened drawing's folder when the host remembered one.
      // The extra is ignored by a provider without folder support, never an error.
      initialDocumentUri(initialUri)?.let { putExtra(DocumentsContract.EXTRA_INITIAL_URI, it) }
    }
    Log.i(TAG, "document picker: launch open (ACTION_OPEN_DOCUMENT, */*, initial=$initialUri)")
    launch(intent)
  }

  /**
   * The picker's starting SAF document URI derived from the last opened document.
   *
   * Android opens the containing folder of an initial *document* URI. When the
   * document id is a path (`dir/name`), the parent document URI is used so the
   * picker lands in the folder; otherwise the document URI itself is the best
   * available hint (the system still shows its folder). A non-`content:` URI is
   * not a SAF document and yields null: no invented location.
   */
  private fun initialDocumentUri(raw: String?): Uri? {
    if (raw.isNullOrBlank()) return null
    val uri = try {
      Uri.parse(raw)
    } catch (_: Exception) {
      return null
    }
    if (uri.scheme?.lowercase() != "content") return null
    return try {
      val documentId = DocumentsContract.getDocumentId(uri)
      val parentId = documentId.substringBeforeLast('/', missingDelimiterValue = "")
      val authority = uri.authority
      if (parentId.isEmpty() || authority == null) {
        uri
      } else {
        DocumentsContract.buildDocumentUri(authority, parentId)
      }
    } catch (_: Exception) {
      // A provider whose id is not a document id: the document URI is still a
      // valid initial hint, so keep it rather than dropping the whole gesture.
      uri
    }
  }

  /** Launches the SAF create-document picker (`ACTION_CREATE_DOCUMENT`). */
  fun documentLaunchSave(defaultName: String) {
    resetSlot(save = true)
    val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
      addCategory(Intent.CATEGORY_OPENABLE)
      type = "application/octet-stream"
      putExtra(Intent.EXTRA_TITLE, defaultName)
      addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
    }
    Log.i(TAG, "document picker: launch save (ACTION_CREATE_DOCUMENT, title='$defaultName')")
    launch(intent)
  }

  private fun launch(intent: Intent) {
    val active = launcher
    if (active == null) {
      fail("document picker: no launcher registered (register() must run in onCreate)")
      return
    }
    // The launch itself is an activity operation: it must happen on the UI thread
    // even when the JNI call arrives from the native render/tick thread.
    activity.runOnUiThread {
      if (activity.isFinishing || activity.isDestroyed) {
        fail("document picker: activity is finishing; the picker was not shown")
        return@runOnUiThread
      }
      try {
        active.launch(intent)
      } catch (error: Exception) {
        fail("document picker: launch failed: ${error.message}")
      }
    }
  }

  // ---------------------------------------------------------------------------
  // Reads and writes
  // ---------------------------------------------------------------------------

  /**
   * Arms a read of `uri`: the slot becomes LOADING (with URI and display name)
   * immediately, and the bytes are read on a worker thread — never on the UI or
   * native tick thread.
   */
  fun documentReadUri(uriString: String) {
    val target = Uri.parse(uriString)
    val displayName = queryDisplayName(target)
    beginRead(target, uriString, displayName, source = "rust")
  }

  /**
   * An app-cache path the native side may fill with the bytes of one save.
   *
   * The file is created empty so Rust owns a writable target; it writes the
   * already-encoded bytes through native memory and passes the path back to
   * [documentWriteUriFromPath], which streams it into the provider. No document
   * byte ever crosses JNI as a `byte[]`, so a 149 MB save cannot repeat the
   * Java-heap OOM that the old open path hit.
   */
  fun documentStagingPath(): String {
    val staged = File.createTempFile("yacr-write-", ".bin", activity.cacheDir)
    Log.i(TAG, "document write: staging path=${staged.absolutePath}")
    return staged.absolutePath
  }

  /**
   * Truncating write of the file at `path` to `uri`, synchronously (the caller's
   * thread). Throws [IOException] on failure so the native side reports a real
   * error instead of an empty success.
   *
   * The bytes are already complete and `sync`ed by Rust, so the provider is only
   * opened after the whole payload exists locally. This is **not** an atomic
   * replace: SAF has no rename, and a provider failure mid-stream can still
   * truncate the target (see [documentWriteSiblingBackupFromPath]).
   */
  fun documentWriteUriFromPath(uriString: String, path: String) {
    val target = Uri.parse(uriString)
    val source = File(path)
    if (!source.isFile) {
      throw IOException("the staged write file does not exist: $path")
    }
    Log.i(TAG, "document write: start uri=$uriString bytes=${source.length()} staged=$path")
    try {
      val outputStream = activity.contentResolver.openOutputStream(target, "wt")
        ?: throw IOException("openOutputStream(..., \"wt\") returned null for $target")
      outputStream.use { stream ->
        FileInputStream(source).use { staged -> staged.copyTo(stream) }
        stream.flush()
      }
      Log.i(TAG, "document write: done uri=$uriString bytes=${source.length()}")
    } catch (error: IOException) {
      Log.e(TAG, "document write: failed uri=$uriString: ${error.message}")
      throw error
    } catch (error: Exception) {
      Log.e(TAG, "document write: failed uri=$uriString: ${error.message}")
      throw IOException("write failed for $uriString: ${error.message}", error)
    }
  }

  /**
   * One synchronous read of `uri` into an app-cache file on the caller's thread
   * (the native tick). Returns the path, or `null` when the document does not
   * exist. Every other failure throws (JNI reports it); this never answers with
   * an empty file that would read as "the document is empty".
   */
  fun documentReadUriSyncToPath(uriString: String): String? {
    val target = Uri.parse(uriString)
    return try {
      readToCache(target, 0L)
    } catch (missing: FileNotFoundException) {
      Log.i(TAG, "document read (sync): absent uri=$uriString")
      null
    } catch (error: Exception) {
      Log.e(TAG, "document read (sync): failed uri=$uriString: ${error.message}")
      throw IOException("sync read failed for $uriString: ${error.message}", error)
    }
  }

  /**
   * Create a sibling `<display name>.bak` document holding the file at `path`.
   *
   * Best effort: SAF does not guarantee a sibling create, and many providers
   * refuse it. Returns `false` (never throws) when the provider cannot do it, so
   * the native save path can say out loud that no previous copy was kept. This is
   * **not** an atomic replace; it is the only "keep the old bytes" mechanism SAF
   * offers.
   */
  fun documentWriteSiblingBackupFromPath(uriString: String, path: String): Boolean {
    val target = Uri.parse(uriString)
    val source = File(path)
    return try {
      if (!source.isFile) {
        Log.w(TAG, "document backup: staged file is missing: $path")
        return false
      }
      val parent = parentDocumentUri(target)
      if (parent == null) {
        Log.w(TAG, "document backup: no sibling location for $uriString")
        return false
      }
      val displayName = queryDisplayName(target)
      val created = DocumentsContract.createDocument(
        activity.contentResolver,
        parent,
        "application/octet-stream",
        "$displayName.bak",
      )
      if (created == null) {
        Log.w(TAG, "document backup: provider returned no document for $displayName.bak")
        return false
      }
      val output = activity.contentResolver.openOutputStream(created, "wt")
        ?: throw IOException("openOutputStream returned null for the backup document")
      output.use { stream ->
        FileInputStream(source).use { staged -> staged.copyTo(stream) }
        stream.flush()
      }
      Log.i(TAG, "document backup: wrote ${created} (${source.length()} bytes)")
      true
    } catch (error: Exception) {
      Log.w(TAG, "document backup: unavailable for $uriString: ${error.message}")
      false
    }
  }

  /**
   * The parent directory document URI of `target`, when its document id is a path
   * (`dir/name`) — the same derivation the open picker's initial-URI hint uses.
   * Providers with opaque ids have no derivable sibling location, so `null`.
   */
  private fun parentDocumentUri(target: Uri): Uri? {
    val authority = target.authority ?: return null
    return try {
      val documentId = DocumentsContract.getDocumentId(target)
      val parentId = documentId.substringBeforeLast('/', missingDelimiterValue = "")
      if (parentId.isEmpty()) null else DocumentsContract.buildDocumentUri(authority, parentId)
    } catch (_: Exception) {
      null
    }
  }

  /**
   * One atomic read of the interaction slot for the native host.
   *
   * @return `[state, uri, name, error, bytes]`, with `state` one of the `STATE_*`
   *   constants. Terminal states (OK/CANCELLED/FAILED) are **consumed**: the slot is
   *   reset to NONE before this returns, so the same result is never delivered twice
   *   (and an old success cannot answer a new request). LOADING/NONE are returned
   *   without consuming.
   */
  fun documentSnapshot(): Array<Any?> {
    synchronized(lock) {
      val current = slot
      if (isTerminal(current.state)) {
        slot = EMPTY
      }
      val snapshot: Array<Any?> =
        arrayOf(current.state, current.uri, current.name, current.error, current.bytes, current.path)
      return snapshot
    }
  }

  // ---------------------------------------------------------------------------
  // External "Open with" (VIEW intent). Works before the Rust session exists.
  // ---------------------------------------------------------------------------

  /**
   * An external "Open with" / VIEW intent on a `content:` or `file:` URI. It starts
   * the same async read a picker would; the slot simply waits for Rust to poll it,
   * which is what makes "open with" work before the CAD session has started.
   */
  fun handleIncomingIntent(intent: Intent?) {
    val data = intent?.data ?: return
    val scheme = data.scheme?.lowercase() ?: return
    if (scheme != "content" && scheme != "file") return
    val uriString = data.toString()
    val displayName = queryDisplayName(data)
    Log.i(TAG, "document intent: external open uri=$uriString name=$displayName")
    beginRead(data, uriString, displayName, source = "intent")
  }

  // ---------------------------------------------------------------------------
  // Picker result
  // ---------------------------------------------------------------------------

  private fun onPickerResult(resultCode: Int, data: Intent?) {
    // The caller is the activity result callback (UI thread). Claim this result's
    // generation and the purpose of the picker that produced it.
    val (gen, save) = beginInteraction()

    if (resultCode != Activity.RESULT_OK) {
      // Back button / dismissed picker: a distinct state, not a failure.
      if (publish(gen, Slot(STATE_CANCELLED, null, null, null, null, null))) {
        Log.i(TAG, "document picker: result cancelled (resultCode=$resultCode, save=$save)")
      } else {
        Log.i(TAG, "document picker: stale cancel discarded (resultCode=$resultCode)")
      }
      return
    }

    val picked = data?.data
    if (picked == null) {
      // RESULT_OK without a document is a real failure, not a cancellation.
      val message = "the picker returned RESULT_OK without a document URI"
      if (publish(gen, Slot(STATE_FAILED, null, null, message, null, null))) {
        Log.e(TAG, "document picker: $message (save=$save)")
      }
      return
    }

    val pickedString = picked.toString()
    val displayName = queryDisplayName(picked)

    if (save) {
      // Save only needs the destination; the bytes are written later through
      // `documentWriteUriFromPath` (Rust owns the exported bytes).
      if (publish(gen, Slot(STATE_OK, pickedString, displayName, null, null, null))) {
        Log.i(TAG, "document picker: result save uri=$pickedString name=$displayName")
      } else {
        Log.i(TAG, "document picker: stale save result discarded (uri=$pickedString)")
      }
      return
    }

    // Best effort: not every provider offers persistable grants, and the immediate
    // session grant is usable anyway. A failure here must not discard the pick.
    try {
      activity.contentResolver.takePersistableUriPermission(
        picked,
        data.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION,
      )
      Log.i(TAG, "document picker: persisted read permission for $pickedString")
    } catch (error: Exception) {
      Log.w(
        TAG,
        "document picker: persistable read grant unavailable for $pickedString: ${error.message}",
      )
    }

    if (!publish(gen, Slot(STATE_LOADING, pickedString, displayName, null, null, null))) {
      Log.i(TAG, "document picker: stale open result discarded (uri=$pickedString)")
      return
    }
    Log.i(TAG, "document picker: result open uri=$pickedString name=$displayName")
    readAsync(picked, pickedString, displayName, gen)
  }

  // ---------------------------------------------------------------------------
  // Slot plumbing (all field access under `lock`)
  // ---------------------------------------------------------------------------

  private fun resetSlot(save: Boolean) {
    synchronized(lock) {
      generation += 1
      pendingSave = save
      discardStaged(slot)
      slot = EMPTY
    }
  }

  /** Claims a fresh generation plus the purpose of the picker that returned. */
  private fun beginInteraction(): Pair<Long, Boolean> = synchronized(lock) {
    generation += 1
    generation to pendingSave
  }

  /** Sets the slot to LOADING for a new read and returns the generation it owns. */
  private fun armLoading(uriString: String, displayName: String): Long = synchronized(lock) {
    generation += 1
    discardStaged(slot)
    slot = Slot(STATE_LOADING, uriString, displayName, null, null, null)
    generation
  }

  /** Publishes `next` only if no newer interaction happened in the meantime. */
  private fun publish(gen: Long, next: Slot): Boolean {
    var applied = false
    synchronized(lock) {
      if (generation == gen) {
        discardStaged(slot)
        slot = next
        applied = true
      }
    }
    if (!applied) discardStaged(next)
    return applied
  }

  /**
   * Deletes a slot's staged cache file, if any. Never the file a caller is about
   * to consume: [documentSnapshot] clears the slot before returning the path, so
   * only Rust owns it afterwards.
   */
  private fun discardStaged(slot: Slot) {
    val path = slot.path ?: return
    if (!File(path).delete()) Log.w(TAG, "document read: could not delete staged $path")
  }

  private fun fail(message: String) {
    synchronized(lock) {
      generation += 1
      discardStaged(slot)
      slot = Slot(STATE_FAILED, null, null, message, null, null)
    }
    Log.e(TAG, message)
  }

  private fun isTerminal(state: Int): Boolean =
    state == STATE_OK || state == STATE_CANCELLED || state == STATE_FAILED

  // ---------------------------------------------------------------------------
  // Worker read
  // ---------------------------------------------------------------------------

  private fun beginRead(target: Uri, uriString: String, displayName: String, source: String) {
    val gen = armLoading(uriString, displayName)
    Log.i(TAG, "document read: start uri=$uriString name=$displayName source=$source")
    readAsync(target, uriString, displayName, gen)
  }

  private fun readAsync(target: Uri, uriString: String, displayName: String, gen: Long) {
    val worker = Thread {
      var loadedPath: String? = null
      var failure: String? = null
      try {
        loadedPath = readToCache(target, gen)
      } catch (error: Exception) {
        failure = error.message ?: error.javaClass.simpleName
      }
      val next = if (failure == null) {
        Slot(STATE_OK, uriString, displayName, null, null, loadedPath)
      } else {
        Slot(STATE_FAILED, uriString, displayName, "read failed for $uriString: $failure", null, null)
      }
      if (!publish(gen, next)) {
        // A newer picker/intent result won while this read was running: `publish`
        // already discarded the staged file (never overwrite newer state).
        Log.i(TAG, "document read: stale result discarded (uri=$uriString)")
      } else if (failure != null) {
        Log.e(TAG, "document read: failed uri=$uriString: $failure")
      } else {
        Log.i(TAG, "document read: done uri=$uriString staged=$loadedPath")
      }
    }
    worker.name = READ_WORKER_NAME
    worker.start()
  }

  /**
   * Streams the whole document into an app-private cache file; throws on any
   * failure (never returns a short read).
   *
   * The bytes must **not** be accumulated in the Java heap: the app's heap growth
   * limit is 256 MiB, and a real 149 MB `.skp` made `ByteArrayOutputStream` grow to
   * a 256 MiB allocation and abort with `OutOfMemoryError` before Rust ever saw
   * the file. Rust reads and deletes this file through native memory, which is not
   * bounded by the Java heap.
   */
  private fun readToCache(target: Uri, gen: Long): String {
    val input = activity.contentResolver.openInputStream(target)
      ?: throw IOException("openInputStream returned null for $target")
    val staged = File(activity.cacheDir, "yacr-open-$gen-${System.nanoTime()}.bin")
    try {
      FileOutputStream(staged).use { output ->
        input.use { stream ->
          val buffer = ByteArray(READ_BUFFER_BYTES)
          while (true) {
            val read = stream.read(buffer)
            if (read < 0) break
            output.write(buffer, 0, read)
          }
        }
        output.flush()
        output.fd.sync()
      }
      return staged.absolutePath
    } catch (error: Exception) {
      if (!staged.delete()) Log.w(TAG, "document read: could not delete ${staged.absolutePath}")
      throw error
    }
  }

  /**
   * `OpenableColumns.DISPLAY_NAME`, else the URI's last path segment (URL-decoded),
   * else the URI itself. Providers may refuse the query; that is not a failure of the
   * interaction, so it is logged and the fallback is used.
   */
  private fun queryDisplayName(target: Uri): String {
    try {
      activity.contentResolver.query(
        target,
        arrayOf(OpenableColumns.DISPLAY_NAME),
        null,
        null,
        null,
      )?.use { cursor ->
        if (cursor.moveToFirst()) {
          val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
          if (index >= 0) {
            val value: String? = cursor.getString(index)
            if (value != null && value.isNotEmpty()) return value
          }
        }
      }
    } catch (error: Exception) {
      Log.w(TAG, "document: display-name query failed for $target: ${error.message}")
    }
    val lastSegment = target.lastPathSegment
    if (!lastSegment.isNullOrEmpty()) {
      return try {
        Uri.decode(lastSegment)
      } catch (error: IllegalArgumentException) {
        Log.w(TAG, "document: undecodable path segment '$lastSegment': ${error.message}")
        lastSegment
      }
    }
    return target.toString()
  }
}
