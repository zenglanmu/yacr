# 构建与平台入口

工具链 1.99.1（`rust-toolchain.toml`）、`Cargo.lock` 已锁定。若 `PATH` 无 cargo，加入
`$HOME/.cargo/bin`。

`plugins/tch` 是天正插件（`tangent-ts`，<https://github.com/zenglanmu/tangent-ts>）的 git
submodule；`plugins/ai-agent` 是 AI Agent UI 插件（`yacr-ai-agent`，
<https://github.com/zenglanmu/yacr-ai-agent>）的 git submodule。克隆后先
`git submodule update --init --recursive`。缺少插件源码时 `scripts/build-vendor-plugin.sh`、
`scripts/build-ai-agent-plugin.sh` 与各打包脚本会显式失败，不会产出不含插件 bundle 的产物。

> **2026-10-16 迁移状态（2026-10-23 增补）**：桌面 UI 已迁移为 **React + Tauri 原生宿主**
> （`apps/app-linux`，二进制 `yacr`）。旧 UI crate 与所有旧 UI 工具包依赖已删除；迁移时 macOS/Android/Web
> 是**显式 NOT IMPLEMENTED 占位**，此后 Web 的 wasm 会话于 2026-10-24 复活、Android 于 2026-11-01
> 改为原生 `native-below` 载体（见下），二者都**不是**已验收的可运行 GUI。**2026-11-01 起**
> 平台打包脚本与 CI release job 已按 React/Tauri 宿主重新启用（event-gated，只出 artifact，
> 不发布；签名在凭据存在时接线，缺失时显式产出 `unsigned` artifact，见 `docs/code-signing.md`）。
> **2026-10-23 起**：Linux 只支持**原生 Wayland**（X11/XWayland 显式 Unsupported，退出码 4）；
> 合成方向是 **DOM-on-top**（[ADR 0023](adr/0023-dom-on-top-cross-host-composition.md)）；
> **Windows 宿主已实现**（`apps/app-windows`，Tier 0 编译 + Wine 拒绝 smoke，视觉未验证）。
> 见 ADR 0010、`docs/architecture.md`、`docs/react-linux-app.md`、`docs/windows-app.md`。

> **2026-10-24 增补（Web）**：`apps/app-web` 的 wasm CAD 会话已复活（[ADR 0024](adr/0024-dom-canvas-wasm-cad-path.md)），
> `scripts/build-web.sh` 重新产出**真实可服务**的浏览器 bundle（`apps/app-web/dist/`，构建产物、git 忽略，
> 见「浏览器 bundle」一节）。**2026-10-25 起 CI 也接线**：`web-build` 构建并上传 bundle、`web-smoke`
> 用 Playwright Chromium（**SwiftShader 软件渲染**）断言 `start: ok`，`web-deploy` 仅在 `v*` tag /
> 手工 dispatch 时发布到 Cloudflare Pages（`yacr-examples`），唯一入口是
> `https://yacr-examples.pages.dev`（不 attach 自定义域名）。**发布的是共享 chrome bundle**
> `apps/app-web/dist-ui`（`web-ui-dist`，`BUNDLE_KIND=ui`），不是独立的 vanilla harness。这仍**不是**
> 可交付产品承诺：
> `app-web` 的 **host target** 仍是显式 NOT IMPLEMENTED 空壳，CI 浏览器只有软件渲染的
> carrier/status 冒烟，没有 GPU/像素/浏览器矩阵证据。

## 验证范围（2026-10-15 用户决定，提效）

日常功能开发与修复**只验证自己的改动范围**（改动 crate 的编译、自己的契约测试、自己文件的
fmt/clippy）。全量门禁与全量测试只在两种情形运行：① 用户明确要求；② 发版/发布验收前。
证据诚实规则不变：未运行必须标注 NOT RUN，不得以旧证据冒充。

**注意**：这只是日常提效策略，**不是永久免测**。本次 React 桌面 UI 迁移的最终验证
（编译、全量测试、门禁、真实 GPU）**尚未运行**，由编排者在 **P6** 统一执行并记录。

