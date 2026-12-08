# SKP 大模型打开：耗时/内存排查与 Android 后台导入（2026-12-07）

触发：真实样本 `fixtures/unpublic/工装-现代办公.skp`（149,164,641 bytes，SketchUp `{8.0.1}`
stream 容器，本地未提交）在桌面打开卡顿；维护者在 Android 真机上打开时崩溃。

本轮只覆盖**开发机（Linux x86_64，dev profile）的导入/表示/渲染测量**与**共享层代码改动**。
Android 设备运行、Vulkan、内存上限、像素与性能一律 **NOT RUN / NOT VERIFIED**；崩溃类别
（OOM / LMK / ANR / Vulkan device loss / panic）**尚未由设备 logcat 确认**。

## 1. 测量（改动后最终工作树）

命令与结果（`target/debug/cad-cli-tools`，仓库 `dev` profile = `opt-level=1 + debuginfo`；
不是 release，也不是性能验收）：

| 命令 | 结果 |
|---|---|
| `cad-cli-tools scan <skp> --locale zh-CN` | exit 0；**3,960 entities**；1,599,684 emitted faces；2,830,114 edge records（512,082 stored；497,399 face boundary + 14,683 wire）；wall **8.54 s**，max RSS **1,059,460 KiB** |
| `cad-cli-tools build-representation <skp>` | exit 0；3,960 primitives（3,665 mesh + 295 lines）；**6,458,695 vertices**；wall **9.49 s**，max RSS **1,064,708 KiB** |
| `cad-cli-tools render <skp> --view isometric --width 1200 --height 900 --png … --gpu-budget-percent 80 --gpu-memory-detail` | exit 0；frame **5,716,438 triangles / 15,896,383 vertices / 656 draw calls**；GPU 自记账 **982,214,820 B**（buffer 595,826,084 + texture 386,388,736）；135 张 mesh 纹理（编码 24,124,223 B，上传/ mip 链 369,108,732 B）；wall **19.02 s**，max RSS **2,409,728 KiB** |

一次性的插桩运行（未提交）把导入拆成：`Model::parse` **3.5 s / 517 MiB RSS**，
`read_scene` **4.1 s / 1,021 MiB RSS**，导入总计 **8.4 s / 1,029 MiB**。改动后同一插桩为
**8.06 s / 1,022 MiB**。字段抽样：750 geometry runs（749 个定义 + 1 个根 run）、3,642
placements、2,229,154 triangles、512,082 stored edge segments。

同一改动前的 `scan` 为 **8.97 s / 1,063,732 KiB**；差异只说明本轮两个导入侧优化有效，
不是性能结论。

## 2. 根因判断（按证据强度）

1. **Android 导入原先同步跑在 owner tick 上**：`apps/app-android/src-tauri/src/policy.rs`
   的 `IMPORT_WORKER = false`，`deliver_open` 在 tick 内直接调用 `open_bytes_with_xref`。
   该文件在开发机导入就要 8.5 s；真机 CPU 更慢时整段时间没有帧、没有真实进度，也无法
   取消（AGENTS.md 铁律 10）。这直接解释“卡顿/像卡死”，并可能触发系统级无响应处理。
2. **内存规模远高于普通图纸**：开发机导入峰值 **~1.02 GiB**，完整表示 + GPU 驻留
   **~2.4 GiB RSS**（GPU 自记账 ~0.98 GiB）。模型本身 149 MB，但 1.6 M 面按面展开成
   5.4 M 顶点；纹理解码后约 264 MiB、GPU mip 链约 386 MiB。Android 与 CPU 共享内存，
   这是最可能的崩溃类别（native allocation abort / LMK / Vulkan OOM/device loss）。
3. **没有设备内存预算或预检**：共享 `ImportLimits` 只有 `max_file_bytes = 512 MiB`
   与实体/边段预算，没有 RSS 上界；GPU 预算按适配器上报的 device-local heap 百分比，
   Android 上报的是共享系统内存，默认 80% 不会阻止 2.4 GiB 的 RSS。因此崩溃前没有
   具名拒绝。

