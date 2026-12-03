# SKP 大规模模型边段预算校准（2026-12-03）

触发：一个真实 SketchUp 模型 `260831-南科大.skp`（90,692,618 bytes，仓库外）在打开时被
`import.skp.limits_exceeded` 拒绝，detail 为 `2000003 edge segment(s) over the 2000000 segment
budget`。ADR-0049 D5 的 reader 默认段预算（2,000,000）只差 3 段就拒绝了一个正常模型，说明该
默认值相对真实模型偏紧。

本记录覆盖**共享导入层（`cad-app::host::HostController`，CLI 与所有宿主共用）**的读取、
设置/快照契约、一次真实 GPU 渲染，以及 Linux Wayland 宿主的冒烟。其它载体、像素/视觉/性能
验收、自定义预算值的端到端打开均为 **NOT RUN / NOT VERIFIED**。

## 改动

- `crates/cad-connector-skp/src/convert/max_depth.rs`：`DEFAULT_MAX_MESH_EDGES` **2,000,000 →
  8,000,000**。拒绝语义不变：超限仍是 `InvalidInput(import.skp.limits_exceeded)` 并给出真实计数，
  绝不截断；调用方的 `ImportLimits::max_mesh_edges = Some(n)` 仍然优先，且可以低于 reader 默认。
- 契约测试：`crates/cad-connector-skp/src/tests/edges/` 新增
  `the_default_edge_budget_admits_a_large_real_model_and_a_caller_budget_still_refuses`（默认预算
  容纳观测到的 2,525,302 段、`Some(2_000_000)` 仍按名拒绝、`DEFAULT_MAX_MESH_EDGES + 1` 仍拒绝）。
- ADR-0049 D5 增加同日修订说明。

## 可配置选项 `importMaxMeshEdges`

同一轮把 reader 默认值做成用户可调项（Options → Files 数值行）：

- 持久化叶子 `import.maxMeshEdges`（`ViewerConfig.import.max_mesh_edges`），默认 **8,000,000**，
  接受 **100,000..=100,000,000**，越界/错误形状按 `settings.invalid_value` 拒绝且不落盘；
  写入后对**下一次打开**生效（`HostController.import_limits` 由 `HostCore` 在打开漏斗安装，
  异步 worker 在任务开始时捕获该值）。
- `CadSettingKey::ImportMaxMeshEdges`（wire key `importMaxMeshEdges`）进入闭合设置表（第 36 个
  键）、`HOST_ALLOWED_PATHS_JSON`、`HostSettings`/`CadSettings` 快照与 React Options 行；
  两个 i18n 目录有 `options.field/help.importMaxMeshEdges` 与 `options.unit.segments`。
- 超限信息现在会点名该选项：
  `import.skp.limits_exceeded: ...; raise importMaxMeshEdges in Options > Files (config
  import.maxMeshEdges) for a larger model`。

契约测试：`cad-host::tests::settings_import`（默认值、启动偏好、范围、持久化叶子、控制器策略）、
`cad-ui-core` 设置往返、`cad-app` viewer_config、`cad-connector-skp` 的拒绝信息；前端
`options-import-budget.test.ts`（行形状、seed/diff/write、范围、目录文案）。

## 跑过的命令与结果（最终工作树）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-skp --locked` | **93 passed**（含新增预算契约测试） |
| `cargo build -p cad-cli-tools --locked` | 通过（dev profile，`optimized + debuginfo`） |
| `./target/debug/cad-cli-tools scan /home/zenglanmu/下载/260831-南科大.skp --locale zh-CN` | exit 0；29,073 entities；1,900,334 faces；2,525,302 stored segments（2,012,893 边界 + 512,409 游离 wire）；989 run / 29,046 placed；wall 8.97 s，max RSS 1,486,496 KiB |
| `./target/debug/cad-cli-tools render ... --view isometric --png … --gpu-budget-mb 0` | exit 0；vulkan / Quadro P620 / NVIDIA 580.178.04；1,999,651 triangles、664 draw calls；wall 20.37 s，max RSS 3,939,316 KiB；PNG 18,550 bytes |
| `cargo test -p cad-host --lib settings --locked` | **108 passed**（含 `settings_import` 默认/启动偏好/范围/持久化/控制器契约） |
| `cargo test -p cad-ui-core --lib settings --locked` | **30 passed**（`CadSettings` 快照往返） |
| `cargo test -p cad-app --lib viewer_config --locked` | **53 passed**（schema/校验/持久化） |
| `(cd apps/desktop-ui && npm test)` | 通过（`tsc --noEmit` + node 测试，含 `options-import-budget.test.ts`） |
| `git diff --check` | 通过 |

修改前同一条 `scan` 命令 exit 1，错误即上文 `import.skp.limits_exceeded`（2,000,003 段 / 2,000,000
预算），因此这次的通过不是放宽校验后的假成功。

真实文件读到的内容边界：`Completeness::Partial`（`import.skp.preview_geometry`），材质/标签/隐藏项
剔除计数见 `import.skp.document` 与 `import.skp.hidden_pruned`；这是显示网格 + 存储边，不是精确
B-Rep。

## Linux 宿主冒烟（同一 release 二进制）

`cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol` 通过后，
在 Wayland `native-below` 上用 `YACR_PROBE_CAD_LOG=1 YACR_PROBE_NO_MAXIMIZE=1 timeout --signal=INT
40 ./target/release/yacr --open …` 跑了两次（不是截图证据；窗口未采集）：

| 运行 | 结果 |
|---|---|
| 默认 GPU 预算（`view.gpuBudget.percent` 80%） | **导入成功**（不再有 `import.skp.limits_exceeded`）；随后 `gpu-memory-refused: used=4,068,154,900 cap=3,435,973,836`（4 GiB 卡的 80%），`cad present failed`，帧循环重复报错，模型无法正常呈现 |
| `YACR_GPU_BUDGET_MB=0`（显式取消上限，ADR-0026 的专家入口） | 无 refusal；渐进上传到 `prog=28,713/28,713`，最后一帧 `complete=true`（`tris=261,024`，culling 后）、`over_budget=false`，即文档可打开并呈现 |

结论：**导入预算修复在宿主路径上生效**；这台 4 GiB P620 上该模型的渲染仍会撞上应用 GPU 内存
预算（约 4.07 GB 估算 > 80% 上限 3.44 GB），这是硬件/策略边界，未在本轮改动。`YACR_GPU_BUDGET_MB=0`
只是运行期专家开关，不是产品默认。

## 明确 NOT RUN / NOT VERIFIED

- **自定义预算值的真实打开 NOT RUN**：没有在命令行/宿主用非默认 `importMaxMeshEdges` 打开这个
  文件；选项侧的启动偏好、控制器策略和 schema 范围有契约测试，但“改值后实际放行更大文件”的
  端到端运行没有证据。
- **像素/视觉验收 NOT VERIFIED**：窗口未截图；CLI 等轴测 PNG 只有 0.30% 非背景像素（模型是
  510 m × 96 m × 109 m 的狭长场地，取景未专门调整），只证明渲染完成，不是视觉正确性验收。
- **性能 NOT VERIFIED**：8.97 s / 20.37 s 与 RSS 数字来自 dev profile，不是性能结论；2,525,302 段
  以上的规模没有运行证据，8,000,000 仍是未实测的上界。
- **其它载体 NOT RUN**：Windows/macOS/Android/Web 以及 Linux X11 `dom-canvas` 未运行。
- 未运行全量 `cargo test --workspace`，也未运行全量门禁。