## 核心门禁（CI 同款；用户要求/发版前本地运行）

```bash
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-workflows.py
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py   # 代码文件 ≤1000 行（.md 不计入）
cargo check --workspace --all-targets --locked
cargo check --workspace --lib --target wasm32-unknown-unknown --locked   # 全 workspace，含 UI/宿主
(cd apps/desktop-ui && npm ci && npm test && npm run build)
```

默认 Linux host workspace 编译包含 `app-android` 与 `app-web` 的 host target；这只是编译，
**不是**这些平台的运行验收。WASM 门禁验证平台隔离（非 Linux 目标上 `app-linux`/`app-windows`
编译为空库）。

单元/契约测试（改动范围或发版前）：

```bash
cargo test -p cad-ui-core -p cad-desktop-shell -p app-linux --lib --locked
cargo test -p cad-engine -p cad-host -p cad-app --lib --locked
(cd apps/desktop-ui && npm ci && npm test && npm run build)
```

## 退出码注册表（全宿主同源）

证据脚本以**稳定 stderr 标记行**为第一分类依据，码值仅辅助；**不得**用退出码 0 或非空截图单独
证明视觉正确。

| 码 | 含义 | 产点 | 标记行 |
|---|---|---|---|
| 0 | 成功（含正常退出、生命周期驱动自然结束） | `app-linux/entry.rs`、`app-windows/entry.rs` | — |
| 1 | 通用失败（Tauri 构建失败、启动合同拒绝、Windows 窗口/WebView 构建失败） | `entry.rs`、`main.rs` | — |
| 2 | 无效/不可用的显示后端策略 | `app-linux/src/entry.rs`（`BackendRefusal::Invalid`） | — |
| 3 | postload-pan 证据驱动失败 | `app-linux/src/host/postload.rs` | — |
| 4 | **不支持的后端（X11/XWayland）——历史合同，2026-10-24 起不再产生** | `app-linux/src/backend.rs`（常量与文档保留） | `yacr: unsupported-backend: x11` |
| 5 | **不支持的运行时（WebView2 缺失）** | `app-windows/src/support.rs` | `yacr: unsupported-runtime: webview2` |
| 6 | **不支持的运行时（`dom-canvas` 宿主无法绘制：无可用 WebGL2 / canvas 模块不可用）** | `app-linux/src/canvas_runtime.rs`（WebView 建好之后，由 `canvas_runtime_failed` 命令触发） | `yacr: unsupported-runtime: webgl2` |
| 7 | **GPU 显存拒绝**（`cad-cli-tools` 的 `render`/`plot`：应用预算 `--gpu-budget-mb`/`YACR_GPU_BUDGET_MB`，或设备 OOM）；无帧、无 PNG | `crates/cad-cli-tools/src/gpu_memory.rs` | `gpu-memory-refused: origin=application-budget｜device-out-of-memory category=… used=… requested=… cap=… limit=…` |

码 7 是 `cad-cli-tools` 自己的合同（`main.rs` 的 `CliError::exit_code`）：机器码
`gpu_memory_refused`，**不得**用 0/1/2 代替，也**不得**在拒绝后写出空白 PNG（PNG 写入被
readback 帧门禁）。携带 origin 的稳定行见上表；应用的显存上限是**应用估算**（默认 512 MiB），
不是显卡 VRAM。成功渲染后另有一行 `gpu-memory: total=… buffer=… texture=… peak=… budget=…
cap=… source=<accounted｜allocator-report｜estimate> allocator_total=… reserved=…`（stderr；
数值全部来自 `Renderer::gpu_memory_report()`）。

码 4 与码 6 是**不同故障域**，不得合并：4 是 GTK 之前的后端策略拒绝（已退役），6 是 WebView
建好之后的运行时能力缺失。`dom-canvas` 上任何「画布画不出来」都按 6 显式拒绝（**禁止**空白
canvas、**禁止**回落到已退役的 X11 native-child、**禁止**退出码 0）。

