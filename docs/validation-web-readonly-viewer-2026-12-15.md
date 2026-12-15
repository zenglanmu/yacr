# Web 只读查看器（2026-12-15）

本轮把部署到浏览器的 `apps/app-web` 从完整 `CadSession` 命令会话收敛为**只读查看器**：
`viewer` feature（`--no-default-features --features viewer`）只解码 `.ymodel` / DWG / DXF、
构建并呈现显示场景、支持平移/缩放/FIT/点选和只读属性面板。Ribbon/命令行/编辑/保存/导出及
`cad-ui-core` / `cad-host` / `cad-engine` / `cad-kernel-manifold` 不进入该 wasm 构建。

## 改动范围（源码）

- `apps/app-web/src/viewer/`：目标无关的 `document`（`.ymodel` 用 `ZipDocumentStore` 解码；
  DWG/DXF 走现有 `FormatImporter`）、`status`（只读 `cad_status` 投影，`hostProfile.readOnly: true`）、
  `input`（共享 `ProbeInput` 的导航/选择子集）；wasm 侧 `session`（呈现、导航、拾取、选择高亮、
  懒字体重装）和 `wasm`（单会话导出、只读 `invoke`/`shell_*`、`cad_subscribe`、worker carrier）。
- `apps/app-web/Cargo.toml`：`default = ["full-session"]` 保留桌面/历史契约测试；新增 `viewer`
  feature 且不依赖命令/宿主/引擎栈；`scripts/lib/wasm-toolchain.sh` 的 `slim` 构建显式启用
  `viewer`，`cargo tree` 泄漏守卫新增拒绝 `cad-ui-core`/`cad-host`/`cad-engine`/`cad-kernel-manifold`。
- `apps/desktop-ui`：`readOnlyViewer` 读取 `hostProfile.readOnly`；只读模式下隐藏 Ribbon、命令行、
  文档标签、布局标签、域工具/托盘、ViewCube 和除属性外的托盘窗口；保留打开、导航栏（FIT/缩放）、
  状态栏坐标/属性开关与只读属性面板（自动展开）。`TitleBar` 只保留打开/主题/语言。
- `apps/landing/index.html`、`apps/landing/main.js`、`README.md`、`AGENTS.md`、`docs/compatibility.md`：
  更新 Web 只读查看器说明与入口文案；修正 X11/XWayland 已回到 `native-below` 的导引。

## 已运行

| 命令 / 动作 | 结果 |
|---|---|
| `cargo test -p app-web --no-default-features --features viewer --locked` | **PASS**：46 passed, 0 failed |
| `cargo test -p app-web --locked` | **PASS**：155 passed, 0 failed（默认 full-session 契约） |
| `cargo test -p cad-ui-core profile::tests --locked` | **PASS**：4 passed, 0 failed |
| `cargo clippy -p app-web --no-default-features --features viewer --all-targets --locked -- -D warnings` | **PASS** |
| `cargo check -p app-web --target wasm32-unknown-unknown --no-default-features --features viewer --locked` | **PASS** |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **PASS**（默认 full-session 仍可编译） |
| `bash scripts/build-canvas-wasm.sh web-ui` | **PASS**：`app_web_bg.wasm` **8,980,386 B**（wasm-opt -Oz）；改动前同目录产物 **15,817,757 B** |
| `WITH_FONTS=0 bash scripts/build-web.sh` | **PASS**：standalone `dist` 产物 wasm **8,980,386 B** |
| `WITH_FONTS=0 bash scripts/build-web-ui.sh` | **PASS**：`dist-ui/canvas/app_web_bg.wasm` **8,980,386 B** |
| `node scripts/web-smoke.cjs --url http://127.0.0.1:8097/`（本机 Playwright Chromium 1248 + SwiftShader） | **PASS**：standalone harness `start` 打开四线夹具、`target=offscreen-canvas`、`batches=4`、`presented=1` |
| 本机 Playwright Chromium + SwiftShader 加载 `apps/app-web/dist-ui` | **PASS**：无 page/console error；`hostProfile.readOnly` 为 `true`，无 `.ribbon`/`.commandline`；打开 `fixtures/dwg/synthetic-four-lines.dwg` 后 `entityCount=4`、`canFit=true`、属性面板自动展开；缩放按钮使 `camera.scale` 从 `0.0032142857142857142` 变为 `0.0025714285714285713`；点击 LINE (x=1,y=0.5) 后 `selection.count=1`，面板显示 `AcDbLine` 等只读行（`editable:false`），无 `[role=alert]` |
| `(cd apps/desktop-ui && npm test)` | **PASS**：2516 passed, 0 failed（含 `readOnlyViewer` 契约） |
| `python3 scripts/test-landing-site.py` / `test-file-associations.py` / `check-architecture.py` / `check-file-size.py` / `check-file-naming.py` / `check-workflows.py` / `test-web-font-package.py` | **PASS** |

## NOT RUN / NOT VERIFIED

- 真实 GPU、真实像素/性能、Firefox/Safari/WebKit、移动端浏览器矩阵：**NOT RUN**（上面浏览器运行仅为无头
  Chromium + SwiftShader 软件渲染，只作布局/DOM/交互证据，不是 GPU 或像素验收）。
- 浏览器内 `.ymodel` 实际文件打开、字体包/CDN 懒加载后文本整形、真实大 DWG 的内存/耗时：**NOT RUN**；
  `.ymodel` 解码路径仅主机单测覆盖（非法归档按 `ymodel.invalid_document` 拒绝）与既有存储契约。
- 全 workspace 测试、完整 clippy/fmt 门禁、Cloudflare Pages 实际部署与线上新 bundle：**NOT RUN**。
- `cad_fonts`/`set_font_package`/`apply_font_package` 保留懒加载实现，但本机浏览器验证未加载字体包。

## 边界

Web 端现在**只读**：不提供编辑、命令行、保存或导出；支持打开 `.ymodel`、DWG、DXF，显示模型空间并
保留平移/缩放/FIT、选择属性。历史 `default = ["full-session"]` 构建与桌面 `dom-canvas` 脚本目标仍保留
用于旧契约/桌面构建，不发送到浏览器部署产物；`slim` 构建的 `cargo tree` 守卫会拒绝重新引入桌面会话栈。