**未确认**：上述第 2 条仍是推断。必须用设备 logcat 区分
`FATAL EXCEPTION` / `signal 6`（Rust allocator abort）、`lowmemorykiller`、`ANR in …`、
`VK_ERROR_OUT_OF_*` / `device lost`。没有 logcat 不能把崩溃写成“已定位并修复”。

## 3. 本轮改动

- `apps/app-android/src-tauri/src/policy.rs`：`IMPORT_WORKER` **false → true**。导入走共享
  `cad-app::ImportJob` 后台线程（可取消、真实进度、`TaskStamp` 旧结果丢弃），owner tick
  继续呈现。策略测试同步改为断言 `true`。
- `crates/cad-connector-skp/src/edges/vertex_pair.rs` / `convert/place_run.rs`：新增
  `extend_face_ring_pairs`，把每面一次的 `BTreeSet` 分配改为向已有集合插入。该文件
  1.6 M 面，旧路径每面分配一个临时 `BTreeSet`。
- `crates/cad-connector-skp/src/lib/lib_preview_body_reason.rs`：场景走完后、实体插入前
  显式 `drop(model)`，不再把解析树跨数据库/报告阶段持有；仅保留后续诊断需要的 version
  字符串。峰值仍由 `read_scene`（model + scene）决定，因此这不是峰值下降；它缩短了高
  驻留时间，给 Android LMK 留出空间。

## 4. 跑过的命令与门禁

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-skp --locked` | **93 passed** |
| `cargo test -p app-android --locked` | **77 passed** |
| `cargo clippy -p cad-connector-skp --all-targets --locked -- -D warnings` | 通过 |
| `cargo clippy -p app-android --all-targets --locked -- -D warnings` | 通过 |
| `cargo fmt --all -- --check` | 通过 |

未运行：Android 设备/模拟器构建与运行、`aarch64-linux-android` 编译、全量 workspace 测试、
全量门禁、真机像素/性能。

## 5. 后续（未做）

- 设备 `adb logcat` 取证（见交接口头说明）；没有它不能确认崩溃类别。
- 若确认是内存：给 Android 设置显式的渲染/纹理预算（而不是适配器百分比），或在导入后
  按设备内存拒绝表示构建；任何降级都必须有稳定码与真实计数（ADR-0114 D2）。
- 若确认是 ANR/卡顿：本轮后台 worker 已消除 tick 阻塞；还需测量真机导入耗时和进度刷新。
- CPU 峰值仍 ~1 GiB：进一步的可行方向是压缩 `Mesh.face_sources`（当前每三角形一个
  `SubElementId`/String，约 100 MiB 量级）或按 run 流式释放 `skpwright::Model`，两者都会
  触及共享契约，需单独 ADR/验证。

## 6. 2026-12-08 实机复现与修复：Java 堆 OOM，不是 Rust 导入

设备：OnePlus `PJZ110`，Android 16 / arm64-v8a，Adreno 830；`adb devices` 在线。用当前
`0.1.22` debug APK（`WITH_FONTS=0 bash scripts/build-android.sh --debug --target aarch64`，
因构建机访问 `cdn.jsdelivr.net` 失败，字体用仓库内离线包）覆盖安装。打开方式：把
`工装-现代办公.skp` 放入 Download，取 MediaStore URI
`content://media/external/file/1000029324`，用显式 `VIEW` intent 交给应用（等价“打开方式”）。

### 6.1 复现（修复前）

`adb logcat -b crash`：