## Linux 桌面宿主（主开发目标）

应用 `apps/app-linux`（二进制 `yacr`；Tauri 标识 `io.github.zenglanmu.yacr`）。

**系统前置**（脚本不自动安装）：WebKitGTK 4.1 开发包（`libwebkit2gtk-4.1-dev`）、
GTK3 开发包（`libgtk-3-dev`）、**Wayland 客户端开发包（`libwayland-dev`，提供
`wayland-client.pc`，用于编译原生 Wayland 私有 C shim）**、Node + npm、Vulkan 驱动；
`pkg-config --exists webkit2gtk-4.1 gtk+-3.0 wayland-client` 应通过。

```bash
sudo apt-get install -y pkgconf libgtk-3-dev libwebkit2gtk-4.1-dev libwayland-dev \
  libfontconfig-dev libfreetype-dev mesa-vulkan-drivers

# 推荐入口：构建前端并以 custom-protocol 运行（Auto 解析到原生 Wayland）
bash scripts/run-react-linux.sh --open /absolute/drawing.dwg

# 或直接跑（先自行 npm run build 出 apps/desktop-ui/dist）
cargo run --release --locked -p app-linux --bin yacr \
  --features tauri/custom-protocol -- --open /absolute/drawing.dwg
```

**后端与像素承载**：由宿主 `apps/app-linux/src/backend.rs` 在 GTK 启动前显式决议
`GDK_BACKEND`，同时决定**像素承载模式** `surfaceMode`（ADR 0024 D1/D4，一次决议、无热切换）：
未设时 `WAYLAND_DISPLAY` + `XDG_RUNTIME_DIR` → 原生 Wayland（`native-below`：原生 wgpu 表面压在
WebView 之下）；只有 `DISPLAY` → X11/XWayland（**`dom-canvas`**：CAD 由 WebView 内的 wasm 会话经
WebGL2 画进 DOM `<canvas>`，宿主**不**建原生 CAD 会话/DrawingArea/呈现器）；两者皆无 → 退出 2。
显式 `wayland`/`x11` 保留；非法/歧义值硬错。**无静默回退**：

```bash
env -u DISPLAY -u XAUTHORITY GDK_BACKEND=wayland WAYLAND_DISPLAY=wayland-0 \
    XDG_RUNTIME_DIR=/run/user/1000 ./target/release/yacr --open /absolute/drawing.dwg

# X11/XWayland（dom-canvas 承载；不再是拒绝合同）
GDK_BACKEND=x11 DISPLAY=:0 ./target/release/yacr --open /absolute/drawing.dwg
# stderr: [probe] surfaceMode=dom-canvas ...
# 若 WebGL2/画布模块不可用：yacr: unsupported-runtime: webgl2   → exit 6
```

> **wasm 制品前置（`dom-canvas` 必需）**：X11/XWayland 的画布由
> `scripts/build-canvas-wasm.sh` 产出的 `app_web.js` + `app_web_bg.wasm` 提供，落在
> `apps/desktop-ui/public/canvas/`（Vite 复制到 `dist/canvas/`，运行时按 `/canvas/app_web.js`
> 加载；两处生成目录都被 git 忽略）。**缺该制品或它版本不符时画布无法加载**，宿主按退出码 6
> 显式拒绝，不会显示空白画布。顺序：`bash scripts/build-canvas-wasm.sh` →
> `(cd apps/desktop-ui && npm ci && npm run build)` → 启动宿主。CSP 必须放行 WebAssembly
> （`script-src 'self' 'wasm-unsafe-eval'`，`apps/app-linux/tauri.conf.json`）；**不**使用
> `'unsafe-eval'`。

