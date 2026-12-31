# AGENTS.md

Rust CAD 系统，**开发中，无可交付产品**。需求唯一权威是
`CAD_IMPLEMENTATION_SPEC.md`（v2.0）；逐轮交接记录在 `docs/handoff-archive/`，当前能力与证据边界见
本文件平台表、`docs/compatibility.md`、`docs/validation*.md`；桌面 UI 决策见
`docs/adr/0010-react-linux-host.md`，合成方向见 ADR 0023/0024，Android 载体见
ADR 0027。

> 当前形态：**一棵 React 树，多种载体**。`apps/desktop-ui` 是唯一 React UI 包，Tauri 薄壳在
> `cad-desktop-shell`。
>
> - **`native-below`（native 会话持有 `cad-db`）**：Linux 原生 Wayland 与 X11/XWayland
>   （`apps/app-linux`，`yacr`；X11 用 app-owned managed 顶层 CAD 窗口在透明 GTK/WebView 之下）、
>   Windows（`yacr-windows`）、macOS（`yacr-macos`）、Android（`apps/app-android`）、
>   iOS（`apps/app-ios`）。透明 WebView 在上，原生 CAD surface 在下。
> - **`dom-canvas`（Web wasm 只读查看器；wasm 会话持有查看用 `cad-db`）**：Web（`apps/app-web`，
>   `viewer` feature；解码 `.ymodel`/DWG/DXF、导航、选择与属性查看，不编入桌面命令路由器/编辑栈）。CAD 画在 DOM `<canvas>`。
>   Linux 桌面 X11/XWayland 于 2026-12-15 由 ADR-0120 改回 `native-below`（历史 `dom-canvas`
>   记录见 ADR-0024）。
>
> **大量“已通过”只是合成测试或有界环境证据**（模拟器、软件 GPU、无头浏览器），不是产品验收。
>
> 这些证据边界**写在仓库内部文档**：`docs/compatibility.md`、
> `docs/validation*.md` 与下方平台表。不要复制进 UI 文案、`apps/landing/`、`docs/release-notes/`、
> GitHub Release 或 README 的每个段落；用户可见面只保留必要的状态标签，或一句指向内部文档。

## 铁律（违反即返工）

1. 默认不改依赖源码、不加 Cargo patch。确需补丁时**只允许 `acadrust` 与 `rvt`**，必须固定
   版本/revision 或仓库内固定路径，并分别在 `docs/acadrust-patches.md`（ADR-0031）/
   `docs/rvt-patches.md`（ADR-0035）登记；`check-architecture.py` 强制这两份台账。其它任何
   patch 表/键仍拒绝。当前状态：上游 `acadrust` 0.7.0 **未修改**（实验性 DWG 导出用上游
   `DwgWriter`）；`rvt` **0.31.0 未修改**（crates.io 精确固定，启用 `unstable-research`
   以暴露 `rvt::research`；`vendor/rvt` 与透明度补丁已于 2026-12-03 移除，见 ADR-0035
   与 `docs/rvt-patches.md` 的关闭记录）。
2. 未支持/未验证能力必须显式建模（`Unsupported`/`Partial`/诊断/`pending(...)`）；占位与假数据
   不计完成，**禁止**把失败改成空成功。
3. 业务层只操作数据库/命令/事务；GPU 提交封装在渲染器内。`cad-db` 是唯一权威，UI 与渲染均为派生。
4. 增量更新：ChangeSet → 依赖失效 → 显示表示重建，不重解析底图。
5. 每项改动同步补契约测试与文档。
6. 证据诚实：未运行就写 NOT RUN；合成测试、模拟器、软件渲染、无头浏览器结论不得推广为真机/
   真实 GPU/vendor/golden/性能结论；历史宿主的证据不得冒充 React 宿主结论。**边界统一写在
   内部文档**（`docs/compatibility.md`/`docs/validation*.md` 与本文件平台表），
   不复制到 UI 文案、`apps/landing/`、`docs/release-notes/` 或 GitHub Release。
7. 不覆盖/删除陌生变更（并发实现常见）；先读源码与最新构建证据。
8. **载体权威不可混淆**：`dom-canvas`（Web 浏览器只读查看器；X11/XWayland 曾于 2026-10-24..2026-12-15 使用，
   现已由 ADR-0120 改回 `native-below`）只有 wasm 侧查看会话持有查看用 `cad-db`，且不提供编辑/保存；
   `native-below`（Wayland、X11/XWayland、Windows、macOS、Android、iOS）只有 native 会话持有。另一侧**不得**实例化
   第二份文档状态，也不得把显示表示当数据源。能力缺失必须显式拒绝
   （`yacr: unsupported-runtime: webgl2` + 退出码 6；浏览器侧是命名拒绝），**禁止**空白 canvas
   或静默回退。
9. **跨载体的能力按所有宿主建模**（天正/vendor 插件与任何用户可见通道都适用）：先在共享层
   （`cad-ui-core`/`cad-desktop-shell`/前端 adapter）定义一份载体无关的契约与测试，再按
   `surfaceMode`/`documentOwner` 接线；**不得**把 Linux（或任一单一宿主）的实现当成通用实现。
   某一载体暂时不能支持时必须显式拒绝（稳定的 `unsupported-runtime: ...` / `vendor.*` 原因），
   不得静默成功。当前只在 Linux 环境做运行/契约验证；Windows/macOS/Android/Web 的结论只能写
   “仅编译 / 仅契约 / NOT VERIFIED”，不得写成已验收；这些结论记在内部文档与下方平台表，
   UI/发行说明只保留状态标签。
10. **长耗时任务必须有进度设计**：预期可能达到秒级、或耗时随模型/文件规模无界增长的命令、
    导入、导出、布尔、投影、重建等，不得在 owner tick 或 UI 线程同步执行。`native-below`
    放后台 worker（可取消，完成后按 `SceneIdentity`/stamp 复核再提交）；`dom-canvas` 没有
    OS 线程时，内联例外必须显式建模并写清阻塞与预算边界，**不得**伪装成有进度（Web 只读查看器
    只做导入/显示/导航，不提供编辑、导出或网格布尔等长任务路径）。运行时用
    additive `cad_status.*Progress`（稳定的 `phase` + 真实 `done/total`；未知/未测量时
    indeterminate）暴露进度，终态必须有 success/failed/stale/cancelled 状态；UI 同时显示
    实时进度和完成提示。新增路径必须覆盖“命令先返回、进度存在、终态提交/丢弃”的契约测试，
    避免操作系统把无响应窗口提示或杀死。

## 分层与边界（`scripts/check-architecture.py` 强制）

唯一依赖：`cad-render-wgpu` → wgpu；`cad-connector-acadrust` → acadrust（0.7.0，当前未修改；如需补丁
只允许 acadrust 且必须在 `docs/acadrust-patches.md` 登记，见 ADR-0031）；
`cad-connector-rvt` → rvt（0.31.0，**未修改**；`unstable-research` 只暴露 research 目录，
不改变导入路径，见 ADR-0035 与 `docs/rvt-patches.md` 的关闭记录）。
架构规则：`cad-desktop-shell` 是唯一允许依赖 `tauri` 的共享层（脚本强制的是 iced 全局禁用
与逐 crate 的 ban 列表，不正向断言 tauri 唯一性——不要因此绕过该规则）。平台类型
（`web-sys`/`android-activity`/`jni`/`ndk`）不得进入 `cad-*`；根 `[patch.crates-io]`（当前
不存在）只允许 `acadrust`/`rvt` 两个键，且各自必须在对应台账登记并通过门禁（ADR-0031/
ADR-0035），其它 patch 一律拒绝。没有通用 vendoring 区域。

```
cad-domain → cad-db/dependencies/history → geometry/kernel-adapter/representation
→ spatial/scene/render-wgpu → proxy/connector-acadrust/resources → measure/query/app
→ engine/platform/diagnostics/cli-tools → cad-host → cad-ui-core
→ cad-desktop-shell + apps/desktop-ui（React）→ apps/app-{linux,windows,macos,android,web}
```

- `cad-host` 不依赖任何 UI 工具包；平台 I/O 只存在于 `apps/app-*`（`cad-platform` 契约）。
- `cad-ui-core` 框架/GPU 无关（wire protocol、layout、`CadSession`、`ShellState`、popup、i18n）。
- `cad-app` 不依赖 `cad-engine`；`cad-engine` 不依赖 UI/宿主。
- `apps/desktop-ui` 是**唯一** React UI 包（非 Cargo 成员），Linux/Windows/macOS/Android 宿主共用；
  前三个的 `tauri.conf.json` 指向 `../desktop-ui/dist`，Android 指向 `../dist`。Web 用
  `scripts/build-web-ui.sh` 产出独立的 `apps/app-web/dist-ui`。
- `apps/app-web` 的 wasm 会话是真实实现；它的 **native host target** 是显式 NOT IMPLEMENTED
  空壳，不要为它补第二套 native 代码路径。

## 构建与门禁

工具链 **1.99.1**（`rust-toolchain.toml`），`Cargo.lock` 必须 `--locked`；`cargo` 不在 PATH 时
加 `$HOME/.cargo/bin`。

`plugins/tch` 是天正插件（`tangent-ts`，<https://github.com/zenglanmu/tangent-ts>）的 **git
submodule**；`plugins/ai-agent` 是 AI Agent UI 插件（`yacr-ai-agent`，
<https://github.com/zenglanmu/yacr-ai-agent>）的 **git submodule**；克隆后必须
`git submodule update --init --recursive`，否则前端构建会因插件源码/`plugins/tch.js`/
`plugins/ai-agent.js` 缺失而显式失败。插件 bundle 会进入所有载体产物（桌面 `dist`、Web
`dist-ui`、Android `dist`、Flatpak/zip/tar.gz/APK）。每个插件目录声明 `plugin.json`；
`scripts/sync-bundled-plugins.py` 生成 `crates/cad-ui-core/src/session/plugins/bundled.json`
（`npm run build:plugins` 自动运行，生成文件须提交；`apps/desktop-ui/test/bundled-plugins.test.ts`
固定 manifest 与 `plugins/*/plugin.json` 一致），插件管理列表/保留 id/默认解码器均从该 manifest 派生。

**日常只验证自己的改动范围**（改动 crate 的编译、自己的契约测试、自己文件的 fmt/clippy）。
全量门禁与全量测试只在用户明确要求或发版/发布验收前运行；未运行必须写 **NOT RUN**（写进本轮
`docs/validation*.md` 或本轮验证记录，不是 UI 或发行说明）。

```bash
# 单 crate / 单测试（GPU/CLI 用例串行）
cargo test -p <crate> <test-name> --locked
cargo check -p app-linux --all-targets --locked
cargo test -p cad-render-wgpu --test wgsl_validation --locked   # 离线 WGSL，无需 GPU

# Web：host target 契约测试 + wasm-only 代码编译，两者不可互相替代
cargo test -p app-web --locked
cargo test -p app-web --no-default-features --features viewer --locked   # browser read-only viewer
cargo check -p app-web --target wasm32-unknown-unknown --locked
cargo check -p app-web --target wasm32-unknown-unknown --no-default-features --features viewer --locked

# 前端：npm test = tsc --noEmit + node --test test/*.test.ts
(cd apps/desktop-ui && npm ci && npm test && npm run build)
(cd apps/desktop-ui && node --test test/foo.test.ts)            # 单个前端测试

# 载体 bundle（各自产出，互不覆盖）
bash scripts/build-web-ui.sh        # -> apps/app-web/dist-ui
bash scripts/build-android-ui.sh    # -> apps/app-android/dist

# 全量测试（GPU/CLI 用例串行）
cargo test --workspace --locked -- --test-threads=1

# 全量门禁（CI core-quality + i18n-contracts 同款）
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-architecture.py
python3 scripts/check-tauri-capabilities.py    # Tauri v2 core-plugin ACL 能力文件
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py                 # 代码文件 ≤1000 行（单 enum/struct 等不可拆文件用文件头 `file-size-exempt` 注释并说明理由）
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py  # 禁止 part<数字> 拆分名
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
cargo check --workspace --all-targets --locked
cargo check --workspace --lib --target wasm32-unknown-unknown --locked
```

CI 分层：`.github/workflows/core.yml`（core-quality/linux-host-smoke/wasm-check/i18n-contracts/
android-check）、`.github/workflows/ios.yml`（ios-ui + ios-unsigned，未签名 IPA artifact）与 `.github/workflows/build.yml`（linux-app/windows-check/macos-check/
shader-validation/web-build/web-smoke/web-deploy + 5 个 event-gated release job）。`linux-host-smoke`
在 Weston headless + 软件 Vulkan 下跑真实 `native-below` 宿主，日志 gate 拒绝 present 拒绝/纹理与
表面尺寸不一致/零帧（**仅呈现/几何证据**，不是 GPU/像素/性能验收）。`check-workflows.py` 及其
`scripts/test-*.py` 契约（linux/web-deploy/package/fetch-fonts/android-host/macos-host/
ui-migration-guards/host-smoke-check）也是门禁的一部分，清单以 workflow 与实际脚本为准。

**顺序陷阱**：`npm run build` 必须在 Rust 宿主编译之前，`tauri::generate_context!` 内嵌
`apps/desktop-ui/dist`；Android 的 `cargo check -p app-android --target aarch64-linux-android`
同理要先跑 `bash scripts/build-android-ui.sh`。门禁命令**不得**用 `| tail -1` 之类管道吞退出码
（用 `set -o pipefail` 或 `${PIPESTATUS[0]}`）。

## 读图与视觉证据（AI 会话必读）

- 看截图、渲染图、PDF、设计稿时**优先用模型自带的多模态能力**：直接 `read` 图片/PDF 文件观察。
  需要把大图或多图从主上下文隔离时交给 `@observer`。
- **不要**默认写 Python/Shell 把图像转 ASCII/ANSI、逐像素打印或降采样成文本再“猜图”。只有模型
  没有视觉能力、需要精确像素/颜色断言，或要生成 evidence 文件时才写脚本；脚本输出的数字**不能
  代替实际看图**。
- 看图前先确认渲染来源：真实 GPU / SwiftShader / lavapipe / Wine / 模拟器 / 无头浏览器。软件渲染
  与模拟器截图只能作布局/DOM 证据，不得写成 GPU、真机、像素或性能结论。

## 运行与证据

- Linux 主开发宿主（Wayland 支持最完整）：`bash scripts/run-react-linux.sh --open <dwg>`（不强制 `GDK_BACKEND`）。
  直跑先构建前端，再
  `cargo run --release --locked -p app-linux --bin yacr --features tauri/custom-protocol -- --open <dwg>`。
- 后端在 GTK 启动前由 `apps/app-linux/src/backend.rs` 决议，**无静默回退**：Wayland =
  `native-below`（app-owned `wl_subsurface`）；X11/XWayland = `native-below`（app-owned managed
  无装饰顶层 CAD 窗口，紧邻排在透明 GTK/WebView 顶层之下）。退出码 4 是历史 X11 拒绝，**不再产生**。
- Android 宿主：`bash scripts/build-android.sh --release --target aarch64`（需要 `ANDROID_HOME`、
  `NDK_HOME`、JDK 17）；UI bundle 由 `build-android-ui.sh` 生成。APK 成功只是打包 artifact。
