# rvt 依赖升级 0.29.0 → 0.31.0 验证（2026-12-29，总第 309 轮）

状态标签：**Linux 主开发宿主有编译/契约测试证据；真实 RVT/RFA 样本、性能与其它载体运行时 NOT VERIFIED**。

## 1. 变更

- `Cargo.toml`：workspace 精确钉住 `rvt = { version = "=0.31.0", features = ["unstable-research"] }`
  （原 `=0.29.0`）；依赖注释补充 0.29/0.30/0.31 版本时间线。
- `Cargo.lock`：`rvt` 0.29.0 → **0.31.0**（checksum `a9763a70…`），上游新增依赖
  `cfb` **0.17.0**（checksum `e248faff…`，原为 `cfb 0.16.0`）；无其它 crate 版本变化。
- 无 `[patch.crates-io]`、无 `vendor/rvt`、无上游源码修改；**`crates/cad-connector-rvt` 源码零改动**
  （已用 API：`rvt::ifc::{run_export, ExportOptions, SourceCoverageStatus, model_to_glb}`、
  `rvt::research::views`、`rvt::part_atom`、`RevitFile::open_bytes`、`OpenLimits`、`streams::{PART_ATOM, PROJECT_INFORMATION}`、
  `rvt::Error::*` 在 0.31.0 全部保持兼容，编译与 51 项连接器测试通过）。
- 文档同步：`docs/rvt-patches.md`（顶部状态 + 新增 §1c 0.29→0.31 记录 + research 版本行）、
  `AGENTS.md`（铁律 1 与分层节版本 0.27.0→0.31.0）、`docs/compatibility.md`（当前版本提及 0.29.0→0.31.0）、
  `docs/adr/0121-bim-family-and-elements.md`（后续状态附录）。

## 2. 上游 0.30.0 / 0.31.0 变化（来自 rvt-rs 发布说明）

发布：<https://github.com/DrunkOnJava/rvt-rs/releases/tag/v0.30.0>（2026-12-23）、
<https://github.com/DrunkOnJava/rvt-rs/releases/tag/v0.31.0>（2026-12-23）；crates.io 最新版本为 0.31.0。

- **0.30.0**（导出更接近 Revit 自身）：材质/房间/楼层对更多元素与 Revit 导出一致；Revit 2023+ 带完整保存
  网格的梁按 Revit 切割结束；2024 文件中墙体让位于切它的柱；墙包含几乎全部幕墙洞口；2015–2023 保存文件
  从自身记录取类型/楼梯/楼层。新增导出：钢筋、MEP 空间、场地族与 toposolid、电缆桥架、柔性风管、管/风管
  附件、给排水设备、通信设备、保温、梁系统与桁架、轴网线、HVAC 分区、门的开启方向。
- **0.31.0**：Revit 2015–2022 保存文件也按保存图形绘制（此前仅 2023+），无法识别的形状不再一律盒体；
  多层墙各层在多数转角/接头处按 Revit 终止位置结束；多元素共享网格只写一次（上游 BIM4LCA 办公文件
  IFC 123→77 MB、GLB 69→35 MB）；新增 `rvt-ifc --nested-parts`、`--no-reinforcement`、`--site-lines`、
  `rvt-elements --all`（CLI 选项，本仓未使用）。
- 对本仓契约的预期影响：无破坏性 API 变化；仍**不写纹理**（无 `images`/`textures`/`TEXCOORD_0`），
  PBR 仍为按材质名的启发式，`ExportOptions.site` 仍默认关闭且连接器不启用。上游 0.30/0.31 的导出质量
  提升（钢筋/空间/场地/桁架等更多元素几何、旧版本保存图形）会随现有 GLB 通道自动进入导入结果，但
  **未在真实 RVT 样本上验证**（见 §4）。

## 3. 验证记录（2026-12-29，Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo check -p cad-connector-rvt --all-targets --offline --locked` | exit 0 |
| `cargo test -p cad-connector-rvt --offline --locked` | 51 passed，0 failed（lib；含合成 CFB/PartAtom/GLB 语义夹具） |
| `cargo test -p cad-app --lib --offline --locked` | 5832 passed，0 failed，3 ignored |
| `cargo check --workspace --lib --offline --locked` | exit 0（含 cad-app/cad-host/cad-desktop-shell/app-linux/app-web 等） |
| `cargo check -p cad-connector-rvt --target wasm32-unknown-unknown --offline --locked` | exit 0 |
| `cargo check -p app-web --target wasm32-unknown-unknown --no-default-features --features viewer --offline --locked` | exit 0 |
| `cargo clippy -p cad-connector-rvt --lib --offline --locked -- -D warnings -A clippy::module-inception` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `python3 scripts/check-architecture.py` | OK（42 packages；rvt 版本台账与 `Cargo.toml` 精确钉住匹配） |
| `python3 scripts/check-i18n.py` / `check-file-size.py` | OK（11285 keys；8638 文件 ≤500 行） |

- **离线解析说明**：本会话对 crates.io 的下载端点很慢/阻塞（`cargo update` 在 sparse 索引/下载处长时间等待）；
  主控从官方镜像 URL 取回 `rvt-0.31.0.crate` 与 `cfb-0.17.0.crate` 并核对 index checksum 后放入本机 cargo
  cache，再用 `cargo update -p rvt --precise 0.31.0 --offline` 更新 `Cargo.lock`。锁文件内容与 crates.io
  index（`a9763a70…` / `e248faff…`）一致；后续 CI 正常联网可复现。
- clippy 说明同前轮：不加 `-A clippy::module-inception` 时既有依赖 crate 的同名模块 lint 在 `-D warnings`
  下失败，与本轮无关。

## 4. 未运行 / NOT VERIFIED

- **真实 `.rvt`/`.rte`/`.rfa`/`.rft` 导入**：仓库不含可提交的真实样本；本轮未用本地真实样本跑 0.31.0 导入
  （上游 0.30/0.31 的导出质量/一致性数字是上游对公开模型的度量，不是本仓验收）。真实样本的实体数/网格/
  语义/诊断与 0.29.0 的差异 **NOT VERIFIED**。
- 性能/内存：上游称 0.30 导出时间 −2~21%、内存 +4~36%，0.31 对 2015–2022 文件时间 ×1.2~1.6、内存 +≤15%；
  本仓未测（**NOT RUN**）。
- `cargo test --workspace --locked -- --test-threads=1` 全量：**NOT RUN**（仅改动范围与 wasm 检查）。
- Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**（本轮只做 workspace lib check 与两个 wasm
  target check）。
- `rvt` 0.30/0.31 新增 CLI 能力（`--nested-parts`/`--no-reinforcement`/`--site-lines`/`rvt-elements --all`）
  与 research 新字段（若上游新增）未接线——本仓只使用既有 API；如需消费另立 seam + 契约测试。