宿主参数：`--open <path>`、`--fonts-dir <path>`、`--images-dir <path>`、`--probe`。完整说明、
后端策略/原生 Wayland 子表面、DOM-on-top 合成、输入漏斗、弹窗层、支持范围（**仅 OPEN/FIT**）与
限制见 `docs/react-linux-app.md`、`docs/adr/0011-native-wayland-subsurface.md` 与
`docs/adr/0023-dom-on-top-cross-host-composition.md`。

**配置目录**：`~/.config/yacr/`（由旧的 `~/.config/yacr-react/` 迁移，**不自动迁移**）。

**前端**：`apps/desktop-ui`（所有桌面宿主共用的唯一 React UI 包；Vite + React 19）：

```bash
cd apps/desktop-ui
npm ci          # 或 npm install
npm test        # node:test 源码结构/纯函数契约（不是运行时 DOM 挂载）
npm run build   # 产出 dist/（被 .gitignore 忽略；两个宿主的 tauri.conf.json 都指向它）
```

**无头/发布**：本宿主需要真实显示（原生 Wayland 是生产路径；X11/XWayland 走 `dom-canvas`
承载）；**无显示的 SSH/无头**不支持。
原生 Wayland 的私有 C shim 由 `apps/app-linux/build.rs` 经 `cc` 编译并链接系统
`wayland-client`（`pkg-config`）。该 shim **只在 Linux 宿主编译**：从**非 Linux 宿主交叉构建到
Linux** 时原生 Wayland 路径**不支持**（`build.rs` 会显式 `cargo:warning`，不会静默省略）。
真实 GPU 证据路线见 `docs/react-linux-app.md`「证据机制」（`YACR_PROBE_EVIDENCE`/
`YACR_PROBE_LIFECYCLE`/`YACR_PROBE_STACKING` + `scripts/collect-evidence.sh`）。注意两处**证据
同步债务**（脚本不在本轮改动范围）：`collect-evidence.sh`/`test-collect-evidence.py` 仍把 X11 行
分类为 `UNSUPPORTED_BACKEND`（码 4）——该合同自 2026-10-24 起不再产生，X11 行现在是一次
`dom-canvas` 运行，webgl2 缺失时才是 `yacr: unsupported-runtime: webgl2`（码 6）；且
`YACR_PROBE_STACKING` 是 native-below 夹具，在 `dom-canvas` 上被显式拒绝（码 1）。**旧离屏/无头
`--headless` 路径已随早期桌面 UI 退役**，不再存在。

## 无头 CLI（仍可用）

```bash
cargo build -p cad-cli-tools --release --locked
./target/release/cad-cli-tools render /absolute/drawing.dwg --png /tmp/opencode/out.png
./target/release/cad-cli-tools --help
```

成功时 stdout 只输出一份 JSON 结果文档，失败为非零退出码 + 结构化错误。操作与选项见
`docs/cli.md`。离线 WGSL 校验（无需 GPU）：
`cargo test -p cad-render-wgpu --test wgsl_validation --locked`。

## 浏览器 bundle（CI 构建 + 软件渲染冒烟；tag/dispatch 发布）

`apps/app-web` 是 `surfaceMode: dom-canvas` 的 **wasm CAD 会话**（ADR 0024）：wasm 内导入图纸、建
显示表示、用渲染器的离屏帧 + wasm-only WebGL2 presenter 画进 DOM `<canvas>`。外壳
`apps/app-web/web/`（`index.html`/`main.js`/`style.css`）无框架、无打包器，直接
`import './pkg/app_web.js'`。

```bash
export PATH="$HOME/.cargo/bin:$PATH"   # 需要 wasm32-unknown-unknown、wasm-bindgen 0.2.130、binaryen wasm-opt 120
bash scripts/build-web.sh              # pin 校验 → cargo build --profile wasm → wasm-bindgen → wasm-opt -Oz → 组装 dist
python3 scripts/serve-web.py --directory apps/app-web/dist --port 8090
# 浏览器打开 http://127.0.0.1:8090/ （file:// 不能实例化 wasm）
```