- 一键证据：`bash scripts/collect-evidence.sh`（Wayland/X11 用同 UID Mutter ScreenCast 抓合成帧）。
  `--probe` 是假打开，**不得**当作视觉/像素证据；证据运行必须显式前台目标窗口并每轮用新目录。
- 桌面窗口默认**最大化但保留标题栏**（不是全屏/kiosk）；`YACR_PROBE_NO_MAXIMIZE` 仅用于证据运行。
- **无 `--open` 启动时不自动建空白图**：所有生产载体以 `StartDocument::Empty` 进入无文档状态，显示欢迎页（`StartPanel`）；`NEW` 才创建空白图，`--open` 直接打开。欢迎页列出最近文件与**恢复快照**（点击只发 key，宿主自己解析路径；UI 不接触文件路径）。
- Web 本地验收（手工，未接线 CI）：`bash scripts/build-web-ui.sh` →
  `python3 scripts/serve-web.py --directory apps/app-web/dist-ui` →
  `node scripts/web-ui-smoke.cjs --url http://127.0.0.1:8090/ --verbose --evidence <dir>`
  （Chromium + SwiftShader ⇒ 软件渲染，只作布局/DOM 证据）。
- 真实 DWG：`YACR_TEST_DWG=<绝对路径>`，否则用例跳过——**跳过不是已运行证据**。外部大样本放仓库外。
- 有真实显示/GPU 时必须用真实 GPU。软件渲染（SwiftShader/lavapipe）产物必须显式标注，且不得
  用作性能结论。
- 退出码：`0` 成功、`1` 通用失败、`2` 后端策略错误、`3` postload-pan 驱动失败、`4` **历史** X11
  拒绝（不再产生）、`5` Windows 缺 WebView2、`6` dom-canvas 缺 WebGL2、`7` GPU 预算拒绝。
  分类以稳定标记行为第一依据。
- **`.ymodel` 是原生保存格式**（zip 容器 + zstd 帧承载的分片 JSON）：`--open <x.ymodel>` 走
  `cad_platform::DocumentArchive` 解码，**不经过 importer**；`SAVE` **恒写** `.ymodel`（ADR-0041 D1），
  源格式只贡献建议名里的 stem，不再按源扩展名切换写出器；其它格式一律走 `EXPORT`（ADR-0052）。
  归档拒绝用稳定标记
  `ymodel.*`（`unsupported_version` / `unsupported_minor` / `invalid_document` / `conflict` /
  `foreign_entries_unreadable` / 写出侧 `unrepresentable_model`）；**目前没有进程退出码映射**（ADR-0037 D13 的 `8` 只是计划）。
  L0 源字节直通与 L1 不动点**都还没有证据**。保存是**显式保存 + 原子替换**（Web 例外：每次保存是新的浏览器下载，没有原地覆盖，也没有 `.bak`）；Phase 2 起
  保存以文档**自身**的上一个归档为 base，未触及分片按压缩字节 raw-copy、脏分片重编码，
  `ChangeScope` 由宿主累积（命令 / interaction / plugin commit / engine funnel），打开/New/Close
  与成功保存后清空。**新增写入路径必须填 `ChangeScope`**，否则保存会复制旧分片（库层测试不会
  发现这类漏写，只有覆盖该路径的宿主契约才会）。恢复快照是载体私有的**普通 `.ymodel`**
  （`<config>/recovery/<key>.ymodel`），恢复 = 用 `OPEN` 打开它；默认每 60 s 写一次（选项里可改，0 = 关闭），保存成功后丢弃，
  过期快照（`revision <= saved_revision`）直接丢弃而不是提示——**不得**用旧快照回滚文档。

  连接器与导出（2026-11-20；导出入口 2026-11-23）：`cad-app::ConnectorRegistry` 是唯一派发表（导入有序 probe、导出按
  `format_id`）；`ConnectorDescriptor` 由实现 crate 声明，`cad-app` 只接线。网格内核按 ADR-0061：
  `manifold-rust =0.19.6` 只由 `cad-kernel-manifold` 依赖，P-MESH-0 的 `MeshModeler` 接缝已实现；
  P-MESH-1a/1b（网格布尔复用 `UNION`/`SUBTRACT`/`INTERSECT`，修复命令 `MESHREPAIR`/`MESHREBUILD`）
  已接线：四个 `native-below` 载体（Linux、Windows、macOS、Android）都注入 `ManifoldMeshModeler`，
  worker + 取消 + 陈旧检查 + 一条事务/撤销，结果写 `AcDbSubDMesh`（无 `face_sources`/UV/材质）；
  **Linux 有真实运行/契约证据，其余三个只有跨目标编译/契约证据，运行时 NOT VERIFIED**。
  **Web 只读查看器（`apps/app-web` 的 `viewer` feature，`dom-canvas`）不链接网格内核/编辑栈**：
  它只解码 `.ymodel`/DWG/DXF、显示场景、导航和只读属性；历史桌面 `dom-canvas` full 构建（若仍构建）
  保留 sidecar `ManifoldMeshModeler` 的同步例外（inline、上限 200,000 三角面、`mesh.sync_budget`）。
  未注入 modeler 的 wasm/宿主仍按 `unsupported-runtime: mesh-modeler` 拒绝（纯面编辑/细分/平滑/补洞
  在共享层 `cad-mesh-edit`，不依赖该内核）。P-MESH-2/3 已实现于无内核共享层 `cad-mesh-edit`：面区域 `MOVE`/`PRESSPULL`
  （依赖 `Mesh.face_sources`）、`MESHREFINE` 细分、`MESHSMOOTH` 平滑、`MESHCAP` 边界环补洞；
  边身份为几何派生 `mesh:edge:<bits>` key，`MOVE` 可平移边两端点；wire-only 边/跨多三角形边
  polyline 仍不可编辑。补洞支持平面环、非平面投影环、多个独立环，以及共面嵌套环的外环-内环环带
  （annulus，内环作为孔）；自交/退化环仍拒绝。
  open shell 仍按 `mesh.not_closed` 拒绝，网格结果永不写成精确 B-Rep。写出一律读 `cad-db` 并
  返回 `CompatReport`：DXF/DWG/STL/OBJ/PLY/OFF/IFC4/SKP/glTF（GLB + JSON `.gltf`）已接线；
  STEP/DGN/RVT 为稳定拒绝
  `export.<id>.not_implemented`。`EXPORT` 是单个规范命令：裸 `EXPORT` 打开全格式选择器且建议名取
  源格式（ADR-0052；`.dwg`/`.skp` 这类实验性写回与只读/未知源回退 `.dxf`），`EXPORT <TOKEN>`
  （`DXF DWG STL OBJ PLY OFF COFF IFC SKP GLB GLTF`）是它的参数形式、不新增命令 id，目标扩展名仍是
  最终权威，不符按 `export.format_mismatch` 在写前拒绝；所有载体共用一个“全部导出格式”过滤器，
  slim Web bundle 里未编译的格式按 `unsupported-runtime: export.<id>` 显式拒绝。对象级报告随
  `.ymodel` 落 `tables/compat.json`（导出记录最多 32 条，
  导入记录不淘汰）与 `tables/sources.json`；新增两张表使 `FORMAT_MINOR` 升到 **2**，
  网格基色纹理（`textures/<key>` 二进制条目 + `cad:Mesh` 的 `uvs`/`texture`）再升到 **3**，
  网格 PBR 通道（`cad:Mesh.pbr`：metallic/roughness/emissive/occlusion 标量 + 4 张 UV0 贴图）
  再升到 **4**（minor ≤ 3 仍可打开）。IFC 导入/导出、RVT/DGN 语义、BIM 查询/面板均已接线（IFC
  `Partial`；RVT/DGN `Unverified`），`FORMAT_MINOR` 升到 **7**（BIM 元素 6、关系 7，写入按文档取
  **4/5/7**，minor 6 为只读档）；参数化 ADR-0043 P0–P3 再升到 **11**（P0 参数表 + 元素 `params` 块 →
  8；P1 `neg/pow/fn/if` + `tables/configurations.json` → 9；P2 `tables/features.json` → 10；
  P3 `tables/relations.json` → 11；ADR-0030 D7 host-owned `tables/vendor.json` → 12；
  ADR-0053 应用域 `document.json` `application_domain` → 13；ADR-0055 块属性（14）、`Text.mirrored`（15）、GROUP 持久化（17）、VIEW 持久化（18）、文档材质 `tables/materials.json`（19，ADR-0062）、场景 `tables/scenes.json`（20，ADR-0063）、per-entity 柔化角度 `render_attributes.soften`（21，ADR-0064）、文档显示记录 `tables/display.json`（22，ADR-0065：Shadows 太阳 + Fog）、场景可见标签快照
  （`tables/scenes.json` 行的 `tags`，23，ADR-0078）、场景阴影/雾快照（同行 `display`，24，
  ADR-0080）、逐面材质涂刷（`tables/materials.json` 行的 `faces`，25，ADR-0081）、构造参考线
  `tables/guides.json`（26，ADR-0084）、point 参考线（同行 point-only 行，27，ADR-0085）、场景显式柔化快照（`tables/scenes.json`
  行的 `soften`，28，ADR-0090）、场景柔化清除表（`soften_cleared`，29，ADR-0094）、guide 样式行（`tables/guides.json` 的
  `style`，30，ADR-0101）、场景隐藏实体快照（`hidden`，31，ADR-0102）、剖面（`tables/sections.json` 与场景 `section`，32，ADR-0103）、二维约束（`tables/constraints.json`，33，ADR-0054 P2 首片）、轴/坐标尺寸（同行，34）、终点坐标（同行，35）、POINT 坐标（同行，36）、装配配合（`tables/mates.json`，37）、已应用特征历史（`tables/feature-history.json`，38；`rebuild_feature_chain` 支持 Extrude、Revolve、Loft 或 Sweep 基体：旋转基体沿记录的 profile 实体与可选构造轴线 LINE 及角度重建，`FEATUREEDIT <order> <angle>` 改角度，下游 cut/shell 链、`SHELLBOX` 开口、抑制/删除/重排/回滚同样按旋转基体重放（整圈 360° 在真实 solidcore 重建通过；0<angle<360 的部分角旋转在 solidcore 中性 B-rep 抬升处因 rational-spline 边按 `solid.lift_unsupported` 显式拒绝、零写入，fake modeler 测试覆盖角度参数/事务路径）；Loft 基体按记录的整实体闭合 profile 输入顺序与 `loft_closed` 布尔标志重放开放/闭合放样（命令与历史共用同一几何入口；命令路径在记录前按 `loft.not_addressable` 拒绝子元素/块成员，历史行只存整实体 `EntityId`，重复输入忽略、构造实体跳过；Loft 基体本身不需要 modeler，下游 cut/shell 仍需 modeler，无 modeler 时按既有 `unsupported-runtime: solid-modeler` 拒绝），`FEATUREEDIT <order> LOFT CLOSED|OPEN` 改该 Loft 基体行的 `loft_closed` 并重放链（旧缺键行可补全重建）；旧数值形式 `FEATUREEDIT <order> <distance>` 对 Loft 行仍按 `feature.edit_unsupported: loft has no editable distance or angle` 拒绝且零写入；Sweep 基体按记录的顺序输入（整实体闭合 profile、路径与可选第二条引导线）和 `sweep_twist`（度）/`sweep_twist_law`（0 线性、1 每段等分、2 缓入缓出）重放扫掠（命令与历史共用 `app_sweep_geom::place` 与同一几何入口；单段无扭转无引导路径仍走内核 `ExtrudeProfile` 并需要 modeler，多段/采样路径/非零扭转/引导线解析构建不需要 modeler，下游 cut/shell 仍需 modeler，无 modeler 按既有 `unsupported-runtime: solid-modeler` 拒绝；历史行只存整实体 `EntityId`，面/边子元素 profile 无法从 `EntityId` 还原，重建按共享解析的稳定 `sweep.*` 错误拒绝、不近似重建；缺 twist/law 的旧档 Sweep 行可打开但重建按 `feature.sweep_settings_missing` 拒绝且不猜默认），`FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>`（TWIST 与 LAW 必须同时给；twist 为有限数且绝对值 ≤ 3600，law 0/1/2）改该 Sweep 基体行的 `sweep_twist`/`sweep_twist_law` 并重放链（旧缺键行可补全重建）；旧数值形式对 Sweep 行仍按 `feature.edit_unsupported: sweep has no editable distance or angle` 拒绝且零写入；`FEATUREEDIT` 可重跑 extrude 并重算下游 cut/shell 链，`FEATURESUPPRESS/UNSUPPRESS` 抑制/解除抑制按首个被抑制行前缀从真实内核重建目标体几何并隐藏目标体（base 行抑制保持显示-only 回退，无 modeler 时非 base 抑制按既有 Unsupported 拒绝），并按 target 过滤下游，`FEATUREDELETE <order>` 删除 base 特征或重放剩余链删除下游行，`FEATUREREORDER <order> <new_order>` 交换同一 target 两条非 base 行的顺序并重放，`ROLLBACK <order>`/`ROLLFORWARD` 截断/恢复已应用链并持久化标记，支持多 target body 各自重建；`SHELLBOX` 把选中的非默认开口面记到 shell 行的可选 `opening` 键（`+X`/`-X`/`+Y`/`-Y`/`+Z`/`-Z`，默认 `+Z` 或旧档省略），重建链（`FEATUREEDIT`/抑制/删除/重排/回滚）按记录的开口重建、缺省 `+Z`；`opening` 行键需要 `.ymodel` minor **98**（仅存在非默认开口的 shell 行时写 98，默认 `+Z` 旧档不抬高 minor；低于 98 且带 `opening` 的归档读门以 `unsupported_minor` 拒绝，不会静默按默认 +Z 开口重建）；`loft_closed` 行键记录 Loft 行的开/闭放样模式，仅 Loft 行携带，新 Loft 行（开或闭）写 `.ymodel` minor **100**，缺键旧 Loft 行不抬升 minor 但仍可打开、重建按 `feature.loft_closed_missing` 拒绝且不猜默认；低于 100 且带 `loft_closed` 的归档读门以 `unsupported_minor` 拒绝）；`sweep_twist`/`sweep_twist_law` 行键记录 Sweep 基体的扫掠扭转角与扭转规律，仅 Sweep 行携带，新 Sweep 行写 `.ymodel` minor **101**，缺键旧 Sweep 行不抬升 minor 但仍可打开、重建按 `feature.sweep_settings_missing` 拒绝且不猜默认；低于 101 且带任一键的归档读门以 `unsupported_minor` 拒绝）、可编辑工程图 BOM 行集（`tables/drawing-bom.json`，39）、BOM 列模板（`tables/drawing-bom-template.json`，40）、额外 BOM 列（`tables/drawing-bom-columns.json`，41）、特征回滚标记（`tables/feature-rollback.json`，42）、跨图纸 BOM 汇总（`tables/bom-rollup.json`，43）、焊件结构件（`tables/weldment.json`，44）、焊件端盖（`tables/weldment-features.json`，45）、焊件角撑板（`tables/weldment-gussets.json`，46）、焊件焊缝（`tables/weldment-welds.json`，47）、焊件型材库（`tables/weldment-profiles.json`，48）、焊件切割清单（`tables/weldment-cutlist.json`，49）、BOM 派生列（`tables/drawing-bom-derived.json`，50）、焊件端部修剪（`tables/weldment.json` 行 `end_trim`，51）、多体回滚标记（`tables/feature-rollback.json` 行 `{target,order}`，52）、焊缝符号（`tables/weldment-symbols.json`，53）、命名 BOM 模板（`tables/bom-templates.json`，54）、材质行纹理（`tables/materials.json` 行 `texture`，55，ADR-0112）、太阳投射阴影开关（`tables/display.json` 的 `shadows.cast`，56，ADR-0113）、body payload 的 kernel-record sidecar（`kernel_record`，57，REVOLVE 的精确 pcurve）、导入源视图/图纸/视口（`tables/source-views.json`，58；canonical 平面源行可带派生相机/工作平面，59，经 `VIEWSOURCE` 打开）、命名视图/场景的平面视图范围（`view_range`，60，ADR-0118）、命名视图隐藏实体快照（`tables/views.json` 行 `hidden`，61，ADR-0119；`VIEW SAVE` 捕获本文档顶层会话隐藏集，`VIEW RESTORE` 恢复该视图的构件显示/隐藏）、点云实体 `cad:PointCloud` 与 `pointcloud` 内嵌资源（62，`resources/pointcloud/<key>` 扩展名 `las|ply|xyz|asc|pts|ptx|pcd|csv`）、`DRAWVIEW ... ROTATE` 视图旋转记录表（`tables/drawing-view-rotations.json`，99，仅存在旋转记录时写 99，低于 99 带该表按 `unsupported_minor` 拒绝）；写入按文档取
  **4/5/7/8/9/10/11/12/13/14/15/17/18/19/20/21/22/23/24/25/26/27/28/29/30/31/32/33/34/35/36/37/38/39/40/41/42/43/44/45/46/47/48/49/50/51/52/53/54/55/56/57/58/59/60/61/62**，未产生的档位不抬高普通文档）。条目压缩自 ADR-0046 起是
  标准 zstd 帧（zip `Stored` + `structured-zstd =0.4.3`，level 6），`FORMAT_READ/WRITE = 2`；
  `read != 2` 的归档以 `unsupported_version` 拒绝，`sha256_c`/`len_c` 已写入并在解压前校验。`PARAM` 的 create/delete/
  rename/bind/unbind/config 与 `SETENTITYPROPERTY param.<name>` 是**命令层**实现（尚无 payload producer /
  UI / IPC 路径；生产可达的写入是属性面板的 `param.<name>`），`paramList` host-read 已接线；
  **P2/P3 只有 schema/状态机**：特征求值 `rel.not_implemented`、`voids`/`fills` 与 in-context 传播
  `rel.no_rule`；`Insert.scale` 与文本模板未实现。**IFC 关系只导出 `contains`/`nests`**（
  `IfcRelContainedInSpatialStructure`/`IfcRelNests`）；`aggregates`/`group`/`connects`/`other:*`
  因上游 plan API 无法表达任意产品间关系而**不导出并按 kind 报告**（`export.ifc.bim.relation_not_written`，
  端点未导出计 `relation_endpoint_missing`），不得写成容器/嵌套冒充；
  BIM 查询 wire 只有一个 `cad_bim_query`（分页行 + facet `summary` 一次返回，`summary.total == total`），
  不再有 `cad_bim_summary`；Linux/Windows/macOS/Android 均已装查询 seam（Linux 有运行证据，Windows
  仅交叉编译，macOS/Android 仅编译/契约，**运行时 NOT VERIFIED**），Web 走 wasm 会话直读；没有查询
  通道的载体仍按 `unsupported-runtime: bimQuery` 显式拒绝。该 seam 是**通用请求携带型读取**
  （`cad_ui_core::host_read`：`HostReadRequest{kind:"bimQuery"}` → `HostReadAnswer`，
  `cad-desktop-shell` 只提供 `HostReadFn` 闭包适配），**新增 kind 不得再新增每载体文件**；未知 kind
  按 `unsupported-runtime: hostRead.kind` 拒绝。
  **二维约束**：ADR-0054（2026-11-24）放开有界二维几何约束求解器。`GEOMCONSTRAINT <kind>`
  已接线（LINE 上的 coincident/horizontal/vertical/parallel/perpendicular/equal/length）；
  `DIMCONSTRAINT [<length>]` 是驱动长度（裸命令按当前长度），`DIMCONSTRAINT ANGULAR <deg>`
  是两条 LINE 的驱动夹角（短弧 `(0,180)` 度），`DIMCONSTRAINT RADIUS|DIAMETER <value>` 是
  一个 `CIRCLE`/`ARC` 的驱动半径/直径，`DIMCONSTRAINT HDIST|VDIST <value>` 驱动一条 LINE 的
  水平/竖直跨度，`DIMCONSTRAINT COORDX|COORDY <value>` 驱动其起点 X/Y 坐标、`COORDXEND|COORDYEND` 驱动终点
  X/Y 坐标、`COORDXPOINT|COORDYPOINT` 驱动 POINT 实体坐标，`DELCONSTRAINT`
  删除当前选择引用的关系。关系集随 `.ymodel` 写入 `tables/constraints.json`（minor **33**；
  轴/坐标尺寸行取 **34**，终点坐标行取 **35**，POINT 坐标行取 **36**），打开时解码/重解后装回 `SessionState`；`cad_status.constraintGlyphs`
  供机械视图渲染徽标，`length`/`angular`/`radius`/`diameter`/`hdist`/`vdist`/`coordx`/`coordy`/`coordxend`/
  `coordyend`/`coordxpoint`/`coordypoint` 行分别带对应标签。机械 FeatureManager 在模型空间
  `LINE`/`CIRCLE`/`ARC`/`POINT` 集合上投影一个 `sketch` 节点（`members` 是图元 id）。`DC*`/`AUTOCONSTRAIN`/`CONSTRAINTBAR`/`CONSTRAINTSETTINGS` 仍是
  具名拒绝；三维装配/配合、全局优先级、特征历史仍非目标。DXF/DWG 导入的
  `AcDbAssoc2dConstraintGroup` 映射 `Distance`/`Angle`/`RadiusDiameter` 与显式
  parallel/horizontal/vertical/perpendicular/equal/coincident 节点到既有关系行，其它节点按
  `import.constraint.*` 具名报告；DXF/DWG 约束可反向写为同一组 `AcDbAssoc2dConstraintGroup`（export→import 有相等契约），
  其它格式导出仍按 `export.constraint.not_implemented` 明示丢弃。
  **块属性**：ADR-0055（2026-11-24）把 ATTDEF/ATTRIB/值编辑/提取从全局排除移到支持域；
  实现前 `ATTDEF`/`ATTEDIT`/`ATTEXT`/`BATTMAN`/`ATTDISP`/`ATTSYNC`/`ATTREDEF`/`BURST` 等仍是
  具名拒绝/只读报告。定义是块成员实体、值是 INSERT 行内 `attributes`，计划 minor 14；
  旧档缺字段 = 无属性。
  **报告弹窗 UI、
  L0 源字节直通、DXF L1 不动点仍未实现**，不得写成已完成。

