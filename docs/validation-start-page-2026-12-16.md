# 2026-12-16 启动欢迎页全幅（不显示空白 CAD 画布）

## 现象与改动

- 无文档启动时，`StartPanel` 原先只占 `.workspace__left` 的 300px 左栏，右侧仍露出
  原生 CAD 分区（浅色主题下是整片白底 + 十字光标/拾取框），欢迎页看起来并没有占满屏幕。
- 现在 `Workspace` 把开始页做成整个 `.workspace` 的**全幅不透明覆盖层**
  （`.workspace__left.is-open` = `position: absolute; inset: 0; z-index: 8;`），
  `StartPanel` 改为居中双栏布局（左侧品牌/简介/操作，右侧恢复快照/最近文件；窄屏/移动端
  单列），并在开始页隐藏 `DomainToolbar`/`DomainTray`/`NavigationDock`。移动端不再用
  `display: none` 隐藏 `.workspace__left`。
- `.workspace__canvas` 仍保留在开始页下方并继续上报 partition rect，因此宿主 CAD 会话和
  `OPEN`/`NEW` 能力保持可用；原生画布/十字光标被不透明开始页完全覆盖。打开图纸后开始页
  消失，正常显示 CAD 视口与导航坞。

## 验证（已运行）

- 前端估算/构建：`(cd apps/desktop-ui && npx vite build)` → `built in 446ms`，dist 产出成功。
- 前端相关契约测试（`node --test`）：
  - `start-page-fullscreen.test.ts`、`mobile-layout-guards.test.ts`、`canvas-session.test.ts`、
    `navigation-dock.test.ts`、`metrics.test.ts`、`domains.test.ts`：**62 passed / 0 failed**；
  - `properties.test.ts`、`properties-color.test.ts`、`file-commands.test.ts`、
    `recovery-files.test.ts`、`recent-files.test.ts`：**63 passed / 0 failed**；
  - `palette-window.test.ts`：**10 passed / 0 failed**；
  - `(cd apps/desktop-ui && npx tsc --noEmit)` → rc 0。
- Linux 宿主 release 构建：
  `cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol`
  → rc 0，`Finished release profile [optimized] target(s) in 8m 01s`。
- 真实窗口检查（X11/XWayland，`GDK_BACKEND=x11`，Quadro P620 Vulkan，light 主题 preference
  副本，`Xlib` 分别抓取 WebView 子窗与 CAD 顶层窗口）：
  - 无文档启动：`/tmp/opencode/start-page-x11.png` —— 欢迎页覆盖整个工作区（含原 CAD
    分区），双栏内容排布，无白色画布/十字光标，无右侧导航坞；
  - `--open fixtures/dwg/synthetic-four-lines.dwg`：`/tmp/opencode/open-webview.png` 与
    `/tmp/opencode/open-cad.png` —— 开始页消失，文档标签/视口/导航坞恢复，CAD 顶层显示四条线。
  - 这是 X11 宿主窗口抓取（不是 Mutter ScreenCast 合成整屏）；真实 GPU 为 Quadro P620。

## NOT RUN / 边界

- `apps/desktop-ui` 全量 `npm test`（全量 node 测试）**NOT RUN**；上面只跑了与本轮相关的测试
  子集与 `tsc --noEmit`。
- 全 workspace Rust 测试/门禁 **NOT RUN**；Wayland 下的 ScreenCast 截帧未取（本 shell 调用
  Mutter ScreenCast 返回 `Session creation inhibited`），Wayland 视觉表现只有同一 DOM/CSS 的
  结构契约与 X11 实机窗口证据，**NOT VERIFIED**；Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