- 产物：`apps/app-web/web/pkg/{app_web.js,app_web_bg.wasm}`（wasm-bindgen `--target web`，用于直接
  serve `apps/app-web/web/`）与 `apps/app-web/dist/{index.html,main.js,style.css,pkg/*,fonts/*}`
  （可部署 bundle）。两者都被 git 忽略，**不要提交**。
- 字体：`scripts/build-web.sh` 与 `scripts/build-web-ui.sh` 默认（`WITH_FONTS=1`）用
  `scripts/fetch-fonts.sh` 把 mlightcad 全量 + 提交包 staged 到 bundle 的 `fonts/`；`WITH_FONTS=0`
  只放提交包（离线），`FONTS_DIR=<dir>` 复用预置目录。下载缓存默认在
  `${XDG_CACHE_HOME:-$HOME/.cache}/yacr/fonts`，两次构建不会重复下载。页面仍然只在打开图纸后从
  同源 `fonts/` 懒加载需要的面，`ready`/`start` 不等待字体。`web-deploy` 仍在上传前用同一脚本
  合并/校验站点根 `fonts/`（已存在的文件跳过下载）。
- 与桌面 `dom-canvas` 共用**同一条** wasm 构建链：`scripts/build-canvas-wasm.sh` 与
  `scripts/build-web.sh` 都经 `scripts/lib/wasm-toolchain.sh`（wasm-bindgen CLI 必须与 `Cargo.toml`
  的 `=0.2.130`、`wasm-opt` 必须与 binaryen `120` 钉住**完全一致**，否则硬失败）。`app-web` 的
  wasm 用工作区的 `[profile.wasm]`（`opt-level = "z"`、`panic = "abort"`、fat LTO）构建，再经
  `wasm-opt -Oz`（跳过 `merge-similar-functions`，避免 V8 的参数上限）压缩；结果必须 ≤ 26,214,400 字节（Cloudflare Pages 单文件 25 MiB 上限），否则
  `web-deploy` 无法发布，构建直接失败。`opt-level = "z"` 是体积约束的一部分：同一棵树在 `"s"` 下
  `wasm-opt -Oz` 后为 28,234,659 字节（超限），`"z"` 下为 24,164,727 字节（2026-11-22 实测）；改回
  `"s"` 会先撞上这条硬失败，而不是悄悄改变 web 端可用格式。产物目录每次从零重建，构件缺失/为空即非零退出，
  **不产出半成品 bundle**。
- **连接器集按载体编译**（`cad-app` 的 `formats-*` features，2026-11-22）：部署的浏览器产物走
  **slim**（DWG/DXF 导入 + DWG/DXF 导出）。两个 web 产物都是 slim：`apps/app-web/dist`
  （`scripts/build-web.sh` → `yacr_build_app_web_wasm slim`）与 **`apps/app-web/dist-ui/canvas`**
  （`scripts/build-web-ui.sh` 在 Vite 之后调 `scripts/build-canvas-wasm.sh web-ui`，这是 Pages 站点
  真正加载的模块）。`apps/app-web` 对 `cad-app` 用 `default-features = false`。桌面 Tauri 宿主读
  `apps/desktop-ui/public/canvas`（`scripts/build-canvas-wasm.sh`，默认 `desktop` 目标 →
  `yacr_build_app_web_wasm full`，即 `--features full-formats`），格式集与 native 相同（桌面没有
  单文件上限，**不**随 web 裁剪）。slim 构建在 `cargo build` 之后强制两条泄漏守卫（`cargo tree`
  不得出现 `cad-app` 的 `formats-*`，也不得链 `rvt`/`cadmpeg-*`/`ifc-lite-*`/`skpwright`/
  `cadkit-*`/`gltf`/`image`），并在 `wasm-opt` 之后检查 20 MiB 预算；实测 slim 产物 11,680,561 字节，
  full 仍 ~24 MB（`opt-level = "z"` 下）。守卫与预算只在 slim 上生效，full 构建只保留 25 MiB 发布上限。