## 前端约定（`apps/desktop-ui`）

- TypeScript/TSX，**只用可剥离语法**（禁 `enum`/`namespace`/参数属性），类型导入用 `import type`；
  相对导入带显式 `.ts`/`.tsx`。`test/*.ts` **不参与** `tsc`（有意，见 `test/helpers.ts` 头注释）。
- 纯逻辑按功能放 `src/{cad,commands,host,layout,layers,options,popup,properties,references,ribbon,tools,color}/`，
  区域组件留在 `src/components/`；不新增桶式导出。职责表见 `apps/desktop-ui/README.md`。
- 构建期 `__YACR_RUNTIME__` ∈ `tauri | web | android`（Vite `define` 注入并校验，默认 `tauri`）。
- `src/host/invoke.ts` 是**唯一** import `@tauri-apps/api` 的模块；`web-adapter.ts` 是薄转发层，
  **只许拒绝、不许伪造答案**（拒绝来自会话，如 `unsupported-runtime: <name>`）。
- 路由按宿主上报的 `cad_status.hostProfile.surfaceMode`，**不按构建目标**：`native-below` 的 CAD
  数据命令走 Tauri/native；`dom-canvas` 走 wasm adapter。Android 是 `native-below`，不要按
  `__YACR_RUNTIME__=android` 把 CAD 命令送到 wasm。