```text
FATAL EXCEPTION: yacr-document-read
Process: io.github.zenglanmu.yacr, PID: 22613
java.lang.OutOfMemoryError: Failed to allocate a 268435472 byte allocation with
  25165824 free bytes and 123MB until OOM, target footprint 163771904,
  growth limit 268435456
  at java.util.Arrays.copyOf(Arrays.java:3785)
  at java.io.ByteArrayOutputStream.grow(ByteArrayOutputStream.java:121)
  at java.io.ByteArrayOutputStream.write(ByteArrayOutputStream.java:157)
  at io.github.zenglanmu.yacr.DocumentPicker.f(...)
  at io.github.zenglanmu.yacr.a.run(...)
```

`dumpsys activity exit-info`：`reason=4 (APP CRASH(EXCEPTION))`。崩溃发生在
`yacr-document-read` 线程，早于 Rust 连接器：Kotlin 的 `DocumentPicker.readBytes` 用
`ByteArrayOutputStream` 把整个 149 MB 文件读进 Java 堆；增长到下一个 256 MiB 分配时，
应用 256 MiB 的 Java heap growth limit 直接抛 `OutOfMemoryError`。Rust 侧的 8 s 导入、
1 GiB 峰值和 Android worker 都没有机会执行。此前“第 2 条内存推断”因此**更正为明确的
Java 读路径 OOM**；Rust 导入内存规模仍是后续风险，但不是本次崩溃点。

### 6.2 修复

- `DocumentPicker.readToCache`：`ContentResolver.openInputStream` 的 64 KiB 分块直接写入
  `cacheDir/yacr-open-<gen>-<nano>.bin`，`fd.sync()` 后返回路径；不再在 Java 堆累积
  `ByteArrayOutputStream`。临时文件在 `resetSlot`/`armLoading`/`publish`/`fail`/陈旧结果
  路径删除；Rust 消费后也删除。
- `documentSnapshot` 增加第 6 项 `stagedPath`：open = `bytes`（小文件旧形状）或
  `stagedPath`（大文件），save target 两者都为 null。
- `saf.rs::read_snapshot`：读到 `stagedPath` 时用 `std::fs::read` 在**native** 堆读取并
  删除文件，再按原 `SafState::Opened { bytes }` 交给共享打开漏斗；读失败是显式
  `SafState::Failed`，不伪造空文档。

### 6.3 修复后实机证据

同一 debug APK、同一 MediaStore URI、同一文件：

- 应用进程持续存活 3 分钟（`pidof` 每 5 s 采样；`dumpsys meminfo` 稳定
  `TOTAL PSS ≈ 1.30 GB / TOTAL RSS ≈ 1.48 GB`，`Native Heap ≈ 1.02 GB`，
  `Java Heap` 约 20–26 MB）；`logcat -b crash` 为空。
- 截图 `yacr-opened.png` 显示模型正常绘制（办公平面、桌椅、材质），不是空白或错误页。
- 这是**真机 Adreno 830 的打开/呈现证据**；不是像素、性能、长期稳定性或保存验收。

### 6.4 保存路径同源改造（设备 NOT RUN）

- 同一轮把保存/冲突检查也改为 path-based：`documentStagingPath()` 给出 app-cache 文件，
  Rust 用 `std::fs::write` 暂存已编码字节；`documentWriteUriFromPath` /
  `documentWriteSiblingBackupFromPath` 由 Kotlin 流式写入 provider；
  `documentReadUriSyncToPath` 由 Kotlin 写缓存、Rust 用 native 堆读取并删除。全程不再以
  `byte[]` 跨 JNI，149 MB 级保存不再走 256 MiB Java 堆。
- 设备侧**保存/覆盖/`.bak`** 本轮 **NOT RUN**；只有 `cargo check -p app-android
  --target aarch64-linux-android`、Gradle `:app:compileUniversalDebugKotlin` 与
  `scripts/test-android-host.py` 编译/契约证据。
- 旋转/前后台、连续导航、像素与性能：**NOT RUN**。
- 本轮设备测试用 MediaStore + 显式 VIEW intent，未重新走 SAF DocumentsUI 的文件选择器；
  SAF picker 交互本身仍是历史证据。