- **上限**：本地证据只到**合成夹具**（`docs/validation-dom-canvas-wasm-2026-10-24.md`：Chromium 141 /
  WebKitGTK 2.52.6 + 真实 GPU，出图与 zoom；无浏览器矩阵、无 golden、无性能结论）。CI 侧
  `web-build` 构建并上传 bundle、`web-smoke` 在 **SwiftShader 软件渲染**下断言 `start: ok` /
  carrier / `physical` / `batches` / `draws` / `presented`（**不是** GPU/像素证据，截图仅调试用）、
  `web-deploy` 只在 `v*` tag 或手工 dispatch 时把共享 chrome bundle（`web-ui-dist` →
  `apps/app-web/dist-ui`，`BUNDLE_KIND=ui`）发到 Cloudflare Pages
  （`yacr-examples`，入口 `https://yacr-examples.pages.dev`；上传成功≠运行/视觉验收）。
  常规 push/PR 不发布。
- 构建成功**不是**运行/GPU/像素证据。

## 平台打包入口（2026-11-01 重新启用）

以下入口都面向**当前 React/Tauri 宿主**（不是早期桌面 UI），并由 `.github/workflows/build.yml` 的
release job 在 `v*` tag / 手工 `workflow_dispatch` 时调用；产物只上传为 workflow artifact，
**不发布、不公证、不接触商店凭据**。Windows/Android 用仓库自持密钥自签名、macOS 做 ad-hoc
`codesign`、Flatpak 在 GPG 凭据存在时签 OSTree commit；凭据缺失时显式产出 `unsigned`
artifact，绝不谎称已签名（运行手册见 `docs/code-signing.md`）：

| 入口 | 状态 |
|---|---|
| `scripts/package-linux-release.sh` | **可用（2026-10-17 重启）**——Flatpak bundle（`bin/yacr` + 字体包；默认 `WITH_FONTS=1` 在 host 侧用 `scripts/fetch-fonts.sh` 组装 mlightcad 全量并合并提交包，`WITH_FONTS=0`/`FONTS_DIR` 离线；运行时 `org.gnome.Platform//51`），产出 `target/release/dist/yacr-<version>-linux-<arch>.flatpak` + `.sha256`。CI `linux-release` 已重新启用（event-gated）；配置 `FLATPAK_GPG_*` 时对 OSTree commit 做 GPG 签名并附 `*.flatpak.gpg`，否则未签名。**未发布 Flathub** |
| `scripts/package-windows-release.sh` | **可用（2026-11-01 重启）**——先构建 React 前端，再 `cargo build -p app-windows --features tauri/custom-protocol`（MSVC 静态 CRT），产出 `target/x86_64-pc-windows-msvc/release/dist/*.zip` + `.sha256`（exe 与 `.cer` 在包根目录，无 `bin/`）；PE 机器类型/图标/非系统 DLL 检查失败即中止。CI `windows-release` 在自签 PFX 存在时用 `signtool` 对 `yacr-windows.exe`、`cad-cli-tools.exe` 做 Authenticode 签名并附 `yacr-dev-codesign.cer`（artifact `yacr-windows-release`），否则上传 `yacr-windows-release-unsigned`；**打包/签名 ≠ 运行/视觉验收** |
| `scripts/package-macos-release.sh` | **可用（2026-11-01 重启）**——先构建 React 前端，再 universal `cargo build -p app-macos --features tauri/custom-protocol` + `lipo`，产出 `Yacr.app` 的 `*.tar.gz` + `.sha256`；Mach-O 只允许系统库，`CFBundleIdentifier=io.github.zenglanmu.yacr`。**ad-hoc 签名（`MACOS_SIGN_IDENTITY` 可覆盖）/未公证** |
| `scripts/build-ios-ui.sh` | 共享 chrome（`YACR_RUNTIME=ios`，无 `canvas/` wasm）→ `apps/app-ios/dist` + 字体包 → `apps/app-ios/font-assets`；`beforeBuildCommand` 同源 |
| `scripts/build-ios.sh` | macOS 上 `tauri ios init --ci` + `tauri ios build --no-sign --ci --target aarch64`（内部禁用签名 `xcodebuild archive`）→ 未签名 `target/ios/Yacr-<version>-ios-release-unsigned.ipa`；校验无 `_CodeSignature`；不签名、不公证、不读 secret |
| `scripts/build-android.sh` | **可用（2026-10-28 起；2026-11-01 起构建原生 `native-below` 载体）**——`tauri android build --apk`，先跑 `scripts/build-android-ui.sh`（`YACR_RUNTIME=android` chrome + 字体包 → `apps/app-android/font-assets`）再 Gradle；**本地 release APK 默认未签名**。CI 只保留 `android-release`（release；自持 keystore 签名 `zipalign` 后的 APK；keystore 缺失时 job 失败，不产出 unsigned）；debug APK 仅本地 `--debug` 构建 |