- 应用域（ADR-0053）：`application_domain` 是**文档属性**（`document.json`，minor 13），profile 在
  `src/domains/`（纯数据 + store + `domains/ui/` 数据槽）。**只有四个域**：`cad2d`、`bim`、`concept`、
  `mechanical`，均已接线：`bim` 是域 ribbon（`ribbon` 槽）+左侧属性/浏览托盘，`concept` 是
  菜单栏+左工具栏+右托盘，`mechanical` 是域 ribbon + 左侧管理器托盘（数值入口另有状态栏工具参数；
  ConfigurationManager 已接线列表/激活/创建/重命名/删除；配置表修改随文档保存但**不进撤销**）。
  **命令行是应用级全局的**（ADR-0053 2026-12-12 修订）：
  四个域都渲染同一条可键入命令行，profile 只决定 ribbon/托盘/主题，不再有 `commandLine: false`。
  **命令名按应用域过滤**（前端准入，`commands/command-domains.ts`）：BIM/concept/mechanical 的专属命令
  只在各自域可执行，未列入三张表的名称是共享 AutoCAD 基座；跨域命令在命令行补全、ribbon、快捷键与
  唯一 IPC 入口按 `command.domain` 拒绝。工程图 BOM 行编辑命令（`BOMINSERT`/`BOMCOPY`/`BOMMOVEUP`/
  `BOMMOVEDOWN`/`BOMSORT`/`BOMCLEAR`/`BOMRENUMBER`）、`THICKEN` 以及表格 CSV 导出
  （`MATLISTEXPORT`/`SHEETLISTEXPORT`/`REVISIONTABLEEXPORT`）为 mechanical 专属
  （插件侧镜像 `plugins/ai-agent` 的 `src/domains/command-ownership.ts` 同步，commit `08e4f68`）。
  宿主仍保留全量词表（用户指定的前端范围），插件命令不受此表过滤。
  **机械设计是一个域**：零件/装配体/工程图是同一 ribbon
  的选项卡和同一托盘的面板，不是三个可切换的应用域（`assembly`/`drawing` 不再是域 token）；
  工程图上下文的 CommandManager 还带 Markup（标记）与 Layout（布局）两个页签（只在 drawing 上下文
  出现，Simplified Interface 的固定四页集不变），行只复用既有真实命令/面板动作；Markup 页签的
  修订云（`REVCLOUD`）与修订云特性（`REVCLOUDPROPERTIES`）两行复用共享基座命令及其既有 catalog
  标签/图标/提示，智能尺寸（`DRAWSMARTDIM`）/模型项目（`DRAWMODELITEMS`）/中心标记（`CENTERMARK`）/
  中心线（`CENTERLINE`）仍直接派发真实命令；图纸注释按钮打开 Note 面板（X/Y/文本/边框/对齐/内边距/
  样式，面板派发 `DRAWNOTE`），零件序号/成组序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号按钮打开
  Symbols 面板（面板提供各工具坐标/文本/类型并派发真实命令）；七个符号按钮分别打开 Symbols 面板的
  对应工具区（只显示该工具：零件序号/成组序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号），总“工程图符号”
  按钮清除工具过滤并显示全部七类。成组序号按钮打开 Symbols 面板的成组序号工具区，输入 X/Y 起点、
  items 列表、方向、间距、形状、尺寸与可选逐项引线目标，经现有 `cad_command` 通道派发真实
  `BALLOONSTACK` 命令。零件
  选项卡的“扫掠”按钮分派 `SWEEP`（闭合轮廓 + 一条可多段的**直线**开放路径 → 精确实体；单段走
  内核 `ExtrudeProfile`，多段按段平移并缝合成一个 B-Rep，轮廓不在拐点旋转；`ARC`/`SPLINE`/带 bulge 的开放多段线
  路径采样成短段后走同一链并标注 `sweep.approx_path` 多边形近似；会话参数 `sweepTwist`（度）
  让截面绕路径累计扭转，`sweepTwistLaw` 选择线性/每段等分/缓入缓出分布，侧面带拆三角并标注
  `sweep.approx_twist`；路径之后的第二条开放链是逐顶点引导线
  （顶点数必须等于轮廓、须与轮廓共面；每站点把各顶点线性映射到对应引导点，标注 `sweep.guide_mapped`）；轮廓也可选一个
  平面 B-rep 面子元素，取其唯一直线边界环（曲面/非平面/多环/非 B-rep 按名拒绝））；`LOFT` 把两条或更多
  闭合平面轮廓（平面可平行或倾斜，按质心投影排序；同站点按 `loft.section_order` 拒绝）放样成实体（直边轮廓精确；圆/完整椭圆采样为 48 点环，
  LINE/ARC/部分 ELLIPSE 组成的闭合链每条曲边采样 16 点，并标注多边形近似；两端盖 + 每对相邻截面
  每条对应边一个平面四边形，一条事务/一步撤销，裸命令走零拾取工具；非平面（扭转）侧面四边形拆成两个平面三角形并标注
  `loft.approx_side` 近似）。`DATUMPLANE X|Y|Z <offset> [name]` 以 100×100 闭合 LINE 轮廓在
  `DATUM_<name>` 图层创建命名参考平面（普通持久实体，裸命令走零拾取工具），仅参考几何；
  `DATUMAXIS X|Y|Z <offset> [name]` 以 200 单位长 LINE 创建命名参考轴（偏移沿下一正轴施加），
  同样一条事务/一步撤销；`SECTIONPROPS` 复用 `MASSPROP` 的区域算术，对选中闭合平面轮廓报告面积/
  形心/`Ix`/`Iy`/`Ixy`/`J`/主轴矩/回转半径/截面模量 `Sx`/`Sy`/`S1`/`S2` 与塑性模量 `Zx`/`Zy`/`Z1`/`Z2`（只读；圆/完整椭圆、闭合 bulge 多段线与直线/圆弧边界 HATCH 可在同一选择中混合、走同一解析闭式、
  无近似标注（解析来源边（直线/圆弧/椭圆弧，可混合、部分或整圈）按边界积分精确；闭合非有理多项式样条
  （degree 2..7）按精确曲线积分（等面积/极值求根）；有理 2..7 次圆/椭圆样条拟合验证后用 conic 闭式；
  非圆/椭圆的有理自由曲线与样条来源边仍近似），其余采样轮廓标注近似，孔环按嵌套奇偶减除）；`INTERFERENCECHECK [IGNOREHIDDEN]` 对选中 2–8 个
  整实体/网格做只读两两检查（未选择时自动收集当前文档模型空间所有顶层 `Body3d`/`Mesh`，按 entity id 升序；裸命令不做图层可见性过滤，
  2–8 上限与显式选择相同，显式选择的顺序与规则不变；可选关键字 `IGNOREHIDDEN`（大小写不敏感，未知/重复 token 按 `interference.argument` 拒绝）先按旧规则校验每个自动收集/显式选择引用
  （foreign/not_addressable/missing/not_solid 等旧错误优先），再跳过隐藏本体/网格——隐藏指图层在图纸图层表中不可见或会话 `hidden_entities`（HIDEOBJECTS/ISOLATEOBJECTS）包含该引用——
  并对剩余可见项应用 2–8 上限（不足/超过按既有 `interference.selection` got N 拒绝）；裸命令行为逐字不变）：先对每个选中/自动收集的实体报告 AABB，再按选择顺序逐对筛查（AABB 不相交即该对分离、证明无干涉）；
  重叠对在两者均为精确闭合体、内核未忙且有 modeler 时调用精确布尔求交并报告交集体积/表面积/形心（每命令最多 4 个精确对，
  其余重叠对按 `interference.candidate` + `interference.pair_budget` 报告；mesh/非闭合/无精确 B-Rep/无 modeler/内核忙等
  按既有具名候选原因，不伪造体积）；只读不建实体、不改图/撤销；
  `DRAFTCHECK <X|Y|Z> [<min°>]` 对一个精确体按世界拉向计算平面面的拔模角并列出低于阈值的面，
  非平面/无法向的面只计数不猜（只读，裸命令走零拾取工具）；`THICKEN <distance>` 把一个平面片体
  沿外法向偏移成闭合实体并替换源片体（单壳/单平面/单直线外环，曲面与孔按名拒绝；裸命令走零拾取工具）；
  `HOLE <x> <y> <diameter> <depth|THROUGH> [...] [THREAD <nominal|标准|自定义>]` 的 `THREAD` 除 76 个标准名（26 个公制 + 23 个英制 + 9 个 BSPP 平行管螺纹 G1/8、G1/4、G3/8、G1/2、G3/4、G1、G1-1/4、G1-1/2、G2，公称外径/底孔为 9.728/8.8、13.157/11.8、16.662/15.25、20.955/19.0、26.441/24.5、33.249/30.75、41.910/39.0、47.803/44.0、59.614/56.0；9 个 BSPT 锥管螺纹 R1/8、R1/4、R3/8、R1/2、R3/4、R1、R1-1/4、R1-1/2、R2，公称外径/底孔为 9.728/8.6、13.157/11.5、16.662/15.0、20.955/18.5、26.441/24.0、33.249/30.25、41.910/39.0、47.803/45.0、59.614/56.5；9 个 NPT（ASME B1.20.1）锥管螺纹 NPT1/8、NPT1/4、NPT3/8、NPT1/2、NPT3/4、NPT1、NPT1-1/4、NPT1-1/2、NPT2，公称外径/底孔为 10.287/8.334、13.716/11.113、17.145/14.684、21.336/18.259、26.670/23.416、33.401/29.369、42.164/38.1、48.260/44.45、60.325/56.356；底孔容差 1e-6，装饰构造圆半径 = 公称外径/2；`G`/`g`、`R`/`r` 与 `NPT`/`npt` 大小写不敏感，仅接受规范斜杠/连字符形式，G/R/NPT 三表分开（如 G1/2 需 19.0、R1/2 需 18.5、NPT1/2 需 18.259），G/R/NPT 名不进入自定义 M/Tr 解析，M/Tr/G/R/NPT 互斥）外，还支持自定义公制 `M<公称直径>x<螺距>` 与自定义梯形螺纹 `Tr<公称直径>x<螺距>`（前缀 `M`/`m` 或 `Tr`/`TR`/`tr`、以及 `x`/`X` 大小写不敏感，公称与螺距为正数且螺距小于公称直径，均 ≤1e6），底孔直径 = 公称直径 − 螺距（容差 1e-6），装饰构造圆半径 = 公称/2；规范化名分别为 `M<major>x<pitch>` 与 `Tr<major>x<pitch>`。孔面板的标准螺纹下拉按 `THREAD_GROUPS`（`hole.ts` 导出）分 Metric、Inch、BSPP、BSPT、NPT 五个 `<optgroup>` 显示（组标签取 `hole.thread_group.metric|inch|bspp|bspt|npt`，选项值与文本仍为规范标准名，选择仍自动填 `thread` 与 `diameter=tapDrill`，自定义文本框行为不变；`THREAD_STANDARDS` 扁平 76 项导出保持）。装配体
  选项卡（组件是 INSERT 块引用；重合/平行/垂直/角度/距离/同轴心/相切/对称支持子元素：精确体平面、线性边、圆柱/圆锥轴线、球心，按配合类型组合（见 `app_assembly.rs` 校验）；子元素键随
  `tables/mates.json` 持久化；角度配合按 `MATE ANGLE <deg>` 旋转第二组件的局部 X 轴或面法向、边/轴线方向，
  距离/角度都按行 `value` 持久化；托盘/配合类型按类型列重合/平行/垂直/距离/角度/锁定/同轴心/相切/对称九种已实现配合，选择数为 2（对称配合为 3）时启用、否则禁用并提示，配合列表可逐行删除；`REPLACECOMPONENT <name>` 替换选中组件的块定义并保留变换/属性；相切配合新增圆锥侧面–圆柱侧面（两种选择顺序；仅 cylinder-first 支持 `flipped`）由共同切平面求解：平面过圆锥 apex 且法向满足 `n·d = s·sinθ`（`s=±1`），`n⊥` 圆柱轴且圆柱轴到平面的有符号距离为 `-s·R`，圆锥与圆柱分居平面两侧；cone-first 时圆柱纯平移（`h=|d-(d·e)e|`，`h<=1e-12` 或 `h<sinθ` 拒绝；unflipped 取 `v=normalize(e×u)`（`u=normalize(d-(d·e)e)`）、`n(s)=(s·sinθ/h)u+(sqrt(h²−sin²θ)/h)v`，按当前轴到平面距离的残差选最近族、并列取 `+1`，平移圆柱到 `-s·R`；该顺序 `flipped` 拒绝：`v'=-v` 只把 `s` 标号反转、两无向切平面族相同，无独立翻转解），cylinder-first 时 unflipped 法向为 apex 径向 `n=radial/rho`（`rho<=1e-12` 用 `perpendicular_to(e)`），`flipped` 用确定性固定法向 `n=perpendicular_to(e)`（不随 apex 移动，保证幂等），平面 `n·(x-C)=R`，圆锥绕 apex 旋转到 `n·d'=sinθ` 并平移 apex 到 `n·(A'-C)=R`（`u=normalize(d-(d·n)n)`，失败用 `perpendicular_to(n)`）；两顺序 unflipped 与 cylinder-first flipped 再解均为恒等、重复求解矩阵逐位相同（apex 在圆柱轴上时 cylinder-first 两拼写同解属退化）；无效/退化圆锥半角或 apex、圆柱半径非有限或 `<=0`、轴不可归一化均拒绝；cone-first `flipped` 拒绝（`tangent_delta` 返回 None），cylinder-first 合法配对 `MATEFLIP` 翻转 flag 后由稳态求解器（不在 one-shot 列表）求解并写入；相切配合新增圆锥侧面–圆锥侧面（两种选择顺序，含 `flipped` 两个切平面族）：固定第一圆锥 `C1(A1,d1,θ1)`，取 `s=flipped?-1:+1`、`w1=perpendicular_to(d1)`（`d1` 的确定性单位垂线），共同切平面 `P` 过 `A1` 且法向 `n=s·sinθ1·d1+cosθ1·w1`，接触母线 `r1=normalize(d1-(d1·n)n)`（指正 nappe，`d1·r1=cosθ1>0`），第二圆锥目标轴 `d2'=-s·sinθ2·n+cosθ2·r1`、apex `A2'=A1+t·r1`（`t=(A2-A1)·r1`，若 `t>1e-9` 保留否则取 `1.0`），第二组件按 `translation(A2'-A2)·rotated_about(A2, d2→d2')` 移动（先绕 apex 旋转再平移）；两圆锥分居 `P` 两侧并共享接触母线，再解为恒等、重复求解矩阵逐位相同；cone–cone 要求两圆锥半角有限且严格在 `(0,π/2)`、`cosθ>1e-12`（仅该配对拒绝 `θ=90°`，旧 plane/cone、sphere/cone 仍接受 `θ=90°`）、`radius: None`、apex 有限、方向可归一化，否则拒绝；该配对的 `flipped` 切换另一族切平面（`MATEFLIP` 翻转 flag 后稳态求解））与工程图选项卡/托盘
  （`MAKEDRAWING`
  建默认 A4（可选 `<format>`，含 ANSI_A..ANSI_E）图纸/14 线+3 标题栏 TEXT/一个投影视图；`DRAWTITLE` 改标题字段、`DRAWDIM` 写按模型距离
  显示的线性尺寸、`DRAWMODELITEMS` 为活动图纸第一个受支持视图（当前选择恰为活动图纸某一复制几何层
  `VIEW_*`/`SECTION_*`/`DETAIL_*` 上的整实体副本且该层是某个受支持 viewport 的唯一未冻结复制层时改用
  该 viewport 的变换/裁剪区：`VIEW_*` 把模型点/曲线法向/轴先按 `DRAWVIEW` 同款
  `projection_rotation(<方向>)` 旋转（模型点去除深度；`VIEW_TOP` 为 identity），`SECTION_*`/`DETAIL_*`
  按模型 XY 顶视（identity）投影，再送入该 viewport，与副本投影一致；若该 `VIEW_*` 层由
  `DRAWVIEW ... ROTATE <deg>` 生成（`Application::drawing_view_rotations`，键 `(document, layout, 复制层)`，
  值 `(角度, 旋转前投影包围盒中心)`，随 `.ymodel` 表 `tables/drawing-view-rotations.json`（minor 99）保存，
  读档装回 Application map），再在送入 viewport 前按同角度/中心对模型
  投影点与曲线法向/轴做纸面内旋转（与 `DRAWVIEW` 副本 `transform_geometry` 同公式，模型测量值仍为真实尺寸）；
  `ROTATE 0`/未旋转/`DRAWVIEW STANDARD`/提交失败/重画无旋转视图清除该记录；旧档无表时选中旋转视图
  仍回退到未加额外旋转的旧投影；未选、多视图图层、不可映射或无效选择
  仍回退到第一个受支持视图/identity）的每条可见模型 LINE/CIRCLE/ARC/ELLIPSE
  按类型写尺寸（LINE 线性、CIRCLE 直径 Ø、ARC 半径 R、ELLIPSE 长轴直径 Ø，投影与尺寸实体规则同
  `DRAWSMARTDIM`；模型测量值仍为真实模型尺寸，旋转后法向侧视（投影退化为线段）的圆/弧仍跳过（如 FRONT 对 XY 圆），
  法向倾斜且非侧视的圆/弧按投影后的椭圆/椭圆弧位置生成尺寸（圆仍为真实直径 Ø、弧仍为真实半径 R，如
  ISO/DIMETRIC/TRIMETRIC 中的 XY 圆；完整源 ELLIPSE 在倾斜视图同样按投影椭圆位置标注真实模型长轴直径（投影
  长轴方向取投影轴矩阵的 SVD 主特征向量、文本仍为 `Ø<2·|major_axis|>`；部分椭圆弧仍不支持，侧视/退化跳过；
  法向正对视图的源 ELLIPSE 沿用原长轴路径，输出与旧测试逐字一致）；`DRAWSMARTDIM` 的单模型 ELLIPSE
  正对第一受支持视图时保留旧长轴路径/输出逐字不变，非正对（倾斜、非侧视）完整椭圆复用同一投影 SVD 长轴
  规划（文本仍为真实模型长轴直径 `Ø<2·|major_axis|>`，2 实体顺序/4 mm 文本偏移/`drawsmartdim` 诊断不变；
  侧视退化按既有 `drawsmartdim.not_in_view` 拒绝、中心/长轴端点越出视图按 `drawsmartdim.outside_view`、
  参数非有限/ratio 越界/投影退化按 `drawsmartdim.degenerate`、部分椭圆弧仍按 `drawsmartdim.ellipse_partial`
  拒绝且零写入；模型选择仍投影到第一受支持视图、不应用 `DRAWVIEW ... ROTATE` 记录，副本选择不变）；
  仅顶层模型源，排除 `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 等图纸复制图层；
  模型源可见性只看模型图层可见性与非复制层，不受纸面视口 `layer_overrides`（如 `DRAWVIEW` 顶部视图冻结模型层）
  影响；曲线尺寸生成后若纸面实体越出图纸则跳过该项，全部跳过按 `drawitem.nothing` 拒绝零写入；同几何去重，
  >64 条/项按 `drawitem.cap` 拒绝，注释静态不关联）、`DRAWSMARTDIM` 为当前选中的一条可见模型
  LINE/CIRCLE/ARC/ELLIPSE（同样只看模型图层可见性与非复制层，不受视口图层冻结影响）投影后按类型写尺寸
  （LINE 线性、CIRCLE 直径 Ø、ARC 半径 R、ELLIPSE 长轴直径 Ø；两条模型 LINE 写夹角/平行距离；
  两条同一副本层上的副本 LINE 也走同一夹角/平行距离路径，改用该副本层视口的投影并按副本几何测量
  角度与距离；模型+副本混合或两条不同视图副本层按既有 `drawsmartdim.not_in_view` 拒绝零写入；
  非支持几何/未选/不在视图按名拒绝）；若单选的是 `VIEW_*`/`SECTION_*`/`DETAIL_*` 复制层上的几何副本，
  且该层是某个受支持 viewport 的 `layer_overrides` 中唯一未冻结的复制几何层，则改用该 viewport 投影并按
  副本自身显示/投影后的几何测量（副本直线长度、副本圆直径、副本弧半径、副本椭圆长轴直径），模型选择与
  模型两线路径不变；副本层隐藏、无匹配 viewport 或多副本层歧义仍按既有 `drawsmartdim.not_in_view`
  （Model 行）或 `drawsmartdim.not_model`（Paper 行）拒绝、
  `CENTERMARK`/`CENTERLINE` 在模型空间或激活图纸（Paper）均可：
  模型分支规则不变（`CENTERLINE` 两条 LINE 平行仍走旧中位线，非平行走下述角平分线）；
  图纸中选中纸面 CIRCLE/ARC（CENTERMARK，默认臂长 10% 半径，`ARM <distance>`/`<factor>x`）
  或两条纸面 LINE（CENTERLINE，平行或非平行，可选 `EXTENSION`/`GAP`）时写入纸面 LINE 标注（layer 0、
  draw_order 805、z=0、一步事务/撤销）；图纸上也可整实体选中同一视图复制层
  （`VIEW_*`/`SECTION_*`/`DETAIL_*`，该层是某个受支持 viewport 的唯一未冻结复制几何层）上的副本
  （CENTERMARK: CIRCLE/ARC，CENTERLINE: 两条 LINE，平行/非平行同规则），先用该 viewport 映射到纸面再按纸面规则写标注
  （中心/臂长按纸面半径比例，`ARM` 绝对值与 `EXTENSION`/`GAP` 为纸面 mm），副本本身不动；
  `CENTERMARK SLOT CENTER|ENDS [ARM <distance>|<factor>x]` 选择 4 个实体（2 条平行 LINE + 2 个等半径半圆 ARC
  组成的直槽，来自 `SLOT` 命令，选择顺序任意）：`ENDS` 在两圆弧圆心各写一组十字（4 条 LINE，几何同旧单弧规则），
  `CENTER` 在圆弧圆心中点（槽中心）写一组十字（2 条 LINE）；臂长默认槽半径 10%、`ARM` 绝对值或 `<factor>x`；
  模型空间写 active layer/Model，纸面/视图副本写 layer 0/Paper(layout)/draw_order 805/z=0，一步事务/撤销，
  `centermark.applied` 旧诊断文案复用，副本本身不动；槽判定失败（数量≠4、非 LINE/ARC、半径不等/非正、非半圆、
  法向≠±Z、中心不重合/不在同一 XY 平面、线不平行/长度不匹配/端点不匹配）按 `centermark.slot_selection` 零写入；
  无 `SLOT` 的旧 `CENTERMARK`（CIRCLE/ARC 多选、`ARM`/`<factor>x`、旧错误 `centermark.unsupported`/
  `selection`/`payload`/`invalid_arm`/`degenerate`）逐字不变且不自动尝试槽检测；`SLOT` 后缺子选项/未知/
  重复/缺值按 `centermark.argument` 解析拒绝零写入；
  `CENTERLINE` 两条 LINE 平行（含反平行/共线）保持旧 `midway_parallel_line` 几何与
  `centerline.degenerate`/`centerline.no_overlap` 错误；非平行（叉积模长大于 `PARALLEL_TOLERANCE`=1e-9）
  时在 XY 平面求两无限直线交点 P，方向取 `normalize(u1+u2)`（u1/u2 按各自 start→end 单位方向），
  长度取四端点在 P 起该方向上的投影 `[min,max]`（构造 `P+bis*min` → `P+bis*max`），并复用同一
  `EXTENSION`/`GAP`（净延长 `extension-gap`、两端同向，耗尽跨度为 `centerline.degenerate`，
  `centerline.applied` 文案逐字不变）；近共线（叉积≤容差）仍走旧平行路径；无唯一 2D 交点/非有限按
  `centerline.degenerate` 零写入；模型/纸面/副本三路径共用同一 helper；
 模型空间、纸面与副本混合、不同副本层、隐藏或未映射副本层的选择按名拒绝
  （`centermark.paper_space`/`centerline.paper_space`），静态、不关联更新；
  `DRAWBOM` 按 INSERT 块名计数写 ITEM/PART/QTY 表，插入后 `BOMSET <item> QTY|PART <value>` 或 `BOMSET <item> <KEY> [<value>]`（文档级额外列值；空值或省略 `<value>` 的两段式 `BOMSET <item> <KEY>` 清除该列覆盖）改行、
  `BOMDELETE <item>` 删行并重编号（行集随 `tables/drawing-bom.json`/minor 39 保存），`BOMTEMPLATE HEADER|WIDTH|HEIGHT|RESET` 改三个表头、列宽与字高（非默认模板存
  `tables/drawing-bom-template.json`/minor 40），`BOMCOLUMN ADD|DELETE` 定义文档级额外列
  （`tables/drawing-bom-columns.json`/minor 41；行值走 `BOMSET`，列变化重排所有图纸）、`BOMROLLUP`
  汇总所有图纸到活动空表图纸（只读；基础 ITEM/PART/QTY，另汇总各来源行一致的额外列并按 `QTY × 额外列` 渲染派生列；来源不一致/缺失/空白时该格留空并在诊断 `drawing.bom_rollup_conflict` 列出冲突（零件/列，附原因 `values differ`、`column missing` 或 `blank cell`；多个无值来源行先于值出现时按首个无值行归类，最多列 8 项，超出追加 `... (+N more)`）；rollup 行可带可选 `values`，存 `tables/bom-rollup.json`/minor 43），`BOMEXPORT <path.csv>` 把活动图纸 BOM 行按 RFC 4180 写成 CSV（经宿主 user-named-file 通道；无文件系统按 `unsupported-runtime: bom-export` 拒绝；不修改图纸），`BOMDERIVED ADD|DELETE`
  定义 `QTY×额外列` 派生列（存 `tables/drawing-bom-derived.json`/minor 50，只读单元格），`BOMTEMPLATESAVE|APPLY|DELETE`
  管理文档级命名模板（存 `tables/bom-templates.json`/minor 54）；`DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD [SCALE <factor>] [ROTATE <deg>]`
  在专用图层写扁平投影副本并加 paper viewport（仅顶层模型几何，排除 `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 等图纸复制图层；STANDARD 写顶/前/右三视图与三个 viewport；ISO/DIMETRIC/TRIMETRIC 写 `VIEW_TOP` 与 `VIEW_<dir>` 和第二个右带 viewport，共用同一正交旋转构造（单位视线 v 作 depth 行，up=(0,0,1)，paper_y=normalize(up−(up·v)v)、paper_x=paper_y×v，矩阵行 [paper_x; paper_y; v]；正交单位且 det=+1，模型 +Z 投到纸面向上、真投影长度、不缩放）：ISO 视线 (1,1,1)/√3 → paper x=(−x+y)/√2、paper y=(−x−y+2z)/√6、depth=(x+y+z)/√3，X/Y/Z 投影等长 √(2/3)；DIMETRIC 视线 (1,1,0.5) 归一 → X/Y 等长 √5/3、Z 为 2√2/3；TRIMETRIC 视线 (1,0.75,0.5) 归一 → X/Y/Z 分别为 √(13/29)、√(20/29)、5/√29（三轴不等）；静态；LINE/POLYLINE/POINT 直接投影，CIRCLE/ARC/ELLIPSE 精确投影为圆/弧/椭圆、侧视为线段、倾斜为精确椭圆；源 ELLIPSE 整圈投影规范化为整圆/整椭圆或直径线段，部分椭圆弧按投影参数区间/镜像规则迁移；源 SPLINE 按 NURBS 仿射不变性精确投影（控制点随视图旋转并压平 z，保留阶数/节点/权重/闭合；压平后控制点作视口包围盒）；源 Body3d 取精确 B-rep 去重边（Line/Circle/Arc，先应用 placement 映到世界；共享边按 1e-6 容差去重，Line 无序端点、Circle 中心/半径/轴、Arc 中心/半径/无序端点+弧中点），再按视图旋转精确投影为 LINE/CIRCLE/ARC 副本；`BodyExact::Unavailable` 体不投影（不回退 display mesh/edges）、`Unsupported` 边跳过，两种情况仅计数 > 0 时分别追加 `drawing.view_body_unavailable`/`drawing.view_body_edges_skipped` 诊断（DRAWVIEW STANDARD 每命令一次）、无隐藏线消除、静态；可选 `HIDDEN` 关键字（`FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM` 与 `ISO`/`DIMETRIC`/`TRIMETRIC`，与 `SCALE`/`ROTATE` 任意顺序、各至多一次；`STANDARD` 按 `drawing.view_hidden` 拒绝且零写入）：复用 MAKE2D HLR（轴测方向用 `ViewAxes::from_view_rotation` 取 `projection_rotation` 的 u/v/depth 行、五个正交方向仍用 `ViewAxes::from_direction` + `app_make2d::geom::collect_filtered` 仅顶层模型源 + `hlr::classify(..., include_hidden=true)`，不会把已生成的复制层当源），可见 runs 写 `VIEW_<dir>`、隐藏 runs 写 `VIEW_HIDDEN_<dir>`（模型空间 LINE、z=0，visible draw_order 1000+i、hidden 900+i），该 viewport 的 `layer_overrides` 让两层都未冻结并冻结其它全部复制层（含其它视图与隐藏层），追加视图沿用分带布局/重 fit 与 4 侧上限；静态、无关联更新；可选 `HIDDEN` 的 `ROTATE <deg>` 绕旋转前可见层+隐藏层合并包围盒中心旋转两层全部复制几何同一角度，旋转后以两层合并旋转后包围盒重新 fit 该 viewport（`VIEW_TOP` 不变；旋转记录键仍为可见层 `VIEW_<dir>`，`DRAWMODELITEMS` 选中任一层或两层多选时按同一记录投影；`ROTATE 0` 与未给等价且不写记录）；同步预算 `MAX_HIDDEN_EDGES=2000`/`MAX_HIDDEN_TRIANGLES=4000`/`MAX_HIDDEN_PAIRS=1000000`/`MAX_HIDDEN_SEGMENTS=5000`，超过按 `drawing.view_hlr_budget` 拒绝零写入（不截断、无进度通道，依据是 DRAWVIEW 现有同步路径）；成功诊断 `drawing.view_hidden_created`（含 direction/visible N/hidden N 与层名）；隐藏层始终引用图纸内大小写不敏感 `DASHED` 线型行：已有行（不论名称大小写/pattern）原样复用其实际名称且不覆盖；没有则在 HIDDEN 视图同一事务/撤销步创建一条确定性 `DASHED` 行（pattern `0.5, -0.25`，cycle 0.75；随撤销/重做与保存重开保留、一步撤销一并回退），隐藏层 `linetype` 引用该行，普通 `DRAWVIEW` 不创建线型行；该配对的两层（`VIEW_<dir>` + `VIEW_HIDDEN_<dir>`，恰好为某 viewport 未冻结的两个复制层且方向名匹配）被 `DRAWMODELITEMS`/`DRAWSMARTDIM`/`CENTERMARK`/`CENTERLINE` 的副本选择路径识别为该 viewport 拥有的同一个视图（选中任一层或跨配对两层的多实体选择均按该 viewport 投影/纸面映射；`DRAWMODELITEMS` 跨配对两层多选同样命中配对 viewport，跨配对/配对其他视图/普通多视图/模型混合仍回退第一受支持视图；普通单复制层视图行为逐字不变；`SECTION_*`/`DETAIL_*`、普通双视图、配对+第三未冻结复制层、配对命名不匹配等仍按旧歧义/未映射拒绝且零写入）；首个 `HIDDEN` 视图的 `VIEW_TOP` 仍走旧精确路径并照旧追加 body 诊断；可选 `ROTATE <deg>`（与 `SCALE` 任意顺序、各至多一次）把请求方向视图的投影副本（`VIEW_<dir>`）绕旋转前投影包围盒中心在纸面平面内旋转，`VIEW_TOP` 与左侧 viewport 不变，旋转后以旋转后包围盒重新 fit 右侧 viewport（`SCALE` 仍只作用右侧 viewport 的缩放语义）；`ROTATE` 为任意有限度数值，`ROTATE 0` 与未给几何/诊断逐字相同；`DRAWVIEW STANDARD` 不接受 `ROTATE`（含 `ROTATE 0`，按 `drawing.view_rotate` 拒绝且零写入）；旋转副本保持 layer/space/id/draw_order/type_key，LINE/POLYLINE/POINT/CIRCLE/ARC/ELLIPSE/SPLINE 均经 `transform_geometry` 精确旋转；同一图纸在首个 `DRAWVIEW`（写 `VIEW_TOP` + 一个 `VIEW_<direction>` + 2 个 viewport，布局/诊断/旧测试逐字不变）之后，还可追加不同方向的 `DRAWVIEW <direction>`：最多 4 个投影侧视图（top + 4 side，共最多 5 个 viewport）；追加只写新方向 `VIEW_<direction>` 复制层与一个 paper viewport，不重写 `VIEW_TOP`；纸面采用确定性分带布局（旧 2/3/4 view 带逐字不变：A4 顶/前在左上/左下、第二侧视图右上 (160,129)-(277,190)、第三侧视图右下 (160,60)-(277,121)；5 view 时右列 (160,60)-(277,190) 等分为三带、相邻带留缩放后的 A4 8 mm gutter：A4 第二侧视图 (160,152)-(277,190)、第三侧视图 (160,106)-(277,144)、第四侧视图 (160,60)-(277,98)，左列顶/前不变，全部在图纸内且不重叠），追加时既有投影视图按其原 `SCALE` 重新 fit 到各自 band，新 viewport 用本次 `SCALE`，`ROTATE` 只旋转新 `VIEW_<direction>` 复制层并按旋转后包围盒 fit 其 viewport（含第四侧视图）；每个 viewport 的 `layer_overrides` 只让自己对应的复制层未冻结、冻结其余所有复制层（含后续新增层及其它图纸 viewport）；同一方向重复仍 `drawing.view_exists`，超过 4 个侧视图按 `drawing.view_limit`（"this build supports at most four projected side views per sheet"）拒绝；`DRAWVIEW STANDARD` 仍只写顶/前/右三视图且已有额外视图时按旧 `drawing.view_limit` 拒绝；`DETAILVIEW` 的 viewport 限制不变，`SECTIONVIEW` 允许与一个已存在的投影视图共用图纸（最多 3 个 viewport，见下）），`SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>] [PATTERN ANSI31|ANSI32|ANSI37]`
  对单个实体体的显示包围盒取轴对齐直剖：`SECTION_<id>` 图层写剖面矩形 + 可指定角度/间距的剖面线、新 paper viewport（0/1 个已有 viewport 时为右带整高；2 个已有 viewport 时与第二个已有视图共用右列：已有视图按自身可见层重 fit 到右上带、剖视占右下带，共 3 个 viewport）与 `SECTION <L>-<L>` 标签（字母 L 按整份文档全部 sheet 上被 section 视口拥有的 `SECTION_` 复制图层数递增——仅计生成名 `SECTION_<该层 id>`、全局可见、仅在其自身 section 视口（非 index 0 基础视口）未冻结且该视口冻结配对 `CUTMARK_<id+1>` 图层的层，用户自建同前缀图层即使可见/未冻结也不计，0 个已有→`A`、1 个→`B`：第一张剖视仍 `SECTION A-A`/父视图标记 `A`，同一文档后续 sheet 的新剖视 `SECTION B-B`/标记 `B`，不同 sheet 不重置；26 个字母 A-Z 用尽按 `drawing.section_letter` 拒绝且零写入；每张图纸仍最多一个剖视），同前缀用户层也不会触发 `drawing.section_exists`（该检查同样只认被 section 视口拥有的层），父视图写 `CUTMARK_<id>` 静态剖切线/箭头（ANGLE 为剖面线角度，
  有限角归一化到 `[0,180)`、默认 45°；SCALE 为剖面线间距缩放，有限且 `0 < factor <= 1000`、默认 1；
  VIEWSCALE 为剖面视图比例，有限且 `0 < factor <= 1000`、默认自动适配，因子围绕剖面视口纸张中心（2 个已有 viewport 时为右下带中心）缩放其
  model→paper 变换、只改新剖视 viewport 的 `model_to_paper`；父视图可见 `CUTMARK_<id>`、第二个已有 viewport 与剖视 viewport 都冻结 `CUTMARK_<id>`，剖视 viewport 冻结全部已有图层且仅 `SECTION_<id>` 未冻结；空腔/阶梯/局部剖、关联更新未实现；
  每张图纸最多一个剖视图（已有 3 个及以上 viewport 如 `DRAWVIEW STANDARD` 三视图时按 `drawing.section_limit` 拒绝："this build places a section view beside at most one projected view"）；剖面线超过 40 条上限时只画前 40 条并追加 `drawing.section_hatch_truncated`
  诊断，未触上限时诊断不变；PATTERN 为剖面线图案（关键字/值大小写不敏感，与 ANGLE/SCALE/VIEWSCALE 任意顺序、各至多一次：省略或 `ANSI31` 为历史单族且几何/诊断逐字不变；`ANSI32` 为同向双平行虚线族，两族法向间距 `3*step`、族2 沿法向偏移 `sqrt(2)*step`、`step=spacing/sqrt(2)*scale`，每族候选线按 dash=`step`、gap=`step/2`（与 builtin ANSI32 `.pat` `45,0,0,0,.375,.125,-.0625` 的 0.375/0.125/-0.0625 比例一致）沿全局线参数 `t=p·direction` 对齐相位（含负 t 与矩形裁剪）拆成多段虚线，先族1后族2；`ANSI37` 为交叉双族，族1 同原角度单族、族2 为角度+90° 归一到 `[0,180)`；两新图案共用 40 条**候选剖面线** cap（每条候选线无论拆成多少虚线段计 1 条，4 条轮廓不计），先族1后族2，族1 自身触 cap 时也置 `truncated=true` 并停止追加（不调用族2）、族1 未触 cap 时族2 触 cap 同样置 `truncated=true`，超出截断并追加 `drawing.section_hatch_truncated`（代码/文案不变）；未知图案值 `drawing.section_pattern`（英文消息含 ANSI31/ANSI32/ANSI37），缺值/重复 PATTERN 沿用 `drawing.section_argument`；Section 面板新增“剖面线图案”下拉（默认/ANSI31/ANSI32/ANSI37），i18n 新键 `drawing.section.pattern`、`drawing.section.pattern_ansi31`、`drawing.section.pattern_ansi32`、`drawing.section.pattern_ansi37`，键数 11123→11127）；`DETAILVIEW cx cy r` / `RECT x1 y1 x2 y2` / `POLY x1 y1 x2 y2 ...` /
  `ELLIPSE cx cy rx ry [angle-deg]`（每种边界后可加可选 `SCALE <factor>`：有限且 `0 < factor <= 1000`，
  省略=自动适配、与 `SCALE 1` 同为历史变换；因子乘到详情视口 model→paper 变换并围绕该视口纸张中心缩放，
  只改 `viewports[1].model_to_paper`，不改变裁剪边界/标记/副本几何）用模型坐标边界（圆、轴对齐矩形、简单闭合多边形、可旋转椭圆）裁剪顶部模型几何副本
  （仅顶层模型几何，排除 `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 等图纸复制图层；LINE/POLYLINE 线段；圆或整段圆弧完全位于边界内的 CIRCLE/ARC 直接复制为精确实体（弧按弧段判定，圆按整圆；椭圆/多边形边界按弧采样保守判定），其余 CIRCLE/ARC 采样为 64 弦线段近似并报 `drawing.detail_approx`；源 ELLIPSE（仅模型 XY 平面）完全位于边界内 → 精确 ELLIPSE，其余采样线段近似并计 `drawing.detail_approx`（非 XY 平面跳过）；源 SPLINE（XY 平面）完全位于边界内 → 精确 SPLINE，其余采样线段近似并计 `drawing.detail_approx`（非 XY 平面跳过）；源 Body3d 取精确 B-rep 去重边（同 DRAWVIEW 展开：placement、Line/Circle/Arc、Unsupported/Unavailable 不复制、无 display 回退，并追加 `drawing.view_body_unavailable`/`drawing.view_body_edges_skipped` 诊断（`DETAILVIEW:` 前缀））后按现有边界裁剪/精确复制/近似规则处理——体边 CIRCLE/ARC 在模型 XY 平面（法向 ±Z，−Z 弧换到 +Z 帧）照旧精确/采样；其它平面的体边 CIRCLE/ARC 按模型 XY 投影采样为折线段裁剪并计入 `drawing.detail_approx`（每条曲线计 1）；体 LINE 按 XY 投影裁剪，竖直边退化成零长度不复制；边界内 POINT；
  旋转矩形可用 POLY 表达），写 `DETAIL_<id>` 图层（边界 CIRCLE/四 LINE/逐边 LINE/精确 ELLIPSE + `DETAIL <letter>`
  标签：字母按本 sheet 上被 detail 视口拥有的 `DETAIL_` 复制图层数递增——仅计生成名 `DETAIL_<该层 id>`、全局可见、仅在其自身 detail 视口（非 index 0 基础视口）未冻结且该视口冻结配对 `DETAILMARK_<id+1>` 图层的层，用户自建同前缀图层即使可见/未冻结也不计，0 个已有 detail 图层→
  `DETAIL A`/父标记 `A`（首个 detail 逐字保持旧行为），1 个→`DETAIL B`/`B`，最多 26 个字母，用尽按
  `drawing.detail_letter` 拒绝且零写入；`drawing.detail_created` 诊断的标记行摘要按实际字母写 `A label`/`B label`
  （首个 detail 仍逐字 `A label`）；视图上限仍为 3 个 viewport，即本 sheet 最多 2 个 detail）并加 paper viewport，
  父视图在 `DETAILMARK_<n>` 图层写静态边界与同一字母 `A`/`B` 标签（圆弧/样条/自由手绘与
  自交边界、从侧视/剖视取局部、关联更新未实现）；`DRAWNOTE [BORDER [BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON]] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] [JUSTIFY LEFT|CENTER|RIGHT] [PADDING <mm>] [TEXT] <text>`
  写默认 3.5 mm 纸张 TEXT（layer 0、draw_order 800、一步撤销；可选 `HEIGHT <mm>` 有限且 `0 < h <= 1000`，
  文字 TEXT `height` 取该值，边框估宽 = 字符数 × h × 0.7 mm、top = y + h + padding，bottom = y - padding，left/right 随对齐与 padding 变化（缺省 padding 1.0 mm 时即旧值；`PADDING <mm>` 规则见下）；
  缺省 3.5 mm 时几何/诊断逐字同旧；可选 `LEADER <tx> <ty>` 在同事务写纸张 LINE 与
  两段 V 箭头，tip 落在目标点，draw_order 790/791/792，箭头长度 3.0 mm 不随 h 缩放；首词 `BORDER` 时在同事务写纸面边框（layer 0、draw_order 795）；`BORDER` 后首个 token（大小写不敏感）为 `BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON` 之一时消耗为边框样式；缺省、`BORDER` 与 `BORDER BOX` 都是旧 4 条矩形 LINE（bottom-left→bottom-right→top-right→top-left）且旧诊断 `with a rectangular border (4 paper lines)` 逐字不变；`BORDER` 后首个 token 非形状时保留旧坐标解析（非数字仍按 `drawing.note_position` 拒绝）；`CIRCLE` 写 1 个纸面 ELLIPSE（中心 `(cx,cy,0)`、normal +Z、长半轴取实际较长边使包围盒等于边框矩形且 ratio∈(0,1]、start 0、sweep TAU，诊断 `with a circular border (1 paper ellipse)`）；`TRIANGLE` 3 LINE 顶点 `(left,bottom)→(right,bottom)→(cx,top)→闭合`；`DIAMOND` 4 LINE `(cx,top)→(right,cy)→(cx,bottom)→(left,cy)→闭合`；`HEXAGON` 6 LINE `(left+0.25w,bottom)→(left+0.75w,bottom)→(right,cy)→(left+0.75w,top)→(left+0.25w,top)→(left,cy)→闭合`；`PENTAGON` 5 LINE `(cx,top)→(right,top-0.25h)→(left+0.8w,bottom)→(left+0.2w,bottom)→(left,top-0.25h)→闭合`（w=right-left、h=top-bottom）；所有顶点、椭圆中心与长轴在 ANGLE!=0 时绕 `(x,y)` 旋转，TEXT 仍在前、leader/箭头 790/791/792 与边框 795 的顺序及对象数按上述样式；`border` 为 false 时 `border_shape` 无效果（仍不写边框）；新形状诊断分别为 `with a triangular border (3 paper lines)`、`with a diamond border (4 paper lines)`、`with a hexagonal border (6 paper lines)`、`with a pentagonal border (5 paper lines)`；`HEIGHT` 与 `ANGLE` 均在坐标/LEADER 后、文本前作关键字，两者任意顺序、各至多一次（关键字大小写不敏感）；首个非关键字词开始文本；在可选 `HEIGHT`/`ANGLE` 解析结束后，若余下首个词为大小写不敏感的 `TEXT`，则消耗该词且其余全部 token 按原样连接为文本（文本可安全以 `HEIGHT`/`ANGLE`/`TEXT` 开头，`TEXT TEXT foo` → 文本 `TEXT foo`；`TEXT` 后无文本按 `drawing.note_empty` 拒绝；`TEXT` 只能出现在关键字之后、文本之前，文本内部 `TEXT` 不特殊；不写 `TEXT` 时旧解析/歧义/错误逐字不变；Note 面板 helper 对首词为 `HEIGHT`/`ANGLE`/`JUSTIFY`/`PADDING`/`TEXT` 的文本自动加 `TEXT ` 前缀，旧普通输出逐字不变；文本中的 `HEIGHT`/`ANGLE`/`JUSTIFY`/`PADDING` 保持文本）；`HEIGHT` 后必须为合法数值（有限且 `0 < h <= 1000`）否则 `drawing.note_height`，`ANGLE` 后必须为任意有限度数值（含负/0/大数，`0` 等同未给）否则 `drawing.note_angle`；可选 `JUSTIFY <LEFT|CENTER|RIGHT>`（关键字与值均大小写不敏感，与 `HEIGHT`/`ANGLE` 任意顺序、各至多一次；仅接受 LEFT/CENTER/RIGHT，其它值按 `drawing.note_justify` 拒绝，缺值/重复 `JUSTIFY` 按 `drawing.note_argument` 拒绝；`JUSTIFY` 后在关键字位置继续解析后续关键字/`TEXT`，以 `JUSTIFY` 开头的文本用 `TEXT` 前缀）；可选 `PADDING <mm>`（关键字大小写不敏感，与 `HEIGHT`/`ANGLE`/`JUSTIFY` 任意顺序、各至多一次；值为有限数 `0 <= padding <= 1000`，超出/非数按 `drawing.note_padding` 拒绝，缺值/重复 `PADDING` 按 `drawing.note_argument` 拒绝；`PADDING` 后在关键字位置继续解析后续关键字/`TEXT`，以 `PADDING` 开头的文本用 `TEXT` 前缀；缺省 1.0 mm 时旧几何逐字不变）；重复关键字按 `drawing.note_argument` 拒绝；解析拆到 `drawnote_argument.rs`；存 `rotation = deg.to_radians()`，不做归一化；TEXT `h_align` 取对齐（缺省/LEFT=`Left`，CENTER=`Center`，RIGHT=`Right`），文字插入点 `(x,y)` 不变；`BORDER` 未旋转边框左右随对齐：LEFT `left=x-padding, right=x+width+padding`（padding 缺省 1.0 时即旧值），CENTER `left=x-width/2-padding, right=x+width/2+padding`，RIGHT `left=x-width-padding, right=x+padding`（width=字符数×h×0.7、bottom=y-padding、top=y+h+padding；padding 为 `PADDING <mm>` 输入，缺省 1.0，`PADDING 0` 贴边；无 BORDER 时 padding 不影响写入），`JUSTIFY LEFT` 显式与省略逐字同旧；`TEXT` 与 `BORDER` 边框共用该角度：边框仍按未旋转文字框估算（字符数 × h × 0.7 mm 宽、top = y + h + padding、padding 缺省 1.0 mm），四角点 `[(left,bottom),(right,bottom),(right,top),(left,top)]` 在 `angle != 0` 时逐点相对注释起点 `(x,y)` 旋转 `angle.to_radians()` 后按底边左→右、右边下→上、顶边右→左、左边上→下顺序连成 4 条 LINE（layer 0、draw_order 795、同事务同对象顺序），`ANGLE 0`/未给时保持原轴对齐几何与诊断逐字不变；LEADER LINE/两段 V 箭头保持轴对齐、纸面坐标不变；诊断消息不因 ANGLE 改变（`DRAWNOTE: wrote a {height} mm paper annotation ...`，默认仍 `3.5 mm`）；Drawing 托盘的 Note 面板新增“旋转角度（度，可选）”输入与“文本对齐”下拉（默认/左/中/右，默认空=不输出 `JUSTIFY`；后者 i18n 5 键 `drawing.note_panel.justify`/`justify_default`/`justify_left`/`justify_center`/`justify_right`；默认空，空/0 等同不旋转，任意有限角度经 `ANGLE <deg>` 同时旋转文字与边框；helper `drawNoteCommand` 第 9 可选参数输出 canonical `JUSTIFY LEFT|CENTER|RIGHT` 于 `ANGLE` 之后、`TEXT` 前缀之前，第 10 可选参数 `padding`（空省略，trim 后有限且 `0<=p<=1000` 输出 canonical `PADDING <number>` 于 `JUSTIFY` 之后、`TEXT` 前缀之前，非法返回 null 且不派发），Note 面板新增“边框内边距（mm，可选）”输入（默认空，i18n 键 `drawing.note_panel.padding`）与“边框样式”下拉（默认/Box/Circle/Triangle/Hexagon/Diamond/Pentagon，空=旧输出，仅新增 i18n 键 `drawing.note_panel.border_style`，六个样式标签复用 `drawing.balloon.shape.box|circle|triangle|hexagon|diamond|pentagon`，默认项复用 `drawing.note_panel.justify_default`；选择样式会勾选边框，取消边框会清空样式），helper `drawNoteCommand` 第 11 可选参数 `borderShape`（空或 `BOX` 输出旧 `DRAWNOTE BORDER` 逐字不变，其余输出 canonical `DRAWNOTE BORDER <UPPER>`，非法样式或未勾选边框却给样式返回 null 且不派发）；非法角度/对齐本地按通用 `drawing.note_panel.invalid` 提示且不派发）；遮罩/符号/关联仍未实现）；
  `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]`
  写静态纸张气泡（`SHAPE` 共 14 项；默认半径 5 mm 圆；方形 4 条、三角形 3 条、六边形 6 条、菱形 4 条 LINE 轮廓，顶点均在半径 5 mm 圆上，
  菱形顶点 `(x+R,y)/(x,y+R)/(x−R,y)/(x,y−R)`；旗形 5 条 LINE 轮廓，顶点
  `(x−R,y−R)→(x+R,y−R)→(x+0.55R,y)→(x+R,y+R)→(x−R,y+R)` 闭合，右侧燕尾内凹；
  五边形 5 条 LINE 轮廓，顶点依次为 `(x,y+R)`（90°）、162°、234°、306°、18°（正五边形、尖顶向上、半径 5 mm）；
  三角旗形（Flag - Triangle）3 条 LINE 轮廓，顶点 `(x−R,y−R)→(x+R,y)→(x−R,y+R)` 闭合（向右指、R=5 mm）；
  圆形分线（Circular Split Line）写半径 5 mm 的 `AcDbCircle` 加一条穿过圆心的水平直径 `LINE` `(x−R,y)→(x+R,y)`
  （无 leader 共 1 圆 + 1 直径线 + 居中文字 3 个对象，有 leader 时再加 LINE 811/两段 V 箭头 812/813 共 6 个；圆与直径线、文字同为 layer 0/Paper/draw_order 810）；
  方框（Box）4 条 LINE 轮廓，顶点 `(x−R,y−R/2)→(x+R,y−R/2)→(x+R,y+R/2)→(x−R,y+R/2)` 闭合（矩形：中心 `(x, y)`、半宽 R=5 mm、半高 R/2=2.5 mm；无 leader 共 4 线 + 居中文字 5 个对象，有 leader 时再加 LINE 811/两段 V 箭头 812/813 共 8 个；轮廓与文字同为 layer 0/Paper/draw_order 810）；
  方形分线（Square Split Line）与方形同几何（轴对齐、半边长 R/√2，R=5 mm），写 4 条闭合 LINE 轮廓 + 一条穿过中心的水平分割 LINE `(x−R/√2,y)→(x+R/√2,y)`（无 leader 共 4 轮廓线 + 1 分割线 + 居中文字 6 个对象，有 leader 时再加 LINE 811/两段 V 箭头 812/813 共 9 个；全部 layer 0/Paper/draw_order 810；leader rim 同方形）；
  方形圆检验（Square Circle Inspection）与方形同几何（轴对齐、半边长 R/√2，R=5 mm），写 4 条闭合 LINE 轮廓 + 圆心 `(x,y)`、半径 R/√2 的内切圆 `AcDbCircle` + 居中文字（对象顺序 4 轮廓 LINE→圆→TEXT；无 leader 共 4 轮廓线 + 1 圆 + 居中文字 6 个对象，有 leader 时再加 LINE 811/两段 V 箭头 812/813 共 9 个；全部 layer 0/Paper/draw_order 810；leader rim 为内切圆半径 R/√2，`(x+R/√2·ux, y+R/√2·uy)`）；
  无边框（None）只写居中 item TEXT（height 3.0 mm，layer 0/Paper/draw_order 810），无 leader 共 1 个对象、有 leader 再加 LINE 811/两段 V 箭头 812/813 共 4 个；
  下划线（Underline）先写一条文本下方水平下划线 LINE `(x−half_w,y−half_h)→(x+half_w,y−half_h)` 再写居中 TEXT（LINE→TEXT 顺序，全部 layer 0/Paper/draw_order 810），无 leader 共 2 个对象、有 leader 时再加 LINE 811/两段 V 箭头 812/813 共 5 个；
  None/Underline 的 leader rim 为不可见文本外接框 `half_w = max(1.0, digits×3.0×0.7/2 + 1.0)`、`half_h = 3.0/2 + 1.0 = 2.5`（digits = item 十进制位数），框顶点 `(x±half_w,y±half_h)` 逐边求交取最近正交点；
  方形轴对齐、三角形尖顶向上、六边形平顶；文字居中不变；leader 仍为 LINE + 两段 V 箭头，起点落在轮廓边界（圆形分线取半径 R=5 的圆 rim，方形圆检验取半径 R/√2 的内切圆 rim），
  正多边形（含方形分线）取射线与轮廓边的精确公式、旗形/三角旗形/方框/文本外接框逐边求交取最近正交点；`SHAPE CIRCLE` 等同默认；关联 BOM 与符号库仍未实现）；
  可选 `SIZE TIGHT|<mm>`（关键字大小写不敏感，与 `LEADER`/`SHAPE` 任意顺序、各至多一次；值 `TIGHT` 大小写不敏感或有限数 `0 < size <= 1000`，单位 mm = 气泡外形直径；非数/≤0/>1000 按新 `drawing.balloon_size` 拒绝，缺值/重复 `SIZE` 与未知 token 仍按旧 `drawing.balloon_argument`；不写 `SIZE` 时旧几何、错误与诊断逐字不变）；
  半径规则：`SIZE <mm>` → `R = mm/2`（`SIZE 10` 等同默认 5 mm）；`SIZE TIGHT` → `R = max(2.5, digits×3.0×0.7/2 + 1.0)`（`digits = item` 十进制位数，1 位 2.5、2 位 3.1、3 位 4.15 mm）；所有轮廓形状（`CIRCLE`/`SQUARE`/`BOX`/`SQUARE_CIRCLE_INSPECTION`/分线等）与 leader rim 共用同一 R（Box 半宽 R/半高 R/2、Inspection 内切圆 R/√2、split 按既有公式），顶点顺序/对象顺序/draw_order 不变；`NONE`/`UNDERLINE` 接受并校验 `SIZE` 但几何无效果（仍用既有文本外接框与下划线公式）；无 `SIZE`（及 `SIZE 10`）的诊断逐字不变，轮廓诊断的半径写实际 R（如 `6.25 mm`）；
  前端 `SymbolsPanel` 新增“气泡大小（TIGHT 或 mm，可选）”文本输入（默认空=不输出 `SIZE`，i18n 键 `drawing.symbols.balloon_size`，zh `气泡大小（TIGHT 或 mm，可选）`/en `Balloon size (TIGHT or mm, optional)`），`balloonCommand` 第 7 可选参数 `size`（空/空白省略；`tight` 大小写不敏感 → `SIZE TIGHT`；有限数 `0 < size <= 1000` → canonical `SIZE <number>`，位于 `LEADER`/`SHAPE` 之后；非法返回 `null` 不派发），`argument-extras-grammar.ts` 的 `isBalloonArgument` 同步 `SIZE` 谓词；旧输出逐字不变；
  `BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT] [SPACING <mm>] [SHAPE ...] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`
  是 `BALLOON` 的成组/堆叠序号形式（SolidWorks Stacked Balloons 的命令行等价；新命令 ID `CommandId::BalloonStack`，命令 ID 计数 36→37/100；无新 schema/minor/归档字段）：
  两个有限纸张坐标后跟 1..64 个正整数 item（允许重复；空/超 64 个按 `drawing.balloonstack_argument`、item 0/非整数按 `drawing.balloon_item`、坐标非有限按 `drawing.symbol_position`）；可选关键字大小写不敏感、任意顺序、各至多一次：
  `DIRECTION` 取 `UP|DOWN|LEFT|RIGHT`（缺省 UP；向量 `UP=(0,1)`/`DOWN=(0,-1)`/`LEFT=(-1,0)`/`RIGHT=(1,0)`），`SPACING` 为气球边缘间隙（mm，有限且 `0 <= spacing <= 1000`，缺省 2.0；非法按 `drawing.balloonstack_spacing`），`SHAPE` 复用 `BALLOON` 的 14 种形状词（缺省 Circle），
  `SIZE` 复用 `BALLOON` 的 `TIGHT|<mm>` 规则（缺省 5 mm 半径；非法按 `drawing.balloon_size`），
  `LEADER` 后必须恰有 `2*items.len()` 个有限目标坐标（按 item 顺序每项一对；数量不足/多余/非有限按 `drawing.balloonstack_argument`）；未知/重复/缺值/非法关键字按 `drawing.balloonstack_argument` 零写入；
  半径 `radius_i = balloon_radius(size, item_i)`（与 `BALLOON` 同：TIGHT 按 item 位数，Fixed 取 `mm/2`；`None`/`Underline` 的几何仍按旧文本盒/下划线，但 stack 间距仍用该半径）；中心 `center_0=(x,y)`、`center_i=center_{i-1}+dir*(radius_{i-1}+radius_i+spacing)`，所有中心/最终坐标必须有限（溢出/非有限按 `drawing.symbol_position` 零写入）；
  每项复用 `write_balloon_shape`（形状/文本、layer 0、`Paper(layout)`、z=0、`draw_order 810`），给出 `LEADER` 时每项复用 `balloon_leader_rim`+`push_leader`（LINE 811、两段 V 箭头 812/813，rim 按形状与 `radius_i`/文本盒规则）；实体顺序严格按 items：每项先形状行再 leader 行；同一事务调用 `commit_symbol_entities(..., "balloonstack", &entities)`（revision+1、一步撤销/重做）；仅活动纸张，无纸面/布局不存在按 `drawing.no_sheet`、缺 layer 0 按 `drawing.missing_layer`；失败全部零写入/无 revision；
  成功诊断新码 `drawing.balloon_stack_created`，消息 `BALLOONSTACK: wrote <n> stacked balloon[s] for items <a>, <b>, <c> from (<x> , <y>) going <DIRECTION> with <spacing> mm gaps; associative BOM links and a symbol library are NOT IMPLEMENTED`；旧 `BALLOON` 语法/错误/几何/诊断逐字不变；
  解析在 `cad-ui-core` `parse_balloonstack_argument`（`argument_table` 的 `BALLOONSTACK` selector、`argument_command` 臂、`command_table/base.rs` 行）；前端 `argument-extras-grammar.ts` 的 `isBalloonStackArgument`、`ARGUMENT_COMMANDS.BALLOONSTACK`、`catalog-draw-annotate.ts` 行（`draw.kind.balloonstack`，zh `成组序号`/en `Stacked Balloons`，i18n 11127→11128）、`command-domains.ts` mechanical 专属集合与 `helpers-host-names-a.ts` 镜像同步；`SymbolsPanel` 已提供 Stacked Balloons（成组序号）工具区（X/Y、items、方向、间距、形状、尺寸、可选逐项引线目标，经 `balloonStackCommand` 构造并经现有 `cad_command` 通道派发 `BALLOONSTACK`），Drawing/Markup 页签的“成组序号”按钮通过 `drawingBalloonStack` shell action 打开 `drawing.symbols` 并过滤到 `balloon_stack` 工具区，i18n 新增 `drawing.balloon_stack.*` 键（11128→11138）；
  `WELDCUTLIST x y` /
  `SHEETLIST x y` / `MATLIST x y` 写静态 paper 表格（焊件切割清单/图纸索引/材料表，材料表含
  MATERIAL/COLOR/TRANSPARENCY/TEXTURE 列），各占
  900/910/920 `draw_order` 带、重跑只替换自己的旧表、一次事务/一步撤销；Drawing Tables 托盘面板
  输入 paper X/Y 后派发这三条；`MATLISTEXPORT <path.csv>` / `SHEETLISTEXPORT <path.csv>` 把材料清单/图纸清单按纸面表同列
  （MATERIAL/COLOR/TRANSPARENCY/TEXTURE；SHEET/NAME/ENTITIES/FORMAT）按 RFC 4180 写成 CSV（经宿主
  user-named-file 通道；无文件系统按 `unsupported-runtime: matlist-export` / `sheetlist-export` 拒绝；不修改图纸），
  Drawing Tables 面板的同一路径输入也派发这两条；`REVISIONTABLEEXPORT <path.csv>` 把文档修订行按纸面
  `REVISIONTABLE` 同列（`REV`/`DESCRIPTION`，任一行带 `DATE`/`APPROVED` 明细时为四列）按 RFC 4180 写成 CSV
  （经宿主 user-named-file 通道；无文件系统按 `unsupported-runtime: revision-table-export` 拒绝；不修改图纸），
  Drawing Tables 面板的同一路径输入也派发它；`NEWSHEET [<format>]` 追加图纸（默认 A4）并切换；
  `MAKEDRAWING [<format>]`/`NEWSHEET [<format>]`/`SHEETFORMAT <format> [ALL]` 的 `<format>` 为
  `A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E`（ANSI_A 279.4×215.9、ANSI_B 431.8×279.4、
  ANSI_C 558.8×431.8、ANSI_D 863.6×558.8、ANSI_E 1117.6×863.6 mm，横向精确值；token 大小写不敏感；
  模板按宽度/高度通用生成，标题块仍为确定性 120×38 mm（左边界 w-130、右 w-10、分格
  x=w-130+63 与 y=29/48）；旧 A4–A0 尺寸/模板坐标/诊断不变）（`MAKEDRAWING`/`NEWSHEET`/`SPACE`/
  `LAYOUT SET`/`LAYOUTMERGE` 切到活动图纸以及纸面上的 `FIT`/`ZOOM EXTENTS` 在视图原为 3D 时都进入
  2D 平面并框住图纸；模型空间 3D 的 `FIT` 只重框、保持 3D），
  Drawing 托盘的图纸行还用既有 `LAYOUT RENAME|COPY|DELETE` 重命名/复制/删除（删除二次确认；最后一张由
  `layout.last_layout` 拒绝），空 BOM 面板提供真实 `DRAWBOM` 插入按钮
  （BOM 行集/列模板按 sheet 保存，`SECTION_*`/`DETAIL_*`/`VIEW_*` 副本图层只在所属图纸可见）；
  Drawing 选项卡与 Insert > Model View 打开 **View Palette** 托盘：标准视图按钮分派既有
  `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD`（`view.iso`/`view.dimetric`/
  `view.trimetric` tile 复用 `viewIsometric` 图标与 `view.standard.isometric`/`view.standard.dimetric`/
  `view.standard.trimetric` 键；ribbon 只保留既有 `mechanical.projected_iso` 按钮，不加二轴测/三轴测按钮），导入源视图按
  `VIEW RESTORE`/`VIEWSOURCE` 打开；**没有拖放定位**，视图落位仍是宿主固定布局。View Palette 托盘有
  “视图比例”（默认 1，有限且 `0 < k <= 1000`）与“旋转角度（度，可选）”（任意有限数字，空/0 等同未给）两个输入；
  非法比例/旋转分别本地提示且不派发；按钮据此分派 `DRAWVIEW <方向> [SCALE <k>] [ROTATE <deg>]`
  （空/未给不输出对应选项；canonical 顺序 SCALE 先、ROTATE 后）；`STANDARD` + 非空旋转不在前端拦截，
  由宿主按 `drawing.view_rotate` 拒绝（`ROTATE 0` 等同未给）；旋转仅作用于请求方向的投影副本、`VIEW_TOP`
  与左侧 viewport 不动。Drawing 页签的“剖面视图”/“局部视图”按钮（`mechanical.section_view`/`mechanical.detail_view`，图标 `cut`/`zoomIn`，位于标准三视图之后、View Palette 之前）打开已有 Section/Detail 托盘面板（面板分别派发 `SECTIONVIEW ...`/`DETAILVIEW ...`，坐标/角度/缩放/图案等参数由面板输入并校验；面板自身不新增命令 ID），两条命令仍可在命令行直接使用。Drawing 页签的“注释”面板含“图纸注释”与“零件序号”按钮（`mechanical.drawing_note`/`mechanical.drawing_balloon`，图标 `pencil`/`circle`，位于 `drawing_symbols` 总行之前），分别打开已有 Note 托盘面板（面板派发 `DRAWNOTE`）与 Symbols 面板的 Balloon 工具区（面板派发 `BALLOON`）；两行复用 Markup 行的既有 action token 与标签/图标，无新命令 ID/i18n 键。第 293 轮补齐注释面板的“基准要素”/“几何公差”/“表面粗糙度”/“孔标注”/“焊接符号”按钮（`mechanical.drawing_datum_feature`/`mechanical.drawing_geom_tol`/`mechanical.drawing_surface_finish`/`mechanical.drawing_hole_callout`/`mechanical.drawing_weld_symbol`，图标 `axes`/`check`/`check`/`pencil`/`hatch`，位于 `drawing_balloon` 之后、`drawing_symbols` 总行之前），分别打开 Symbols 面板的对应工具区（只显示该工具区）；复用 Markup 行的既有 action token 与标签/图标（焊接符号保留既有 `hintKey`），无新命令 ID/i18n 键。FeatureManager
  特征行右键菜单提供
  编辑特征（载入 order/当前值到编辑条，仍由 Rebuild 提交 `FEATUREEDIT`）、抑制/解除抑制/回滚/恢复
  （真实 `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/`ROLLBACK`/`ROLLFORWARD`）以及删除特征
  （真实 `FEATUREDELETE <order>`；特征菜单/上下文工具栏先打开确认模态，确认后才分发，
  拒绝/undo 由宿主负责）；真实的删除/重排命令
  `FEATUREDELETE`/`FEATUREREORDER` 也在 Feature History 托盘面板；双击特征行执行同一编辑载入。
  `cad2d` 是 ribbon，四个域共用应用级全局命令行。只有**未知
  token** 回退到 `cad2d` 界面（`renderedDomain()`），画面顶部提示条命名该 token，文档域值与数据
  不变；不得把参考软件的原生工具摆成可点假按钮。域界面与切换器只显示中性域名，**不显示所参照的
  商业软件名**（没有 `domain.reference.*` 文案）。插件公开面是 `@yacr/plugin-api` 的
  `api.ui.register`（声明式贡献 + 字面标签 + `deactivate` 自动卸载，client-local 无描述符行）；
  宿主侧落到 `registerPluginUi` 同一合并路径，命令仍过共享准入。
  有文档时切域写文档（`cad_set_application_domain`），无文档只预览；命令可用性
  仍由文档能力决定，profile 只决定摆放与主题（`html[data-domain]` 取 `renderedDomain`）。
  `DOMAIN` 是 **chrome-local**：裸命令开切换器、`DOMAIN <id>` 写文档或预览（无 router 命令）；
  `cad2d` 的参考面板只接线已实现命令（视口/坐标/内容/注释缩放），无实现的参考面板保持 `pending`。
  BIM 视图用 typed `cad_set_view`（绝对 eye/target/up/projection 或宿主按活动空间拟合的
  `overview`/`plan`/四立面），BIM“视图”面板的 6 个预设走它；`dom-canvas` 现在声明
  `hostProfile.orbit=true`（`cad_set_view`/`cad_standard_view`/`cad_orbit` 由 wasm 会话执行），
  3D 预设与 `plan`（2D）都可用；运行时视觉证据仍 NOT VERIFIED。插件 API 不暴露相机。
