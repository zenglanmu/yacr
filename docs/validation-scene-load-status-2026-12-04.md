# 场景绘制进度 `cad_status.sceneLoad` 与导航分页成本（2026-12-04）

**范围**：新增一个只读的 `cad_status.sceneLoad` 块，把渲染器真实的分页/门控/导航暂停状态投影给
所有载体；并用真实大模型量化“视角变化时只画第一页、静止后再补齐”这一既有设计在 3D 下的成本与
代价。

**证据边界**：性能数字来自 Linux + 真实 Quadro P620（Vulkan）上的**无头** `wgpu` 渲染路径
（`cad-cli-tools` 的临时手动测试），1280×720，单个真实 SKP 样本。它是渲染器成本测量，**不是**
窗口/合成器/像素/真实输入节奏/跨平台验收；没有 Windows/macOS/Android/Web 运行证据，也没有
真机 GPU 像素证据。

## 1. 行为与状态

既有设计（`docs/handoff-archive/2026-11.md` 的“渐进渲染闪烁：base/overlay 分离”与
`docs/validation-nav-settle-2026-11-07.md`）：

- 相机变化（pan/zoom/rotate）会让 base 从第 0 页渐进重绘；导航期间最多每帧画一页，静止
  120 ms 后暂停解除，250 ms 相机 settle 时把 pace scale 抬到上限快速补齐。
- 因此“加载过程中部分图元暂时不见”是**有意的交互取舍**：先保证输入响应，再用一帧/几帧把
  剩余页补上。

本轮新增的 wire 块（`CadStatus::scene_load`，Rust `CadSceneLoad`）：

```json
"sceneLoad": {
  "phase": "paused",
  "done": 1,
  "total": 40,
  "unit": "batches",
  "complete": false,
  "paused": true
}
```

- `phase`：`preparing`（CPU 表示未发布）/ `uploading`（base 或 overlay 上传中）/
  `paginating`（分页绘制中）/ `paused`（导航手势期间暂停，视图**有意不完整**）/
  `complete`（当前场景已完整呈现）。没有 renderer（无文档或 backend detached/failed）时为
  `null`。
- `done`/`total`：当前 progressive plan 已画/将画的 display batch 数（不是实体数），
  `total` 在 plan 未建立或不分页时为 `null`；UI 只在 `total` 已知时画确定百分比。
- 该块由 `cad-ui-core` 从 `HostCore.render` 的 `RenderSessionHandle::diagnostics()` **直接
  投影**，不经过每个载体单独覆盖，所以 `native-below`（Linux/Windows/macOS/Android）与
  `dom-canvas`（Web、X11/XWayland）共享同一契约；当前只有 Linux 头/窗口路径有运行证据，
  其余载体的运行结论仍是 NOT VERIFIED。
- UI：文档标签条（`DocTabs`）与紧凑顶栏（`MobileMenuButton`）在 `sceneLoad` 不完整时显示
  进度条/阶段；`StatusBar` 的状态词显示同一阶段；不完整 → 完成的一次性转换在标签条短暂显示
  “场景已加载”（1.5 s），不留下永久进度条。另有一次性“场景已加载”提示只对
  `preparing`/`uploading`/导航 `paused` 这类真实等待生效，普通编辑后的快速分页不会反复弹提示。
- **事件成本**：`same_status_ignoring_volatile` 把 `sceneLoad.done` 合并为当前 plan 的 10 个
  台阶再比较，phase/complete 变化永远算语义变化；因此一次 settle 最多产生约 10 个
  `status-changed`，而不是每画一页一个。载荷里仍是精确的 `done`。

## 2. 性能测量（真实 SKP）

样本：`/home/zenglanmu/下载/260831-南科大.skp`（90.7 MB，仓库外，不可再分发）。

Release、无头 Vulkan、Quadro P620、1280×720。测试用当前渲染器 API 复现生产手势语义：

1. `set_progressive_rendering(true)` 完成初始分页；
2. `set_navigation_lod(true)`，30 个相机步（每步缩放 0.97 + 小幅 pan），每步调用
   `render_3d_navigation(..., retain_progressive_page = true)`（即导航暂停下每步一页）；
3. `set_navigation_lod(false)` + `boost_pacing_scale()` 后循环 `render_3d` 直到
   `frame_pending() == false`（对应引擎在 250 ms settle 抬高 pace）；
4. 对照组：`set_progressive_rendering(false)`，同样 30 步每步整场景重绘。

场景规模（同一构建路径）：`batches=29,073`，scene cache `vertices=8,506,821`，
`triangle_count()=3,665,314`；整帧绘制计数（含边线 overlay）`triangles=7,988,026`、
`vertices=23,160,699`、`draw_calls=5,148`。