平台包状态（源码级）：

- **Windows**：`apps/app-windows`（`yacr-windows`）**已是真实 Tauri/WebView2/Win32 宿主**
  （DOM-on-top；WebView2 缺失 → 标记行 + exit 5）。CI `windows-check` 在 `windows-latest` 上做
  **原生 MSVC 编译门禁**（不运行 exe）；`windows-release` 已重新启用（event-gated），构建
  MSVC release zip artifact：自签 PFX 存在时对两个 `.exe` 做 Authenticode 签名并附
  `yacr-dev-codesign.cer`（与 exe 同在包根目录；`yacr-windows-release`），否则
  `yacr-windows-release-unsigned`。**打包/签名 ≠ 运行/视觉验收**；
  视觉/运行时验收 = **PENDING user real-Windows spike**（判据见 `docs/windows-app.md`）；
  Wine 只做拒绝合同 smoke。见 `docs/windows-app.md`。
- **macOS**：`apps/app-macos`（`yacr-macos`）是**真实 Tauri 2 宿主**（2026-10-31 起）——透明
  WKWebView（React chrome）在上、原生 CAD 子 `NSView` 在下，渲染器走 wgpu/Metal；文件打开用
  `NSOpenPanel`，配置在 `~/Library/Application Support/yacr`。CI `macos-check` 在
  `macos-latest` 上先构建前端再 `cargo check -p app-macos --all-targets --locked`（**只编译，不运行**）；
  窗口/Metal/层序/DPI/对话框/像素一律 **NOT VERIFIED**。`macos-release` 已重新启用（event-gated），
  构建 ad-hoc 签名、未公证的 universal `Yacr.app` tarball artifact；**打包 ≠ 可分发 GUI 验收**。
  见 `docs/macos-app.md`。
- **Android**：`apps/app-android` 是**真实 Tauri 2 宿主 + 原生 `native-below` CAD 载体**
  （2026-10-28 起是宿主，2026-11-01 起载体重写，ADR 0027）——共享 React chrome 跑在 WebView 里，
  原生 `CadSession` 持有 `cad-db`，wgpu **Vulkan** 呈现到 WebView 之下的 `SurfaceView`；wasm 会话
  **不实例化**。构建需要 SDK/NDK（`ndkVersion = "29.0.13846066"`）/JDK 17：本地
  `bash scripts/build-android.sh --release --target aarch64`（release 未签名）或 `--debug --target
  x86_64`；仓库 `fonts/` 作为 APK assets 打包。CI 的 `android-check` 仍是 capability-gated 的
  **aarch64 编译门禁**（不跑 Gradle、不建 APK、不跑设备）；`android-release`（release；
  自持 keystore 签名；keystore 缺失时 job 失败，不产出 unsigned）已重新
  启用（event-gated），只构建并上传 APK artifact，不发布。**签名 ≠ 设备/GPU/像素验收**，证据仍
  只有编译级 + 打包级（`cargo check`、clippy、开发机契约测试、Kotlin 编译、
  `javap` 核对 JNI 符号）；**没有设备/模拟器运行、没有 Vulkan adapter、没有像素、没有
  旋转/前后台、没有 JNI 运行时链接——全部 NOT VERIFIED**。签名细节见 `docs/code-signing.md`，
  契约与边界见 `docs/android-host.md`。