- 移动端不是第二套 UI：同一 React 树，只按宽度切换。单源是
  `src/layout/layout-mode.ts` 的 `MOBILE_MAX_WIDTH = 1024`（含端点）。
- 三份产物**不得互相覆盖**：桌面 `apps/desktop-ui/dist`、Web `apps/app-web/dist-ui`、
  Android `apps/app-android/dist`（分别由 `npm run build`、`scripts/build-web-ui.sh`、
  `scripts/build-android-ui.sh` 生成）。`scripts/build-web.sh` 写的 `apps/app-web/dist` 是另一份
  独立 harness 产物，也不要覆盖。
- **wasm 连接器集在桌面与 web 之间分岔**（2026-11-22，不是同一份构建；Linux X11/XWayland 于
  2026-12-15 回到 `native-below`，此表保留 `full` 桌面 `dom-canvas` 历史构建产物）：

  | 载体 | 产出目录 | 构建 | 连接器 |
  |---|---|---|---|
  | 桌面 `dom-canvas`（历史；原 Linux X11/XWayland Tauri WebView，2026-10-24..2026-12-15） | `apps/desktop-ui/public/canvas/` | `scripts/build-canvas-wasm.sh`（默认 `desktop`）→ `yacr_build_app_web_wasm full` | **全部格式**（历史） |
  | Web（`apps/app-web/dist/pkg`，`web-smoke` 的 harness） | `apps/app-web/web/pkg` + `dist/pkg` | `scripts/build-web.sh` → `yacr_build_app_web_wasm slim`（`--no-default-features --features viewer`） | **只读查看器**：DWG/DXF + `.ymodel` 打开 |
  | Web（Pages 站点实际加载的模块） | `apps/app-web/dist-ui/canvas/` | `scripts/build-web-ui.sh` 在 Vite 之后调 `scripts/build-canvas-wasm.sh web-ui` | **只读查看器**：DWG/DXF + `.ymodel` 打开 |

  两种连接器集都经 `scripts/lib/wasm-toolchain.sh`；`slim` 额外强制 `cargo tree` 泄漏守卫（拒绝
  `formats-*` 与 `cad-ui-core`/`cad-host`/`cad-engine`/`cad-kernel-manifold`）、20 MiB
  预算与 25 MiB 上限；`full` 只受 25 MiB 发布上限约束。**不要**把 `public/canvas` 当 web 的模块来源，也不要让
  `build-web-ui.sh` 写 `public/canvas` —— 否则桌面载体静默降级成 DWG/DXF。

