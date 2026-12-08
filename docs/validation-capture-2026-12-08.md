# CAD 层画面捕获与插件相机（2026-12-08）

本轮新增**显式**的 CAD 层画面导出，不改变生产合成的 GPU→GPU present 路径：

- `CAPTURE` 命令 / File、Output ribbon：打开既有保存对话框，建议 `.png`，写出当前
  视口帧（底图 + transient overlay；指针 cursor transient 在捕获时临时清除，避免截图
  带十字光标）；`PLOT` 选择 `.png` 时也走同一写出器，
  `.svg`/`.pdf` 仍是矢量图纸空间导出。
- `cad_capture` 共享 host-read：返回 `{width, height, pngBase64}`（物理像素、
  标准 padded base64），供测试/插件直接取图，不依赖系统截图工具。
- 插件 API：`EditorInput.editor.camera`（读）、`editor.setCamera`（写，复用
  `cad_set_view` 的解析/拒绝）、`editor.capture`（submit lane，返回同一 PNG）。
- `cad_capture_full`：Linux `native-below` 上把 CAD 回读与 **WebKitGTK
  `WebView::snapshot`** 的 UI 层合成一张完整应用内容区 PNG。UI 层不是系统截屏；合成在
  `apps/app-linux/src/gtk_bridge/capture.rs`：以 WebView 截图为画布，按 DOM rect
  （`CadMetrics.x/y × dpr`）把 CAD 放到 UI 透明区域下面，不读桌面 framebuffer、不解锁会话。
- `RenderSessionHandle::capture_png` 是唯一的 live readback：先让渲染器按当前相机
  出帧，再读 presented overlay target，编码 PNG。没有文档/帧/设备时显式拒绝
  （`capture.no_document` / `capture.no_frame: …` / `RenderError::NotInitialized`），
  不写空图、不伪造成功。

## 已执行

| 命令 | 结果 |
| --- | --- |
| `cargo check -p app-linux -p app-windows -p app-macos --all-targets --locked` | OK |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | OK |
| `cargo test -p cad-ui-core -p cad-host --locked` | OK（含新增 capture/相机契约测试） |
| `cargo test -p app-web --locked` | 155 passed / 0 failed |
| `cargo test -p app-linux --lib --locked` | 218 passed / 0 failed（含 WebView/CAD 合成与 DOM rect 放置测试） |
| `cargo clippy -p app-linux --all-targets --locked -- -D warnings` | 0 warnings |
| `cargo test -p cad-cli-tools --locked` | OK |
| `cargo test -p cad-engine --lib render::capture --locked` | 1 passed（无设备时显式拒绝） |
| `cargo clippy -p cad-render-wgpu -p cad-engine -p cad-host -p cad-ui-core --all-targets --locked -- -D warnings` | 0 warnings |
| `(cd apps/desktop-ui && npm test)` | 2333 passed / 0 failed |
| `(cd apps/desktop-ui && npm run build)` | OK |
| `(cd apps/cad-plugin-api && npm test)` | 89 passed / 0 failed |
| `python3 scripts/check-i18n.py` | OK |
| `python3 scripts/check-command-docs.py` | OK |
| `python3 scripts/check-architecture.py` | OK |
| `python3 scripts/check-file-size.py` | OK |
| `python3 scripts/test-capture-full.py` | OK（静态契约；CI core-quality 已接线） |

### 真实文件实跑：`cad_capture_full`（2026-12-08）

```bash
WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/capture-full.sh --no-build \
  --dwg fixtures/unpublic/test-hatch-render.dwg \
  --out /tmp/opencode/yacr-full-capture/contract-hatch2.png --at 10
# [capture-full] wrote=... bytes=494135
# status 0
```

- 环境：GNOME/Mutter Wayland，`GDK_BACKEND` 未强制，`native-below`；真实
  Quadro P620/Vulkan（日志 `backend=vulkan adapter=Quadro P620`）。
- 输出：`1853×1011`（WebView 物理内容区）、`494135` bytes、
  sha256 `d8464dd5548661ca833bc8647051f2a141963f88fc4053751984603cc22c7645`。
- 两次独立运行（脚本与直接驱动）产出**字节一致**；截图包含完整 ribbon、标签页、命令行、
  状态栏、ViewCube 与 CAD 视口，CAD 位于 DOM rect 下方而非缩放/错位。
- 图纸自身缺少 `acad/方标-绿加深.bmp`，底部状态栏出现
  `resource.missing`；这是源图纸诊断，不是截图合成错误。
- **人工核对**：PNG 已生成，等待用户人工对照；上面的模型视觉检查只证明布局/图层顺序，
  不构成像素 golden、GPU 或视觉验收。

`cargo fmt --all -- --check` 只报告 `crates/cad-domain/src/material/material_cap.rs`
的**既有**空行差异；本轮改动的 Rust 文件已单独 `rustfmt`，未改动该文件。

## NOT RUN / 证据边界

- **真实 GUI 的 `CAPTURE` 保存流程**：未在 Windows、macOS 或 Android
  上点击保存对话框并核对落盘 PNG。Linux Wayland 的 `cad_capture_full` 已按上面的真实
  文件实跑生成 PNG；`CAPTURE` 自己的保存对话框路径仍只有编译/契约证据。
- **Windows/macOS/Android 的 WebView snapshot**：尚未接线，按
  `unsupported-runtime: fullCapture` 显式拒绝；这些载体的运行时 **NOT VERIFIED**。
- **`dom-canvas`（Web、X11/XWayland）运行时捕获**：wasm/WebGL2 上的
  `copy_texture_to_buffer` + `map_async` + `poll(Wait)` 未在浏览器/真实载体运行；
  **运行时 NOT VERIFIED**。`cad_capture_full` 在 `dom-canvas` 显式拒绝。失败路径必须
  显式拒绝（`capture.no_frame` 等），不得空白成功。
- **插件运行时**：`editor.camera`/`editor.setCamera`/`editor.capture` 只有契约/前端
  测试，未在真实插件中调用。
- **GPU/像素/性能**：没有真实 GPU 的像素断言、黄金图或性能结论；
  `cad-render-wgpu` 的 `headless_render` 在本环境运行超过 17 分钟后被终止，
  `cad-render-wgpu --lib` 在 180 秒超时（多个 GPU 用例长期运行），均记为 NOT RUN
  （不是通过，也不是失败结论）。
- Windows/macOS/Android/Web 的保存对话框、设备/像素与真机行为仍按平台表标注
  **NOT VERIFIED**。