| 指标 | 整场景重绘（对照） | 现行设计：手势每步一页 + 暂停 |
|---|---:|---:|
| 每步 wall（mean） | **63.2 ms** | **32.7 ms** |
| 每步 CPU（p50） | 53.4 ms | 28.5 ms |
| 每步 GPU wait（p50） | 10.3 ms | 1.1 ms |
| 每步绘制三角形（p50） | 7,988,026（100%） | 799,529（**10.0%**） |
| 手势中已画 batch（mean） | 100% | **3.96%**（min 1.81%，max 22.27%） |
| 30 步总 wall | **1,896 ms** | **982 ms** |
| 手势后补齐 | 0 | **124 ms（4 页）** |
| 30 步 + 补齐总 wall | 1,896 ms | **1,106 ms（-42%）** |
| 补齐阶段最大单帧 CPU+wait | — | 38.6 ms |

补充实测：初始 progressive 补齐为 **4 页 / 160.6 ms**（最大单帧 CPU+wait 64.4 ms）；
本次 harness 的打开/构建/上传（含 34 张、约 569 MB mesh 纹理）分别为 6.1 s / 1.07 s /
7.8 s，属于首次加载成本，不是每步导航成本。

**解释**：

- 收益不是“少画几何”本身，而是手势期间每步的 draw/encode/GPU wait 被压到一页：p50 三角形
  只有整帧的 10%，wall 约减半。
- 相机变化后的 plan/cull 固定成本仍然存在（每步 CPU 仍有 ~28.5 ms，占对照的 ~54%），所以
  最差单帧（~58 ms CPU+wait）与对照的最差（~65 ms）差距远小于中位数。若继续优化导航帧，
  应优先看相机重启时的 plan/cull，而不是继续缩小页。
- 代价是手势期间只有约 4% 的 batch 在屏上，手势结束后还要 ~124 ms 补齐（本样本 4 页）。
  连续手势超过约 **4 步** 时总时间就低于“每步整场景重绘”；单步微调则总时间更高，但第一帧
  更早出现。
- 本 SKP 没有 text glyph 批次，`navigation_lod` 的文字隐藏收益在本样本中不可测；不能把
  这里的数字当作文字 LOD 的收益。

## 3. 验证（本轮实际运行）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-ui-core --lib scene_load --locked` | **6 passed**（phase/complete/串行化） |
| `cargo test -p cad-ui-core --lib session_builds_and_reports_the_demo_document --locked` | **1 passed**（无 renderer → `sceneLoad: null`） |
| `cargo test -p cad-ui-core --lib scene_load_progress_is_coalesced_but_phase_changes_are_semantic --locked` | **1 passed**（10 台阶合并；phase/complete 仍是语义变化） |
| `cargo test -p cad-engine --lib --locked` | **136 passed, 16 ignored** |
| `cargo test -p cad-cli-tools --release --lib nav_perf_skp --locked -- --ignored --nocapture` | **1 passed**（性能 harness，需 `YACR_PERF_SKP`） |
| `(cd apps/desktop-ui && npx tsc --noEmit)` | **0 errors** |
| `(cd apps/desktop-ui && node --test test/*.test.ts)` | **2094 passed, 0 failed** |
| `cargo check -p app-linux --all-targets --locked` | **0** |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **0**（既有 `settle_base64` dead_code warning） |
| `python3 scripts/check-i18n.py` | **OK**（4246 keys，两目录一致） |
| `cargo clippy -p cad-engine -p cad-ui-core -p cad-cli-tools --all-targets --locked -- -D warnings` | **通过** |
| `cargo fmt --all -- --check` | **通过** |

**既有失败（本轮顺手修复）**：`the_snapunit_grammar_is_the_documented_one_and_r...` 在 HEAD 上
失败，`ARGUMENT_SELECTORS` 比 golden 列表多一个 `MAKE2D`。本轮把 `MAKE2D` 补到 golden 列表
（`TOLERANCE` 之后、`REFSET` 之前）；修后 `cargo test -p cad-ui-core --lib --locked` →
**1033 passed, 1 ignored**。

**NOT RUN / 未验证**：

- 没有真实窗口/合成器截图或像素证据；性能 harness 不读回像素。
- 没有 Windows/macOS/Android/Web 的运行/设备证据；`sceneLoad` 在这些载体上只有编译/契约
  （Web 为 wasm 编译）层面，运行时 NOT VERIFIED。
- 没有测量 2D 手势、不同窗口尺寸、不同 GPU、其他模型；没有性能验收结论。
- 没有跑全 workspace 全量测试/全量门禁；未提交/推送。