## i18n（文案唯一权威）

- 唯一目录 `crates/cad-ui-core/i18n/{zh-CN,en}.json`，键集必须一致；React TS/TSX 与 Rust UI
  不得硬编码中文（`scripts/check-i18n.py`）。
- **机械规则**：在 `crates/cad-app/src/selection.rs` 新增 `PropertyRow::new("<key>")` 时，必须同时补
  两个 i18n 文件的 `properties.row.<key>` **和**
  `apps/desktop-ui/src/properties/property-labels.ts` 的 `propertyRowLabel` 分支；否则
  `apps/desktop-ui/test/properties.test.ts` 失败。
- `crates/cad-app` 仍有**冻结的用户可见中文债务**（`crates/cad-app/src/tests/cjk_baseline.rs`）：
  只禁止增长，不是已合规；新代码不得沿用。

## 平台状态（勿过度承诺）

**平台边界的唯一汇总处是本表与 `docs/compatibility.md`；UI、落地页与发行说明只保留状态标签，不复制
表格里的免责描述。**

| 载体 / 平台 | 实现与证据边界 |
|---|---|
| Linux `app-linux`（`yacr`） | **主开发目标 / 运行证据最完整**。原生 Wayland（app-owned `wl_subsurface`）与 X11/XWayland（app-owned managed 无装饰顶层 CAD 窗口排在透明 GTK/WebView 之下，见 ADR-0120）均为 `native-below`；X11 的 WebKit 子窗口绘制前清透明（`Operator::Source`）。只有 GNOME/Mutter + Quadro P620 + `scale=1` 的有界运行/截图证据（X11= XWayland，非独立 Xorg；其它 WM/合成器、真机输入、性能 NOT VERIFIED）。`dom-canvas` 保留给 Web |
| Windows `app-windows`（`yacr-windows`） | 真实 Tauri/WebView2 + Win32 child HWND，`native-below`；`.ymodel` 保存/打开已接线（COM `IFileSaveDialog` + 临时文件→`ReplaceFileW` 原子替换 + `.bak` + `%APPDATA%\yacr\recovery` 恢复快照）；**当前证据**为编译门禁（含 `--target x86_64-pc-windows-msvc` 类型检查）+ Wine 拒绝合同（缺 WebView2 → 退出码 5）；真实 Windows 运行/对话框/NTFS `.bak` **NOT VERIFIED**（PENDING user real-Windows spike）；网格内核已注入，仅跨目标编译证据、运行时 **NOT VERIFIED** |
| macOS `app-macos`（`yacr-macos`） | 真实 Tauri/WKWebView + CAD 子 `NSView`（Metal），`native-below`；`.ymodel` 保存/打开已接线（`NSSavePanel` + 临时文件→`rename` 原子替换 + `.bak` + `~/Library/Application Support/yacr/recovery`）；**当前证据**为编译/类型检查（mac target，AppKit 调用经桩编译器校验）；真实 macOS 运行/面板点击/APFS `.bak`/层序/DPI/像素一律 **NOT VERIFIED**；网格内核已注入，仅跨目标编译证据、运行时 **NOT VERIFIED** |
| iOS `app-ios` | Tauri 2 WKWebView + 原生 `native-below` CAD 载体（Metal 子 `UIView` 在 WKWebView 之下；原生 `CadSession` 持有 `cad-db`，wasm 不实例化）。**当前证据**：`ios.yml` 在 `macos-latest` 上用 `tauri ios build --no-sign`（内部禁用签名 `xcodebuild archive`）产出**未签名 `.ipa`**（workflow artifact；本机未运行），Linux 上 `cargo test -p app-ios`（35 passed）与 `aarch64-apple-ios` 类型检查（fake cc/SDK，非构建/链接）；`.github/workflows/ios.yml` 每次 push/手动触发，`ios-ui`(ubuntu) + `ios-unsigned`(macOS)。真实设备运行/安装、Metal present、透明合成、UIDocumentPicker、Files 落盘、DPI/旋转、性能全部 **NOT VERIFIED**；未签名 IPA 需用户自行重签/侧载，不能直接安装。详见 `docs/ios-app.md` |
| Android `app-android` | 真实 Tauri WebView + 原生 `CadSession` + Vulkan `SurfaceView`，`native-below`，wasm 会话**不实例化**。SAF 打开 + **`.ymodel` 保存/打开已接线**（SAF 写非原子；`.bak` 仅在 provider 支持时创建，否则 `save.no_backup`），其它格式走 `EXPORT`；恢复快照装在 `filesDir/recovery`。维护者已侧载 APK 并运行成功（2026-11-08，非 CI 验收）；上述新链路只有编译/契约证据，设备运行 NOT VERIFIED；设备/真实 GPU/像素的正式验收仍 **NOT VERIFIED**；网格内核已注入，仅跨目标编译/契约证据、设备运行时 **NOT VERIFIED** |
| Web `app-web` | **wasm 只读查看器**（`viewer` feature；`apps/app-web/src/viewer/`，不链接 `CadSession`/命令路由器/`cad-host`/`cad-engine`/网格内核）。上传 `.ymodel`（`ZipDocumentStore` 解码，不走 importer）/ DWG / DXF；显示场景、平移/缩放/FIT、点击选择和只读属性面板；Ribbon/命令行/编辑/保存/导出全部不提供（`hostProfile.readOnly:true`，`cad_command` 的编辑名按 `unsupported-runtime` 拒绝）。只读命令词表只有 `FIT`/`ZOOMIN`/`ZOOMOUT`（以及清选择的 `CANCEL`）；`cad_fonts`/`set_font_package`/`apply_font_package` 保留懒字体加载。2026-12-15 本机 `build-canvas-wasm.sh web-ui` 产物 **8,980,386 B**（旧 15,817,757 B，wasm-opt -Oz），`cargo test -p app-web --no-default-features --features viewer` 46 passed；无头 Chromium+SwiftShader 实测打开四线夹具、缩放、选中 LINE 显示只读属性、无 console/page 错误（`docs/validation-web-readonly-viewer-2026-12-15.md`）。运行时边界：仅合成 fixture 与软件渲染，真实 GPU/大图/`.ymodel` 浏览器打开/字体包/CDN 与跨浏览器矩阵 **NOT VERIFIED**；native host target 仍是显式 NOT IMPLEMENTED 空壳 |
| CLI `cad-cli-tools` | 保留，headless 开图/出图（PNG/SVG/PDF） |