- **Web**：`apps/app-web` 的 **wasm CAD 会话**（ADR 0024）在 CI 中端到端构建与冒烟：
  `web-build` → `apps/app-web/dist` artifact、`web-smoke` → Playwright Chromium（**SwiftShader
  软件渲染**）断言 `start: ok`，`web-deploy` → 仅 `v*` tag / 手工 dispatch 发布到 Cloudflare Pages
  （`yacr-examples`，入口 `https://yacr-examples.pages.dev`，不管理自定义域名）。
  `app-web` 的 **host target** 仍是显式 NOT IMPLEMENTED 空壳；CI 没有 GPU/
  像素/golden/浏览器矩阵证据，浏览器侧真实渲染证据只到合成夹具
  （`docs/validation-dom-canvas-wasm-2026-10-24.md`）。
- **Linux release**：`io.github.zenglanmu.yacr` Flatpak bundle 可**本地构建并安装**（`scripts/package-linux-release.sh`，
  2026-10-17 重启，见上），CI `linux-release` 已重新启用（event-gated）并上传 artifact；配置
  `FLATPAK_GPG_*` 时对 OSTree commit 做 GPG 签名并附 `*.flatpak.gpg`，否则未签名；**没有发布通道**——
  未提交 Flathub。签名接线见 `docs/code-signing.md`，本地实测细节见 `docs/flatpak.md`。

CI 分层、release job 的 event 门禁与 NOT RUN 边界见 `docs/ci.md`。

**通用工具（保留）**：`scripts/serve-web.py` 是**通用静态文件服务器**（浏览器 UI 退役后**没有默认
bundle**，必须显式 `--directory <bundle-dir>`，且目录须含 `index.html`）。它不再属于任何可用构建路径。

## 平台无关摘要

- **renderer-only wgpu**：只有 `cad-render-wgpu` 依赖 wgpu。
- **importer-only acadrust**：只有 `cad-connector-acadrust` 依赖 acadrust；根 `[patch.crates-io]` 只允许
  单个 `acadrust` 键，必须固定版本/revision 并在 `docs/acadrust-patches.md` 登记（ADR-0031），其它
  patch 一律拒绝；当前 `0.6.9` 未修改。
- **UI 工具包中立**：`cad-host` 不依赖任何 UI 工具包；平台无关 UI 逻辑在 `cad-ui-core`。
  `check-architecture.py` 会拒绝任何 workspace 直接依赖 `iced` 等旧 UI 工具包。
- `cad-db` 是唯一权威数据源；UI 与渲染均为派生。

## 桌面 / iOS

`cad-platform` 抽象保留。**iOS 宿主已实现**（`apps/app-ios/src-tauri`，见 `docs/ios-app.md`）：
Tauri 2 WKWebView + 原生 `native-below` `CadSession` + Metal 子 `UIView`（`UiKitWindowHandle`）。
`scripts/build-ios-ui.sh` 构建 `YACR_RUNTIME=ios` chrome（无 wasm `canvas/`）与字体包；
`scripts/build-ios.sh` 在 macOS 上生成 `gen/apple` 并用 `tauri ios build --no-sign`（禁用签名
`xcodebuild archive`）打包未签名 `.ipa`（`target/ios/Yacr-<version>-ios-release-unsigned.ipa`）。CI `.github/workflows/ios.yml`
（`ios-ui` + `ios-unsigned`）仅手动 `workflow_dispatch` 触发上传 artifact（不随分支 push 运行）；不读 secret、不签名/不公证。
**真机运行、Metal、选择器/Files、像素均 NOT VERIFIED**；`cargo test -p app-ios` 与
`aarch64-apple-ios` fake-cc 类型检查是本机证据边界。
