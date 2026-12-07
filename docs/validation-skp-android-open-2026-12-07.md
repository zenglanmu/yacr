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