`ymodel` 原生读写的载体状态：**Linux、Android、Windows、macOS 已接线**（Linux：`apps/app-linux/src/ymodel_archive.rs`
→ `CadSession::set_document_archive`；Android：`apps/app-android/src-tauri/src/ymodel_archive.rs` + SAF 写入 +
`filesDir/recovery` 恢复快照；Windows：`apps/app-windows/src/ymodel_archive.rs` + COM 保存对话框 + `%APPDATA%` 恢复；macOS：
`apps/app-macos/src/ymodel_archive.rs` + `NSSavePanel` + Application Support 恢复）；Web 只读查看器仅**打开** `.ymodel`
（`apps/app-web/src/viewer/document.rs` 用 `ZipDocumentStore` 解码为查看数据库），无保存/导出/内嵌资源采集。
Android 的 SAF 写入**不是原子替换**：
上一版副本只在 provider 支持创建同名 `.bak` 文档时才有，否则成功覆盖后以 `save.no_backup` 明示。

外部资源打包（ADR-0040，`document.json.embed_resources` → `resources/{font,xref,image}/<key>`）
随 `.ymodel` 保存生效（Linux 完整；Android 的采集受限于文件系统解析——SAF 来源的图片/参照按"未找到"
记录，不假装已打包），资源使 `FORMAT_MINOR` 升到 **5**；BIM 语义（元素行可选 `bim` 块 +
`tables/bim-definitions.json`，ADR-0042）再升到 **6**，多对多关系的 `tables/bim-relations.json`
再升到 **7**，写入按文档取 **7/5/4**（有 BIM → 7；只有资源 → 5；否则 → 4；**minor 6 只读**）。字体目录设置与
目录选择器只在 `native-below` 可用：`dom-canvas`（Web；历史 X11/XWayland）读不到本地目录，
行渲染为不可用、写设置按 `unsupported-runtime: fontsDir` 拒绝——**不得**按 `--fonts-dir` 静默生效。
真实跨机自包含、字体度量一致性、portal 目录选择器交互均 **NOT VERIFIED**。

平台打包脚本与 5 个 release job 自 2026-11-01 起按 React/Tauri 宿主重新启用：仅 `v*` tag / 手工
`workflow_dispatch` 运行，只上传 workflow artifact，**不签名、不公证、不接触商店凭据**。
`publish-release.yml` 是 GitHub Release 的唯一发布入口（手工把指定 run 的 5 个 artifact 附到
tag 的 Release）；`web-deploy` 也只在该事件下把 `apps/app-web/dist-ui` 发布到
`https://yacr-examples.pages.dev`。
打包或发布成功都不是运行、GPU、像素或真机验收，也不要写“某平台已验收”。

`README.md` 的平台段仍有历史残留（例如 Windows/Web 的旧状态），平台判断以本表、`docs/*-app.md`、
`docs/compatibility.md` 与实际代码为准。

## 提交纪律（已发生两次）

后台 specialist lane 仍在写工作树时**禁止** `git add -A` / `git add .`。提交前：①
`git status --porcelain` 逐项核对都属于本轮改动；②按**显式路径**暂存；③门禁命令显式检查退出码。
已发生：`git add -A` 扫入他人半成品；`clippy | tail -1` 把失败吞成“通过”。

推送前必须确保 `plugins/tch` 的 gitlink commit 已在 `tangent-ts` 远端发布、`plugins/ai-agent` 的
gitlink commit 已在 `yacr-ai-agent` 远端发布，否则 CI 全部 job 在 `actions/checkout` 失败
（`upload-pack: not our ref`）。一次性安装本地钩子
`git config core.hooksPath .githooks`（`scripts/pre-push-submodules.py`，fail-closed），细节见
`docs/ci.md` §子模块推送契约。

## 文档索引（按需读）

`docs/architecture.md`（边界/不变量）、`docs/core-invariants.md`、`docs/handoff-archive/`（逐轮交接，
按月份分文件并带条目索引；新条目追加到当月文件，截至 2026-11-17 的 `docs/handoff.md` 内容已整体迁入）、
`docs/compatibility.md`（能力表）、`docs/mechanical-command-target.md`（机械 +100 真实命令目标与进度）、
`docs/ymodel/`（`.ymodel` 格式英文主页；中文见
`docs/ymodel/zh-CN/`）、`docs/dgn.md`（DGN V7/V8 导入边界）、
`docs/3d-solidcore-and-mesh-import.md`（solidcore 接入收益、代码改动与 SKP/STL 映射）、
`docs/testing-dwg.md`、`docs/react-linux-app.md`、
`docs/android-host.md`、`docs/ios-app.md`、`docs/windows-app.md`、`docs/macos-app.md`、`docs/xref.md`、`docs/ci.md`
（部分历史条目已过期，以 workflow 与实际代码为准）、`docs/adr/`（0010、0017–0027）。
`docs/linux-app.md`、`docs/verify-ui.md` 与旧宿主验证记录是历史材料，不得作为当前证据。
发行说明按 `docs/release-notes/TEMPLATE.md` 写：只列用户可见变化，证据边界文末一句带过。
**GitHub Release 的更新介绍必须是英文**：正文单独维护在 `docs/release-notes/en/<version>.md`
（`build-landing-changelog.py` 只扫描 `docs/release-notes/` 顶层的 `v*.md`，`en/` 子目录不会
进入落地页 changelog），`publish-release.yml` 的 `notes_file` 指向该英文文件；
`docs/release-notes/<version>.md` 仍是落地页使用的中英双语源，两份内容必须一致。
