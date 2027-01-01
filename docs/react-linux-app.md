# React 原生 Linux 宿主（当前桌面宿主）

状态：**当前桌面 UI 实现**（2026-10-16；2026-10-23 合成方向已反转为 DOM-on-top）。取代早期桌面 UI 路线，见
[`docs/adr/0010-react-linux-host.md`](adr/0010-react-linux-host.md)；
原生 Wayland 后端见
[`docs/adr/0011-native-wayland-subsurface.md`](adr/0011-native-wayland-subsurface.md)；
跨宿主合成模型见 [`docs/adr/0023-dom-on-top-cross-host-composition.md`](adr/0023-dom-on-top-cross-host-composition.md)。
与 `CAD_IMPLEMENTATION_SPEC.md` §21。**仍是 bounded 实现，不是完整 CAD 产品**，也不代表跨平台验收。

**后端载体（2026-10-24 起，ADR 0024 阶段 ④）**：两种后端都**会启动**，区别在像素载体：
**原生 Wayland** = `surfaceMode: native-below`（app-owned CAD 子表面在 WebView 之下 `place_below`）；
**X11/XWayland** = `surfaceMode: dom-canvas`（wasm CAD 会话在 WebView 内画进 DOM `<canvas>`，
**没有**原生 CAD 子窗口、也没有原生 CAD 会话）。两者都是**真实运行**，不是拒绝或占位。
生产合成方向仍是 **DOM/WebView 在上、app-owned CAD 子表面在下**（仅原生 Wayland 有子表面）。
有界验收仅限 **GNOME/Mutter + Quadro P620 + `scale=1`**（见
`docs/validation-dom-on-top-production-2026-10-23.md` 与 `docs/validation-dom-canvas-wasm-2026-10-24.md`）；
**X11 只有用户手动确认（用户报告，非 agent 抓帧）**，见下方「证据机制」。
**历史**：2026-10-22–24 X11/XWayland 曾在 GTK 初始化前被显式拒绝（标记
`yacr: unsupported-backend: x11` + 退出码 **4**）；该拒绝**已不再产生**，只作为历史合同保留在
代码/测试和旧证据记录里。


- 应用：`apps/app-linux`；二进制 `yacr`（Tauri 标识 `dev.yacr.app`，产品名 `Yacr`）。
- 前端：`apps/desktop-ui`（所有桌面宿主共用的唯一 React UI 包；Vite + React 19）。
- 平台无关 UI 逻辑：`crates/cad-ui-core`（protocol/layout/session/shell/i18n）。
- 入口脚本：`scripts/run-react-linux.sh`（在仓库任意目录调用；用 git 定位根、路径加引号、
  `set -euo pipefail`）。

## 构建依赖（系统包需预先安装，脚本不自动安装）

- **WebKitGTK 4.1 开发包**（`libwebkit2gtk-4.1-dev`）与 **GTK3 开发包**（`libgtk-3-dev`）；
  `pkg-config --exists webkit2gtk-4.1 gtk+-3.0` 应通过。
- **Node + npm**（用于 Vite 构建 `apps/desktop-ui`）。
- Rust 工具链按仓库 `rust-toolchain.toml`。
- 默认 `debug` 构建即可快速运行；`scripts/run-react-linux.sh` 默认 `--release`（可选，较慢）。
- **不**自动安装系统依赖；缺失时脚本报错退出。

## 启动

```bash
bash scripts/run-react-linux.sh --open "$(pwd)/fixtures/dwg/synthetic-four-lines.dwg" --fonts-dir "$(pwd)/fonts"
```

脚本**不强制任何后端**：它在 `GDK_BACKEND` 未设时只做粗粒度会话准入（原生 Wayland 需
`WAYLAND_DISPLAY` **且** `XDG_RUNTIME_DIR`；X11/XWayland 需 `DISPLAY`；两者皆无则快速失败，退出 2），
随后由宿主 `apps/app-linux/src/backend.rs` 在 GTK 启动前做出**权威**的后端决议（见下节）。
`node_modules` 不存在时先 `npm ci`，再 `npm run build`；最后以 `custom-protocol` 运行宿主
（嵌入 `../desktop-ui/dist`）。脚本**不解锁会话、不截图、不安装系统包**。

先构建前端（`dist` 会被嵌入），再运行（原生 Wayland 载体）：

```bash
(cd apps/desktop-ui && npm ci && npm run build)
env -u DISPLAY -u XAUTHORITY \
    GDK_BACKEND=wayland WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
    ./target/release/yacr --open /abs/drawing.dwg
# 或先构建：cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol
```

**X11/XWayland 走 `dom-canvas` 载体**（不是原生子表面路径，也不是拒绝）：

```bash
GDK_BACKEND=x11 DISPLAY=:0 ./target/release/yacr --open /abs/drawing.dwg
# 正常启动；CAD 像素由 WebView 内的 wasm(WebGL2) 会话画进 DOM <canvas>，无原生 CAD 子窗口。
# 若该 WebView 无可用 WebGL2：yacr: unsupported-runtime: webgl2  →  exit 6
# （显式拒绝：无空白画布、无静默回退、不复活已退役的 X11 原生 child）
```

`Auto` 在只有 `DISPLAY` 的会话里同样解析为 X11 并走 `dom-canvas`；只有
`WAYLAND_DISPLAY` + `XDG_RUNTIME_DIR` 同时存在才进入原生 Wayland。**历史（2026-10-22–24）**：X11
曾在 GTK 初始化前被拒绝（标记行 + 退出码 4）。决策与后续 web+canvas 路线见
[ADR 0024](adr/0024-dom-canvas-wasm-cad-path.md)（X11 与浏览器宿主共用该载体）。

（`scripts/run-react-linux.sh` 与之等价，但内部是 `cargo run --release --locked …`，**必要时会重新构建**
二进制并处理 `node_modules`/前端构建；若要复测**当前** `target/release/yacr` 而不触发重建，请用上面的
直接命令。手动本地验收由用户自行进行。）

参数（透传给宿主）：`--open <path>`、`--fonts-dir <path>`、`--images-dir <path>`、`--probe`，
外加**裸位置参数**：`yacr <path>` 与 `yacr --open <path>` 等价（flatpak 后由文件管理器
`Exec=… %F` 调用的前置条件）。**语义（已实现，有真机证据，见 `docs/handoff-archive/2026-10.md` 2026-10-17 小节）**：

- 多个位置参数只打开**第一个**，其余**显式诊断**（多文档打开 NOT IMPLEMENTED，绝不静默丢弃）；
- 同时给 `--open` 与位置参数时 **`--open` 优先**（与顺序无关），被忽略的位置参数**显式报告**；
- 任何含 `://` 的参数（如 `file://…`）**显式拒绝**且**绝不**当路径使用 ⇒ 未来 desktop entry
  **必须**用 `%F` 而非 `%U`；
- 未知 `-flag` 行为不变（仍忽略、不新失败）；不存在的路径仍走**同一**打开漏斗并**显式报错**
  （`cad_status.error`，如 `drawing path does not exist: …`），**不**静默空成功。

⚠ **构建陷阱（症状级）**：普通 `cargo build --release -p app-linux` **不会**嵌入前端——
`generate_context!` 会退回 `build.devUrl`（`http://localhost:1420`），产出**无法独立运行**的二进制。
症状：`[probe] page_load url=http://localhost:1420/`，且持续 `[probe] cad-frame no-session`
（CAD 会话永不建立）。**必须**用上面的 `--features tauri/custom-protocol`（或 `scripts/collect-evidence.sh`）。
环境变量（证据/诊断）：`YACR_TEST_DWG`、`YACR_LOCALE`、`YACR_PROBE_EVIDENCE`、
`YACR_PROBE_LIFECYCLE`、`YACR_PROBE_TOOL_EVIDENCE`、`YACR_PROBE_STACKING`、`YACR_PROBE_ONLY`、
`YACR_PROBE_NO_GPU`、`YACR_PROBE_OPAQUE`、`YACR_PROBE_NO_MAXIMIZE`、
`YACR_PROBE_ALLOW_CPU_ADAPTER`、`YACR_PROBE_CAD_LOG`。
`YACR_PROBE_ALLOW_CPU_ADAPTER` 是**存在即生效**（取值无关）的 bring-up/证据开关：让 CPU/软件 Vulkan
适配器（如 VM 里的 lavapipe）可被 probe presenter 选中，硬件适配器仍严格排在前面；**未设置**时仍
拒绝 CPU 适配器。它**不是**生产放宽——软件渲染的帧/耗时不得当作真实 GPU 结论。
**已删除**：`YACR_PROBE_DOM_ON_TOP`（旧 opt-in 探针开关；不再是有效入口）。

**渲染后端偏好（`wgpu_backend`）**：持久偏好 `preference.json` 的顶层键 `wgpu_backend`（与其它用户
偏好同一 durable store；取值**恰为** `auto|vulkan|dx12`，缺失/空/未知一律 = `auto`）在**每次
presenter 构造**时读取一次（非每帧），映射为渲染器的 `ProbeBackendPolicy`：`vulkan` = 历史的
Vulkan-only；`dx12` 在 Linux **显式失败**（`ProbeError::UnsupportedBackendPolicy`，无静默回退）；
`auto` = Vulkan + DX12 且同层 Vulkan 优先。启动新增一行
`[probe] backend-policy wgpu_backend=… (…)` 便于证据判读（与 `[probe] adapter-policy …` 并列）。
**DX12 在 Linux 无运行证据**；`auto` 在 Linux 实际只会枚举到 Vulkan 适配器。
同一键也是 Options 对话框（User 页签）“WGPU backend”行的**写入契约**：`cad_settings` 以**蛇形**
字段 `wgpu_backend` 上报、`cad_set_setting` 用同一 `wgpu_backend` 键写入（不 camelCase、仅接受
`auto|vulkan|dx12`，其它值回 `settings.invalid_value`）；该键**不在** `ViewerConfig` schema 内，
所以启动时先把它从偏好文档剥离再做 allowed-path 校验、并在每次偏好写入时合并回顶层，写入后
**下次 presenter 构造**才生效（无热切换后端）。

**持久化的交互开关（5 个 `interaction.*` 叶子）**：`preference.json` 的 `interaction.snapEnabled`
（对象捕捉）、`interaction.hoverPreview`（悬停预览）、`interaction.gridSnapEnabled`（**`SNAP`** 栅格捕捉）、
`interaction.orthoEnabled`（**`ORTHO`**）与 `interaction.snapSpacing`（**`SNAPUNIT`** 间距，图形单位实数）
走**同一条** allowed-path 偏好路径（`HostCore::apply_user_preference_json` → 同一 `ViewerConfigStore`），
没有第二条设置通道。叶子缺失/`null` = 用户从未选择，会话保持自身默认（对象捕捉/悬停预览**开**，
`SNAP`/`ORTHO` **关**，间距 **10.0**）；显式的 `false` 与间距值必须跨重启保留。
`HostCore::seed_session_interaction` 在**启动**与**每次权威文档替换（open/new）**后把这五个值重新
施加到重建的 `SessionState`（同一调用点，不是新增入口）。另有近光标动态输入的
`interaction.dynMode`（`DYNMODE 0..3`：0 关闭、1 只坐标、2 只提示、3 两者，默认 3）与
`interaction.dynamicPrompt`（`DYNPROMPT`，默认开）两个 allowed leaf；它们没有 session 播种，
`cad_status.dynMode`/`dynamicPrompt` 直接读 effective config，React 侧只读状态并用
`cad_set_setting` 写回。活值应用仍走既有 typed 命令路径：
开关只在活值不同时派发 `ToggleSnapGrid`/`ToggleOrtho`（值已相同是纯偏好写入，不翻转、不建历史），
间距只不同时派发 `SetSnapSpacing`；`0`、负数、非有限间距是 `settings.invalid_value` 显式拒绝，
绝不静默回落到默认值。

`cad_settings` 快照的对应字段是 `snapEnabled`、`hoverPreview`、`gridSnapEnabled`、`orthoEnabled`、
`snapSpacing`（**实数**，非整数百分比）；`cad_set_setting` 用同一组键写入。注意：当前
`cad_set_setting` 的 JSON 解析只把**非负整数**映射为 `CadSettingValue::Number`，**小数**间距
（如 `2.5`）需要解析层同时产出 `CadSettingValue::Real`（见 `crates/cad-desktop-shell`）；在此之前
小数写入会被显式拒绝为 `settings.invalid_value`（不是静默取整），整数间距（如 `25`）已可用。

**持久化失败 = 显式拒绝（不伪装成功）**：`cad_set_setting` 的 IPC ack 只表示"已入队"，真正执行与落盘
在 owner tick。落盘失败（无偏好路径、只读文件、IO 错误）现在会把内存改动**回滚**，并返回稳定码
`settings.not_persisted: <底层原因>`；因此 `cad_settings` 不会报告一个重启后消失的值，Options 对话框
显示 `options.error.settings.not_persisted` 而不是"已应用"。启动读取**已存在**的 `preference.json` 不受
此限：文档本来就在磁盘上，走 `load_user_preference` 直接生效；只有"重写规范化投影"失败时记一条
`preferences … not re-persisted` 诊断，不会丢掉已读设置。

> 诚实边界：`dom-canvas`（X11/XWayland）与 Web 的 wasm 会话使用**内存**配置存储，写入本身成功但
> 不跨重启——这是载体设计，不是本拒绝路径。Android 在 `nativeAssetsReady` 握手前同样没有持久路径。
> 上述情况下新行为只会让失败可见（`settings.not_persisted`），**不会**凭空产生持久化。

**窗口默认（最大化，非全屏）**：Linux 宿主默认以**最大化窗口**启动，该策略是窗口管理器**最大化**，
**保留标题栏/系统面板**，**不是**全屏/无边框 kiosk。源码依据：`apps/app-linux/src/host.rs` 的
`start_maximized(..)` 默认返回 `true`（`!no_maximize_env_present`），`WindowBuilder::maximized(maximize)`
在 `init` 中生效；`tauri.conf.json`（`"windows": []`）没有可覆盖它的窗口配置。**仅**验收/证据运行用
`YACR_PROBE_NO_MAXIMIZE`（**其存在**即退出最大化，取值无关）恢复普通窗口。注意：该行为由**当前工作树**
（React/Tauri 宿主重写，未提交）提供；未在本轮运行验证，且**跨窗口管理器/平台不保证**（NOT VERIFIED）。

**配置目录迁移（有意）**：由旧的 `~/.config/yacr-react/` 改为 `~/.config/yacr/`；**不做自动迁移**，
用户需自行迁移（或接受默认值）。

### 插件目录与 File/Options → Plugins（2026-11-05）

- File 选项卡的 **Plugins** 项直接打开 Options 的 Plugins 页签；也可从 Options 对话框进入。
  页签列出内置 `tch` 与用户安装的解码器，同一时间只有
  一个 active decoder。安装接受 `.js`/`.mjs`（≤4 MiB），会先运行一次插件代码做 ABI v1 校验，
  因此 UI 明示“插件与应用其余部分同权限”。
- 目录（与 `config.json`/`preference.json` 同级）：
  `$XDG_CONFIG_HOME/yacr/plugins.json`（或 `~/.config/yacr/plugins.json`）以及
  `$XDG_CONFIG_HOME/yacr/plugins/<id>/{plugin.js,manifest.json}`。
- **安装/启用/禁用/卸载立即写盘，但下次启动才生效**；`restartRequired` 由
  `activeDecoder` 与 `sessionActiveDecoder` 的差异计算。没有热重载/热卸载，当前会话继续使用启动
  时加载的解码器。卸载是真正的目录删除；内置 `tch` 不能卸载。
- **载体限制**：只有原生 Wayland（`native-below`）支持插件管理器。X11/XWayland 走
  `dom-canvas`，`cad_plugin_status` 返回 `supported:false`、`carrier:"dom-canvas"` 和
  `plugin.unsupported_carrier: dom-canvas`，安装/启用/卸载全部拒绝；内置 `tch` 在 wasm 会话里
  仍 always-on。
- **证据边界**：以上是源码/契约事实；本轮**没有**运行真实 GUI 的 Options → Plugins 交互或
  像素验证（**NOT RUN**）。契约测试与门禁结果见 `plugins/tch/docs/vendor-plugin.md` §8.9 与
  `docs/adr/0029-plugin-manager.md`。

## 后端策略与原生 Wayland 子表面

`GDK_BACKEND` 由 `apps/app-linux/src/backend.rs` 在 GTK 启动前显式决议（**无静默回退**）：

- **未设（`Auto`）**：`WAYLAND_DISPLAY` + `XDG_RUNTIME_DIR` 同时存在 → **原生 Wayland**；
  否则仅有 `DISPLAY` → 解析为 X11，走 `dom-canvas`；两者皆无 → 明确报错（退出 2，**没有无头成功**）。
- **`GDK_BACKEND=wayland`**：显式接受（需要 `WAYLAND_DISPLAY` + `XDG_RUNTIME_DIR`，否则硬错，
  **不**回退 X11）。
- **`GDK_BACKEND=x11`**：显式接受，走 **`dom-canvas`** 载体（无原生 CAD 子表面）。
  **历史（2026-10-22–24）**：曾在 GTK/Tauri 初始化之前打印 `yacr: unsupported-backend: x11` + i18n 诊断并
  退出 **4**；该拒绝**不再产生**，不得拿旧二进制/旧证据冒充当前行为。
- **`dom-canvas` 的运行期失败仍显式拒绝**：WebView 无可用 WebGL2 时，前端经 `canvas_runtime_failed`
  上报，宿主输出 `yacr: unsupported-runtime: webgl2` + i18n 诊断并退出 **6**——没有空白 canvas、
  没有静默回退、不复活 X11 原生 child（判据：标记行第一，退出码辅助）。
- 其它值 / 大小写不符 / 空或含空白 / `wayland,x11` 之类的多后端列表：硬错（引用原值），退出 2。
- 仅 `Auto` 会把**解析结果**导出为 `GDK_BACKEND`，使 GDK 不能自行回退；用户显式值从不改写。

**实际**后端/协议身份由运行证据单独证明（`[probe] display backend … resolved=…` + 顶层
`wl_surface`/`wl_display` 对 + app-owned registry/子表面协议）。选择意图**不等于**运行证据。

原生 Wayland 的 CAD 分区是 **app-owned 子表面**：宿主自建 child `wl_surface` + `wl_subsurface`，
父级为 GDK toplevel 的 `wl_surface`；渲染器只接收该 child 的 live Wayland raw handles。

- **合成方向（生产，唯一）**：`yacr_wl_shim_create_child` **无条件**调用
  `wl_subsurface_place_below(subsurface, parent)`——CAD 在 DOM/WebView **之下**。旧的
  above-parent 排列与开关**已删除**，**无双模式**；每个 surface generation 重建时重放该调用
  （N>1 次 generation 的**运行期**重放仍 NOT RUN，仅代码路径验证）。
- **私有小 C shim**（`apps/app-linux/native/wayland_shim.{c,h}`）用系统 `wayland-client-protocol.h`
  包装；借用 GDK 的 `wl_display`，**不**新建连接、**不** `dispatch`/`roundtrip`/`flush`——
  **GTK 是唯一的事件分发者**（Default Queue）。
- **异步 registry + discovery 屏障**：registry 请求后追加 `wl_display_sync`；其 `done` 表示初始
  global 已送达。**缺失/过老的 global（`wl_compositor < v3`）是显式失败**，不会永远 Pending。
- **父级 commit 语义**：`wl_subsurface.set_position` 与 `place_below` 都是父级相对的双缓冲状态，
  在下一次**父级** commit 生效；宿主只请求 GTK toplevel `queue_draw`，**从不**自行提交 GDK surface。
- **顶层 alpha（生产必需）**：GTK toplevel 必须 `set_app_paintable(true)`、在 draw 中
  `set_opaque_region(None)` 并用 `Operator::Source` 透明清屏（`gtk_bridge/owner.rs::install_parent_alpha_clear`，
  无条件执行）；否则 `place_below` 的 CAD 永远不可见。
- **空 input region**：child 的 input region 为空，使 CAD 区域的指针/滚轮事件**穿透到 DOM**（`NULL`
  表示全表面输入，禁止）。输入本来就全部走 DOM；空 region 是**防御纵深**（CAD 绝不吞事件后无人转发）。
- **整数 DPR**：buffer scale 取 GTK 的整数 `scale_factor`；**只测过 `scale=1`**，DPR>1 与分/分数缩放
  **不支持、未验证**（显式）。真机 `scale=2` 另见 `docs/flatpak.md` §6 的
  NVIDIA + Wayland + WebKitGTK 2.54.1 显式同步 workaround（`apps/app-linux/src/nvidia_quirk.rs`）：
  workaround 已实现，但 `scale=2` 真机复测**仍未进行**（PENDING）。
- **生命周期不变量**：释放顺序 **presenter → subsurface → child surface**，且**早于** GTK parent
  unrealize；`Ready` 时每帧/resize 前做原生健康检查（shim/display 错误 + 当前 GDK 父 `wl_surface`
  身份），不健康则有序释放，绝不提交陈旧帧。
- **构造期 panic 边界（有界）**：wgpu-hal 30 在 `vkCreateWaylandSurfaceKHR` 失败时 panic，故对整段
  presenter 构造做有界 `catch_unwind`，诊断如实写 `presenter construction panicked: …`；仅在默认
  unwind（非 `panic = "abort"`）下有效，终态不重试。

## Tauri v2 能力/ACL 契约（chrome 核心插件权限）

Tauri v2 对**所有核心插件命令**做 ACL 校验：宿主没有 `capabilities/` 目录时，
`tauri-build` 生成空能力集，`plugin:event|listen` 之类的调用会被运行期拒绝。这不是 GTK/后端
问题，也不会自动回退。

chrome 只需要一条 **push-only** 的 `cad_event` 流（`apps/desktop-ui/src/host/invoke.ts` 是唯一
import `@tauri-apps/api` 的模块）：`@tauri-apps/api/event` 的 `listen`/`unlisten` 需要
`core:event:allow-listen` + `core:event:allow-unlisten`；**不需要** `emit`，也**不需要**
`core:default`。应用自定义命令（`cad_*`）不经 ACL，因此无需为它们添加权限。

Linux 宿主的能力文件是 `apps/app-linux/capabilities/default.json`，`windows: ["probe-window"]`；
窗口的子 webview（`probe-webview`）继承窗口能力，不需要单独条目。Windows/macOS/Android 宿主各有
同名文件，Android 指向 `main` 窗口。`tauri.conf.json` 的 `app.security.capabilities` 必须保持
缺失或 `[]`，否则构建可能改读配置、忽略能力文件。

**回归签名**（能力文件缺失/权限被删时）：

```
Command plugin:event|listen not allowed by ACL
```

→ 前端拿不到状态 → `inputLaneReady=false` → 不上报 CAD 矩形 → 原生 presenter 不初始化 →
`[probe] status backend=None ... frames=0` → 只剩**透明 CAD 层叠在桌面上**（DOM 诊断仍在，但无
CAD 像素）。判据以稳定标记行为第一依据，退出码辅助。

静态门禁 `scripts/check-tauri-capabilities.py` 检查四个宿主的窗口标签、能力文件形状、listen/
unlisten 授权、`app.security.capabilities` 与 `@tauri-apps/api/*` 导入白名单；它**不**构建、不运行、
不截图宿主，运行期 ACL 行为仍以实机证据为准。

## 原生 GTK/wgpu 分区与合成约束（DOM-on-top）

宿主把原生 CAD surface 合成在 GTK `GtkOverlay` 内的中央分区上，React `WebView` 承载 **同一棵 UI 树**；
二者 **co-visible**，且 **DOM/WebView 在上、CAD 原生子表面在下**（`place_below`）。

**z 序与透明度**：CAD 子表面被无条件压到父表面**下方**；它在该矩形内仍由 wgpu 绘制，但因位于 WebView
之下，DOM 可以在其上绘制浮层、半透明装饰与跨 chrome/CAD 边界的弹窗。GTK toplevel 必须保持透明
（app-paintable、空 opaque region、`Operator::Source` 清屏），否则下方的 CAD 不可见。

**生产透明不变量（来自真实缺陷）**：`.native-input` 的**所有祖先**在 CAD 分区矩形内必须透明——
`.shell`、`.workspace`、`.workspace__canvas` **不涂不透明底色**，各 chrome 区（ribbon/面板/命令行/状态栏）
自己涂不透明底。WP2 之后的手工测试曾发现 CAD 层不可见，根因正是这些祖先在视口区画了不透明底；
修复见 `6e4bf06`，并由 `apps/desktop-ui/test/metrics.test.ts` 的结构性回归测试钉住。新增布局**仍须**
遵守该规则，否则会再次遮住 CAD（像素复采有界 PASS：几何满亮度、无蒙层；见验证记录）。

**输入路由（单一漏斗，跨平台同构）**：CAD 原生表面**只负责显示**——它不接收任何 OS 输入。
`.native-input`（DOM）把 `pointerdown/move/up`、`wheel`、`contextmenu` 与键盘手势经 `probe_input` 转发给
会话；空 input region（Wayland）是防御纵深。因此中键平移是 `button=1` 的 DOM 事件。**注意**：这不是
“测试用了合成输入”的取巧——CAD 表面从架构上就不接收真实 OS 输入；**真实 OS 键盘/指针从未用于验证
任何输入路径**。

**WebView 默认行为必须抑制**：右键若不处理会弹 WebKitGTK 默认菜单（含 Reload——会重新挂载 UI 而 Rust
会话与原生表面仍在，属状态分叉风险）。现已：外壳范围抑制 `contextmenu`（输入框内保留，命令行仍可
复制粘贴）；拦掉 `Ctrl+R`/`Ctrl+Shift+R`/`F5`、`Ctrl±`/`Ctrl+0`、`Ctrl+P`、**`Ctrl`+滚轮**（页面缩放会
改变 DOM 矩形与比例，与每帧“绘图区必须匹配 DOM 矩形”的守卫冲突）。

**DOM 覆盖区的命中规则**（一条产品规则，ADR 0023 D2）：

- 不透明 chrome 控件：正常命中；
- 半透明装饰面板：`pointer-events: none` 让指针落到 CAD；面板内的交互控件用 `pointer-events: auto`
  显式收回。视觉即交互——看见图纸却点到死区是 UX 陷阱。

**不依赖原生命中穿透**：不使用 `WM_NCHITTEST`/`HTTRANSPARENT`（Windows 侧）也不声称具备点击穿透；
DOM 自己产生命中与事件，原生侧只消费队列。

**弹窗与浮层**：居中模态（about/textEdit/options）与锚定浮层（右键菜单、tooltip、跨边界下拉）现在都是
**同一 React 树的 DOM 覆盖层**（portal 到顶层 overlay），由 `cad_status.popup` 驱动显示。旧的“第二个
`tauri::Window` + 子 webview”机制已退役（`CadPopup::label` 只是冻结 wire 字段）。模态期间
`ShellState.popup` 仍是**权威 gate**（`probe_input` 除 `resize` 外与 `cad_command` 均拒绝 `popup.modal_open`），
UI 侧另有 `textFocus` / `popupOpen` 两个**独立**挂起理由。清除触发有**四条**：显式
`cad_close_popup`（含 Esc/关闭按钮）、webview reload/navigation、**渲染进程崩溃/失败**（WebKitGTK
`web-process-crashed`；崩溃既无 navigation 也无 close）、进程退出。关闭 affordance 挂在正文
error-boundary **之外**的最小 chrome 壳上，正文渲染失败时仍可关。

**CAD 分区的原生表面**：

- **原生 Wayland**：`GtkDrawingArea` 保持**非 native**（**不** `gdk_window_ensure_native`），宿主自建
  **app-owned `wl_subsurface`** 并只把该 child 交给渲染器（见上节）。
- **X11/XWayland**：走 **`dom-canvas`** 载体——没有原生 CAD 子窗口，也没有原生 CAD 会话
  （像素来自 WebView 内的 wasm 会话）。旧的原生 X child 窗口代码**编译/测试保留、运行时不可达**
  （`unreachable_since_dom_on_top`）。2026-10-22–24 的「GTK 初始化前拒绝、退出码 4」是**历史**。

两种路径都**不允许**在顶层窗口或 GDK-owned surface 上直接建 Vulkan swapchain，也**不做** CPU 帧拷贝。

- `.native-input` CAD 分区始终挂载，上报 `getBoundingClientRect()`（CSS px）+ DPR 作为
  `probe_input` 的 `resize`；序号单调递增。窗口 resize、DPR 变化、ribbon 展开/折叠、面板停靠、
  命令历史展开、清屏切换都会重报，宿主 `LayoutTracker` 据此保持一致，**滚轮缩放才会锚定光标**。
- 坐标区分 **CSS / canvas-local / world / physical** 四类，配合 DPR 与 metrics revision。
- **子表面物理尺寸权威**：只来自
  `cad_ui_core::layout::physical_content_size(rect, scale)`（渲染 target 用同一函数，故
  `texture == surface` 按构造成立）；**不**用 GTK allocation × buffer scale ——GTK 只分配整数
  逻辑像素而接受的 rect 可以是分数，5K/scale=2 下两条取整会差 1 物理像素，presenter 会拒绝每
  一帧、CAD 区透出桌面。`[probe] geometry` 行同时打印 `dom_physical` 与实际 `native_surface`，
  两者必须相等。
- **右侧导航坞是浮动 chrome**（2026-11-11）：`.navdock` 绝对定位覆盖在分区右缘
  （`--navrail-w`），不占分区宽度，`.workspace__canvas` 独占整行；dock 不透明、整列可命中；
  z-index 在 CAD 载体之上、`.palette-layer` 之下，浮动面板仍可盖住它。

### 合成回归夹具（不是产品开关）

旧的 opt-in 探针（`YACR_PROBE_DOM_ON_TOP` + `--probe`）**已删除**。现行回归夹具是
`apps/desktop-ui/src/stacking-regression/`，触发契约是**三件套，缺一即启动拒绝**：

1. `YACR_PROBE_STACKING=1`（**严格**等于 `"1"`；仅“存在”不够）；
2. init-script 注入 `window.__YACR_STACKING_REGRESSION__ === true`；
3. **真实 `--open` 会话**（显式图纸）。

`--probe` 或 `YACR_PROBE_ONLY` 与 `YACR_PROBE_STACKING=1` 同现 ⇒ **启动即拒绝**（夹具不冒充产品会话）。
一键采集用：

```bash
bash scripts/collect-evidence.sh --backend wayland --stacking-regression \
    --dwg "$(pwd)/fixtures/dwg/synthetic-four-lines.dwg" --fonts-dir "$(pwd)/fonts"
```

它会在 `wayland-stacking-regression/` 下记录 `run.log` 与四帧
（`initial.png`/`popup-open.png`/`after-synthetic-input.png`/`after-synthetic-input-later.png`），并在
`results.tsv` 记一行 `STACKING_REGRESSION`。夹具证明的是**合成与输入转发**（像素与准入计数），
**不是**视觉正确性、精度或 vendor 结论；UI 侧“DOM 测试”是 node:test 的源码结构/纯函数契约，
不是运行时 DOM 挂载。


## 外壳结构（P4 设计）

自上而下：标题/QAT → 功能区（选项卡→面板）→ 图纸标签 → 工作区（原生 CAD 分区 + 浮动面板层 |
右侧导航栏）→ 模型/布局标签 → 命令行（含补全；F2 另行打开只读命令历史文本窗口）→ 状态栏。所有用户可见文案来自
`crates/cad-ui-core/i18n/{zh-CN,en}.json`，组件内不写死文案。

无文档时，开始页（`StartPanel`）是覆盖整个工作区的**全幅不透明页面**（详见
`docs/handoff-archive/2026-12.md` 2026-12-16 条目）：它压住其下的 CAD 分区，不在启动欢迎页上
显示空白画布/十字光标；`.workspace__canvas` 仍保留在下面以维持宿主会话与 `OPEN`/`NEW` 能力，
但视口层的导航坞/域工具栏/域托盘在开始页隐藏。属性/图层/诊断/外部引用/字体五个面板由共享的
`apps/desktop-ui/src/components/PaletteWindow.tsx` 包成非模态浮窗，默认贴绘图区左缘、可拖动、
可调宽。浮窗位于 `.native-input` 之后的绝对定位 `.palette-layer` 内，**不占布局空间**，因此
开关/移动/调宽都不会改变 CAD 分区矩形，也不会触发宿主重排或重绘原生表面。

功能区面板带为**固定高度**（`--ribbon-h`，`apps/desktop-ui/src/style.css`），所有选项卡一致，
切换选项卡**不改变** chrome 高度（因而不会重报 CAD 分区矩形）；小按钮在固定高度内按列优先网格
**横向**排布，超宽时面板带横向滚动、不静默丢命令。变体下拉目前仍是**带内浮层**（绝对定位于面板
body 内，Escape/点击外部关闭）；DOM-on-top 之后这不再是硬约束，但也没有迁移理由。契约测试见
`apps/desktop-ui/test/ribbon.test.ts`。

功能区**收起后**不再留下一条指向空白的选项卡条：同一行（`--ribbon-bar-h`，26px，与选项卡条共用
一个 token）退化为 AutoCAD 简洁模式式的**菜单栏**——选项卡名成为顶层菜单，每个下拉由该选项卡
自己的 `RIBBON_TABS` 面板经 `src/ribbon/ribbon-menu.ts` 的 `ribbonMenuEntriesFor` 投影而来
（面板 item 数 ≥ `RIBBON_MENU_SUBMENU_MIN` = 7 时折叠为子菜单项，带 `variants` 的 item 再开一级
子菜单），派发/启用/拒绝文案仍只走 `runItem`/`itemEnabled`/`unavailable`。行高不变，所以收起与
展开的分区矩形相同；下拉是 `position: fixed` 的 DOM 覆盖层（`src/ribbon/ribbon-menu.ts` 的
`placeRibbonMenuLevel` 复用 `placeContextMenu` 的翻转与夹取，子菜单放不下时翻到父行的**左缘之外**
而不是盖在父菜单上；`ribbonMenuMaxHeight` 把每层高度裁到锚点下方，因此只会向下展开；指针在
子菜单父行停留 `RIBBON_MENU_HOVER_OPEN_MS`（220ms）后自动展开该子菜单，悬停其他行则收起不属于
它的子菜单），不参与布局高度，菜单打开期间 `.ribbon` 临时提升层级以盖住图纸标签与工作区。契约
测试见 `apps/desktop-ui/test/ribbon-menubar.test.ts`。

## 响应式 / 移动端

`apps/desktop-ui` 仍是**一套 React 树**；桌面与移动只是**同一批组件的两种呈现**，**只按屏幕宽度**
切换。单源：`apps/desktop-ui/src/layout/layout-mode.ts` 的 `MOBILE_MAX_WIDTH = 1024` /
`MOBILE_MEDIA_QUERY = '(max-width: 1024px)'`（`max-width` **含端点**，1024 是最后一个 mobile 宽度）；
`data-layout="mobile"|"desktop"` 只由 `use-layout-mode.ts` 写到 `document.documentElement`（`<html>`）
一处，由 live `matchMedia` 订阅驱动，**resize 即时翻转、不 reload**；`main.shell` 不携带该属性，
紧凑样式用 `:root[data-layout="mobile"]` 守卫。

移动树：`.mobile-topbar`（浮动菜单按钮，**无顶栏**，绘图区从屏幕顶端开始）→ ribbon **drawer**（in-DOM
覆盖层：标签 chip + 2 列触摸网格、≤ `68dvh`、44 px 目标，起始位置在按钮带下方）→ 全幅 `Workspace`
→ `.mobile-commandbar`（唯一底部组件），另有底部 sheet 层（`.properties-layer` 属性面板、外部引用、
字体、BIM；属性是唯一保留的调色板，`PROPERTIES`/Ctrl+1/抽屉入口都通向它）；
**不渲染**标题栏、桌面 ribbon 带、文档/布局标签、状态栏、dock。命令行规则只在
`apps/desktop-ui/src/commands/command-line-model.ts` 一处，桌面 `CommandLine.tsx` 与
`MobileCommandBar.tsx` 都从它渲染。Android 宿主发布 `--yacr-safe-bottom`，由 `.mobile-commandbar` 消费。

浏览器 bundle 的布局/DOM 验收（`scripts/build-web-ui.sh` + `scripts/web-ui-smoke.cjs`，Chromium +
**SwiftShader 软件渲染**）与 NOT VERIFIED 边界见
[`docs/validation-mobile-responsive-2026-10-28.md`](validation-mobile-responsive-2026-10-28.md)。
**不是**移动端或 GPU/像素验收；CI 未接线。

## 支持范围

**命令准入以 Rust 为唯一来源**：前端启动时经 `cad_commands` 取
`cad_ui_core::session::admissible_names()`（`COMMAND_TABLE` + 别名，见
`crates/cad-ui-core/src/session/commands.rs`），**不再**手写 `OPEN`/`FIT` 白名单；宿主未应答前目录为空，
所有命令显式 unsupported（不是默认放行）。文件级选择器
`NEW`/`SAVE`/`SAVEAS`/`QSAVE`/`PLOT`/`EXPORT`/`PRINT` **不再按“宿主所有”排除**：宿主在 `cad_status`
里发布 `canNew`/`canSave`/`canPlot`（能力 × 实时状态），chrome 只按这三个布尔准入，并给出真实的
拒绝原因键（`linux.busy` / `plot.no_document` / `command.unsupported`）。Linux 宿主的保存目标是
**XDG portal `save_file`** 对话框（`apps/app-linux/src/platform/save.rs`），`SAVE` 写出**有损 DXF**，
`PLOT` 按扩展名写 SVG/PDF（`.png` 仍由 CLI 专有，GUI 显式拒绝）。

- **可从 chrome 触达**：`OPEN`（`--open` 真实打开漏斗，或原生 portal picker 见下节）、`FIT`、`PAN`、
  `SELECTALL`、`UNDO`、`REDO`、`ORBIT`、`ZOOM`、`OSNAP`（**F3** 同义，切对象捕捉总开关）、
  `GRID`（F7）、`SNAP`（**F9**，栅格捕捉）、`SNAPUNIT <value>`（捕捉间距）、`ORTHO`（F8）、
  `HOVERPREVIEW`（状态栏「悬停预览」开关，默认开），以及
  交互工具 `LINE`/`CIRCLE`/`ARC`/`MOVE`/`COPY`/`ROTATE`/`SCALE`/`MIRROR`/`OFFSET`/`TRIM`/`EXTEND`
  （经 `InteractionRequest::BeginDraw`）与 `MEASURE`（Distance）。
- **交互语义**：工具激活后画布单击 = 取点（`CapturePoint`，不再是选择）；`Enter` = `CONFIRM`，
  `Esc` = `CANCEL`（`CANCEL` 的捕获态在提交**之前**采样：有 draw/measure 捕获时只取消工具，不转发宿主
  open-cancel）；状态栏显示 `status.tool`（机器键 `draw.*`/`measure.*` + 已取点数 + 可确认性）。
  提交语义：**绘制/编辑工具不会自动提交**，必须显式 `CONFIRM`（`cad_app::SessionState::capture_point`
  对 `Drawing` 恒返回 `false`）；测量工具按自身 `auto_ready` 自动提交。
- **指针手势按设备仲裁（ADR-0014 决策 B + 2026-11-01 修订）**：前端按**每个事件**的
  `PointerEvent.pointerType`，在 `pointer_down`/`pointer_move`/`pointer_up`/`pointer_cancel` 上附带可选
  `device: "mouse" | "touch" | "pen"`；字段缺失或未知值一律按 **mouse**（旧宿主/旧前端行为不变）。
  判定是**逐事件**的——触摸屏笔记本上用鼠标仍是鼠标语义。默认矩阵（所有载体一致，只有传输层不同）：

  | 设备 | 主键 / 单指拖拽 | 平移 | 缩放 |
  |---|---|---|---|
  | mouse | 2D = 框选（左→右 WINDOW / 右→左 CROSSING） | 中键拖拽（2D/3D） | 滚轮 |
  | touch | 单指拖拽 = 平移；tap（阈值以下）= 选择/取点 | 单指拖拽 | 双指 pinch |
  | pen | 同 mouse | 中键拖拽 | 滚轮 |

  框选（≥4 逻辑像素）按住时画橡皮筋：走 **renderer overlay**，`BOX_SELECT_DRAW_ORDER`；WINDOW 蓝实线、
  CROSSING 绿虚线；`Shift` 拖拽 = 加选，否则替换。**默认框选只属于 mouse/pen**：`Touch` 的主键拖拽
  **从不框选**。3D 左键拖拽仍是**轨道旋转**（3D 框选显式 NOT IMPLEMENTED）；阈值以下仍是单点 pick。
  Secondary/Back/Forward 的拖拽行为仍**未改**（仍为平移；AutoCAD 该位置是右键快捷菜单，未实现）。
- **双指 pinch（2026-11-01）**：第二个触点按下时前端发**一次** `pointer_cancel`（结束当前单指手势/工具），
  此后连续发 `pinch` 输入 `{x, y, dx, dy, scale}`：`x,y` = 中点（element-local CSS px），`dx,dy` = 相对上一条
  `pinch` 的中点位移（逻辑 px），`scale` = 距离比增量（`1.0` = 不缩放，`>1` = 放大）。触点数少于两个时
  再发**一次** `pointer_cancel`；pinch 期间**不**逐指针转发 move/up（也不为第二根手指发 `pointer_down`）。
  宿主收到 `pinch` 只做「取消活动工具 + 按 `dx,dy` 平移 + 以中点为锚按 `scale` 缩放」，**从不框选、
  不提交捕获**。触控板 pinch 仍是 **Ctrl+滚轮**（原本已转发）。
- **`interaction.leftDragPans` 偏好（默认 false）**：Options → Drafting 的布尔项 “Left-drag pans” /
  「左键拖动平移」。开启后 **mouse/pen** 的 2D 主键拖拽改为平移（不再框选）；touch 本来就是平移。
  宿主**每次派发**都从有效 viewer config 读取（`HostCore::left_drag_pans()`），因此原生与 wasm 载体行为一致。
  **诚实上限**：Android 无弹窗宿主且配置不持久，选项既不可达也不可保存（只跑默认关闭行为）；Web 的
  Options 可用，但只在会话内持久。真实触摸硬件/设备运行 **NOT RUN**（见 `docs/compatibility.md`）。
  输入模态总览与完整契约见 [`docs/input-modality.md`](input-modality.md)。
- **选择要求**：编辑类工具需要先有选择；空选择在确认时由 `cad_app`（`DrawTool::is_ready`）显式拒绝，
  UI 不预判、不静默丢弃。
- **仍未接线**：`ZOOMIN`/`ZOOMOUT` 别名（router 名为 `ZOOM`）、测量子类型
  `DIST`/`PLINE`/`ANGLE`/`AREA`、`SELECTIONPREVIEWLIMIT` 式预览上限、`PREVIEWFILTER` 的锁定图层/xref
  排除、Secondary/Back/Forward 拖拽的右键行为（右键**快捷菜单**已实现；鼠标 Secondary 拖拽仍是平移）。
- **已接线（2026-10-25）**：`GRID`（F7，只切显示栅格）、`SNAP`（F9，会话级栅格捕捉：取点 X/Y 量化到
  `SNAPUNIT` 间距的最近整数倍，`z` 不变；实体拾取步骤不捕捉）、`SNAPUNIT <value>`（正的十进制间距，
  语法与 `ZOOM` 数值部分相同，非法值显式拒绝）、`ORTHO`（F8，把下一点约束到
  上一点的水平/垂直方向，仅 XY；顺序为对象捕捉 → 栅格捕捉 → 正交）、图层面板（`LAYER` 打开浮动
  面板窗（默认贴左）：搜索、临时显隐、恢复、设为当前层；走 `cad_layers`/`cad_set_layer_visible`/`cad_restore_layers`/
  `cad_set_active_layer`，IPC ack 只代表**入队**，面板随后回读权威投影）、右键快捷菜单（复制/剪切/粘贴、
  全选/删除/特性、缩放到范围/平移、放弃/重做、重复上一命令；全部走同一 `runCommand` 漏斗）。
- **只读**：不写回 DWG；未知命令走既有 not supported 路径，不空成功。
- 语言切换（chrome 文案）已接线；**运行时语言切换不重排 Rust 宿主的宿主侧字符串**（见限制）。
- 导航复用**同一权威底图**（GPU-resident、同一 DB revision）；新 overlay 输入未提交时呈现完整
  resident 场景并以 `FrameCompleteness::PendingOverlayInputs` 显式标记（2026-10-25 更正：后缀**不再**
  截断/省略，旧 `BaseOnlyPendingOverlays` 行为导致悬停图元在鼠标移动时闪烁），
  `PresentedFrame.view_revision` = 实际 camera。

## 原生文件选择器（portal helper）与授权

`OPEN` 使用桌面 **native portal picker**。该路径需要一个**已授权的 portal helper**，使用
**transient**（一次性）工具，并要求**用户可观察**的交互确认；它**不修改默认权限**——脚本与文档
**不**对 `PermissionStore`/portal 做常驻授权变更。运行需要真实显示与桌面会话；
**无显示的 SSH/无头环境不受支持**。

## 证据机制（真实 GPU 路线）

宿主内置 env-gated 证据驱动：`apps/app-linux/src/evidence.rs`（`YACR_PROBE_EVIDENCE` 合成输入/
resize/minimize/restore；`YACR_PROBE_LIFECYCLE` 生命周期；**`YACR_PROBE_TOOL_EVIDENCE`** 交互工具
端到端——读真实 `cad_status` 基线 → `cad_command LINE` → 两次合成点击取点 → `cad_command CONFIRM`
→ 读回 `entityCount`，通过判据是**真实实体数增量**且 `tool` 回到 `null`，**非**伪造），以及 host telemetry 日志
（`[probe] …` 行，`YACR_PROBE_CAD_LOG` 输出 JSON 状态，`[probe] geometry …` 记录 DOM rect/容器/DrawingArea/
origin/scale/extent）。原生 Wayland 身份由协议日志（`WAYLAND_DEBUG=client` 的 child
`wl_surface`/`get_subsurface`/`set_desync`/`set_position`/`place_below`/空 `input_region`）+
适配器遥测证明；**原生视觉**由自身同 UID 的 Mutter `ScreenCast`（不改安全策略、不装包、不提权）
捕获的合成帧佐证（**有界截图视觉 PASS**，无 golden/精度声明）。

**X11/XWayland（`dom-canvas`，2026-10-24 起）**：宿主正常启动，CAD 像素来自 WebView 内的
wasm(WebGL2) 会话。本会话里 X11 抓屏（`ffmpeg -f x11grab`、`gnome-screenshot` 的 X11 回退）**全黑**，
所以**两种载体统一**用同 UID Mutter `ScreenCast` 抓帧。**证据上限**：agent 侧输入注入在本会话**不可用**
（`xdotool`/`ydotool` 的点击与滚轮到不了任何应用，连 GNOME 顶栏也无响应），因此**没有** agent 可复现的
输入帧或像素差；**2026-10-24 用户手动测试（用户报告，非 agent 抓帧）**：X11 宿主上滚轮缩放与拖拽平移
工作正常。结论只能写「**用户手动确认可操作**」，**不得**写「X11 已验收」。
`apps/app-linux/scripts/x11-window-grab.c` 是**历史工具**（X11 `XGetImage`），当前路径不用它，其产物
**不得**冒充本轮证据。

**一键自动采集**：`scripts/collect-evidence.sh` 自动完成「构建 → 启动真实 `yacr`（`--open`，非
`--probe`）→ 截图 → 汇总日志」。**两种载体都按真实运行采集**：原生 Wayland 与 X11(`dom-canvas`) 都用
`scripts/screencast-capture.py`（同 UID Mutter `ScreenCast`）抓**整屏合成帧**（`wayland-frame.png` /
`x11-frame.png`），输出 `${YACR_EVIDENCE_ROOT:-/tmp/opencode}/yacr-evidence-<UTC>Z/`（`results.tsv`
逐后端记录真实 verdict/退出码/截图是否产出（含失败原因）+ `README.md`）。拒绝按**稳定标记行**
分类（退出码仅辅助）：当前 `yacr: unsupported-runtime: webgl2`（退出码 6）→ `UNSUPPORTED_RUNTIME`；
历史 `yacr: unsupported-backend: x11`（退出码 4）→ `UNSUPPORTED_BACKEND`，**仅为旧二进制/旧构建**
保留解析。契约测试 `python3 scripts/test-collect-evidence.py`。该脚本以同 UID 会话运行；
**2026-10-23 授权放宽**了提权/root/装包/解锁，但仍**禁止**虚拟或无头显示冒充真实会话证据、
**禁止**软件渲染冒充真实 GPU；无真实显示时非零退出；截图仅本地保存，不代表视觉正确性。
ScreenCast 帧为**整屏合成**（`RecordMonitor`），会含桌面上其它窗口。

### 应用内整窗截图（测试契约，2026-12-08）

如果只需要**应用内容区**（CAD 层 + React UI，不含 OS 标题栏/桌面其它窗口），不需要系统截图
工具，也不需要解锁屏幕，用应用内合成路径：

```bash
bash scripts/capture-full.sh \
  --dwg fixtures/unpublic/test-hatch-render.dwg \
  --out /tmp/opencode/yacr-full.png --at 20
```

- `cad_capture_full` 是共享 host-read：`{ width, height, pngBase64 }`；
- Linux `native-below`：Rust CAD 回读 + **WebKitGTK `WebView::snapshot(Visible,
  TRANSPARENT_BACKGROUND)`**，按 DOM rect 把 CAD 放到 UI 下面合成；不读桌面 framebuffer；
- 脚本只证明「真实打开文件 → 写出合法 PNG」：校验 PNG 签名和
  `[probe] full capture: wrote=`，**不**声称视觉正确；人工/Observer 复核仍必需；
- 输出是 **WebView 内容区**（物理像素；本次 1853×1011），不是整屏/多窗口证据；整屏证据继续用
  `collect-evidence.sh` 的 Mutter ScreenCast；
- X11/XWayland（`dom-canvas`）、Windows/macOS/Android 目前按
  `unsupported-runtime: fullCapture` 显式拒绝（各自的 WebView snapshot API 尚未接线）；
- 2026-12-08 实跑：`fixtures/unpublic/test-hatch-render.dwg` → 1853×1011、494135 B、
  sha256 `d8464dd5548661ca833bc8647051f2a141963f88fc4053751984603cc22c7645`；UI ribbon、
  命令行、状态栏与 CAD 视口对齐；图纸缺少 BMP 的 `resource.missing` 是图纸自身诊断。
  两次独立运行字节一致（同一输入/布局）。
- 静态契约：`python3 scripts/test-capture-full.py`（由 CI core-quality 执行）。

### 本轮 DOM-on-top 生产证据（2026-10-23，有界）

见 [`docs/validation-dom-on-top-production-2026-10-23.md`](validation-dom-on-top-production-2026-10-23.md)：

| 证据目录（`/tmp/opencode/`） | 内容 | 判读 |
|---|---|---|
| `yacr-evidence-wp2-final6` | X11 拒绝（exit 4 + 标记行）；Wayland 生产帧；stacking 夹具 4/4 帧 | Wayland 帧 PASS（带 caveat） |
| `yacr-evidence-wp3-final1` | Wayland 生产帧（DOM 覆盖层/about） | About 帧 PASS |
| `yacr-evidence-wp3-textedit4` | `popup_textedit_pass=1`、`EVIDENCE\PEDIT` 往返、2 张 textEdit 帧 | **INVALID wrong-window** |
| `yacr-evidence-wp3-fix1` | 透明修复后的构建与运行日志（Vulkan/P620、entityCount 4） | 截图缺失（屏保抑制 ScreenCast） |
| `yacr-evidence-recapture1` | 透明修复后复采：生产视口/About/hover/minimize/textEdit 帧 + X11 拒绝行 | **有界 PASS**（A 几何满亮度、无蒙层；C About PASS；D textEdit 编辑器未像素证明；B 箭头抑制非确定性） |

> 表中「X11 拒绝」行是 2026-10-23 当时的后端行为记录（历史）。2026-10-24 起 X11 走
> `dom-canvas`，复跑会得到**真实运行**行（`x11-frame.png`）而不是 `UNSUPPORTED_BACKEND`。

**透明修复后的像素复采与 Observer 重判已执行（有界）**：遮挡 bug 修复**像素验证 PASS**——满亮度
fixture 几何直接透出生产 DOM 视口、无蒙层；About in-DOM 覆盖层 PASS。**未升级**：textEdit 编辑器
内容（host-initiated open 降级 fallback）、光标抑制确定性、Wayland 最小化/还原恢复。
证据边界固定为 **GNOME/Mutter + Quadro P620 + `scale=1`**；其它合成器、分数缩放、多显示器、vendor、
精度、性能均无结论。


## 验证状态与限制（不夸大）

- **Linux 原生 Wayland 真实可运行**；**X11/XWayland 自 2026-10-24 起走 `dom-canvas`**（宿主启动、
  **用户手动确认**滚轮缩放/拖拽平移可用——用户报告，**无** agent 抓帧或像素差证据；2026-10-22–24 的
  显式拒绝（exit 4）为**历史**）；
  Windows 是**已实现但视觉未验证**的宿主（Tier 0 编译门禁 + Wine 拒绝 smoke，见
  [`docs/windows-app.md`](windows-app.md)）；macOS/Android/Web 都是显式 NOT IMPLEMENTED 占位，
  不是可运行 GUI 产品。
- **仅 OPEN/FIT + 原生导航接线**；其余 UI 能力未接。**不是完整 CAD 产品**。
- 运行时语言切换不能重排宿主侧字符串（宿主启动时读一次 `YACR_LOCALE`）。
- **原生 Wayland 有界运行已执行（有界、分区）**：scoped `cargo check --all-targets`、`cargo test --lib`
  （`app-linux` **58/58**、`cad-ui-core` **61/61**）、clippy（0 warning）、wasm32 cfg 隔离、
  `check-architecture.py`、`check-i18n.py`、scoped `fmt`；原生 `--probe`（物理 Vulkan P620、真实 child
  `wl_subsurface` 协议身份）；原生 **CAD `--open`**（4 实体、`current_scene`、`error=None`）+ **9 个合成 DOM 输入**
  （全 `accepted`，相机实际改变——**≠ 真实用户指针像素精度验收**）+ resize 遥测；强制 **overlay** 生命周期
  释放/重建/恢复（**非** toplevel `wl_surface` 替换）；几何修复后 **Observer 有界截图视觉 PASS**；X11 运行回归
  PASS。退出码按 case：原生 baseline 捕获后 SIGTERM **143**，resized 与 X11 **自然 0**。完整命令/退出码/日志/
  边界见 `docs/validation-native-wayland-2026-10-16.md`。**历史证据**：此项的 X11 运行回归属
  CAD-on-top 时期；此后 X11 在 2026-10-22–24 被显式拒绝（exit 4），2026-10-24 起改走 `dom-canvas`。
  旧结论不得当作当前 X11 证据。
- **退出期 `corrupted double-linked list`：WebKitWebProcess/Mesa，不是 yacr（2026-11-08 定位）**：
  关窗后终端可能在 `run event: Exit` 之后打印该消息。`YACR_PROBE_LIFECYCLE=close`（真实
  `window.close()` 路径）的有界关窗运行 **18 次复现 2 次**，**主进程退出码始终 `0`**，消息总在主进程
  退出后出现 ⇒ 来自 WebView 子进程，而不是 yacr 的 presenter/释放路径。本机
  `/var/crash/_usr_lib_x86_64-linux-gnu_webkit2gtk-4.1_WebKitWebProcess.1000.crash`
  （`Signal: 6 SIGABRT`；该 core 早于本轮复现，仅作同类佐证）的栈为
  `malloc_printerr("corrupted double-linked list") → _int_free_chunk → libgallium-26.0.8 →
  gbm/dri_gbm.so → libwebkit2gtk-4.1 → __run_exit_handlers → exit`：**WebKitWebProcess 在 `exit()` 的
  atexit 里拆除 EGL/GBM(DRM) 时踩坏 Mesa 堆**。上游对应 WebKit 305909 / 315577
  （`PlatformDisplay::terminateEGLDisplay`、`DRMDeviceManager` atexit 竞态），2026-09-24 修复、**2.54.1+**
  才有；本机 `libwebkit2gtk-4.1-0 2.52.6-0ubuntu0.26.04.1` 在受影响范围内。WebKit 2.45.4 起不再对辅助
  进程使用 `--die-with-parent`，子进程因此能活到 atexit，这条消息才可见。
  **未证实规避**：`WEBKIT_DISABLE_DMABUF_RENDERER=1` 的关窗 A/B 为 **0/10 vs 基线 0/10**，不足以证明
  有效，宿主**不**内置该开关，也**不**用 SIGKILL 辅助进程掩盖；上游修复只有升级 WebKitGTK 到 2.54.1+。
  yacr 侧的 presenter → child `wl_surface` → GTK parent 释放顺序未变（见 ADR 0011）。边界：仅本机
  GNOME/Mutter + P620 + `scale=1` 的 18 次有界运行，**无** ASAN/valgrind 全量退出审计；该子进程 abort
  不改变 yacr 退出状态，但上游同类报告出现过运行期 SIGSEGV，**不得**写成“无害”。
- **Wayland buffer 尺寸约束（2026-11-12）**：`wl_surface.set_buffer_scale(n)` 要求 buffer 尺寸是 `n`
  的整数倍；违反是 `wl_surface` error 2（`invalid_size`），并且**杀死整条连接**（不是每帧失败）。
  `physical_content_size` 在 5K/`scale=2` 上会得到奇数（真机 3963×1645），所以 CAD 子表面物理尺寸
  现在向上对齐到整数 buffer scale 的倍数，再由该物理尺寸反推逻辑尺寸，使 render target 与子表面
  仍然相等（单一尺寸权威不变）。
- **CSS 视口 ≠ GTK 逻辑像素（2026-11-12）**：GTK3 的 `text-scaling-factor`（用户机 = 1.25）会被
  WebKitGTK 转成 **page zoom**（`fontDPI/96`），因此 `window.devicePixelRatio` 是
  `GDK 整数 scale × text-scale`（用户 5K：2×1.25 = 2.5），CSS 视口 = GTK 容器 / 1.25。
  宿主现在用前端上报的 `dpr` 作为 CSS→device 的唯一权威，并用 `dpr / GDK scale` 换算 GTK 边距、
  drawing-area 守卫与子表面原点；物理尺寸仍按整数 buffer scale 向上对齐。**GTK 边距与守卫必须来自
  同一个覆盖后的 GTK 矩形**（前缘 `floor`、后缘 `ceil` + 1e-3 逻辑像素 epsilon，尾随 inset 吸收
  余数）：最近取整会在小数边上留下 1 物理像素缝隙，二次取整则会让 allocation 少 1 px、守卫失败、
  CAD 全透明（`frames=0`）。本机 `text-scaling-factor` 1.25 的 A/B 已复现并验证
  （`dom_physical=1853x678`、`native_surface=1853x678`、`margins top=218`、frames 正常）；
  真机 5K/`scale=2` 复测 **用户报告 PASS（2026-11-12）**，无 agent 抓帧/像素证据。GTK3 只提供
  整数 scale，
  WebKitGTK 2.54 不使用 `wp_fractional_scale_v1`，因此**分数显示缩放本身**仍未验收；本修复处理的是
  page zoom / text scaling 造成的 dpr 差异。详见 `docs/handoff-archive/2026-11.md` 2026-11-12。
- **仍未运行 / 未支持**：**DPR>1/分数缩放**（只测 `scale=1`；5K 报告已定位并修代码，但真机复测
  NOT RUN）、GTK **toplevel**
  替换、GPU 设备丢失、vendor 广度、几何/像素精度、性能/60fps、跨平台、打包、vendor/golden。
  **不得**据此宣称“完整原生 Wayland CAD 支持”。
- **DOM-on-top 迁移（WP1–WP4）已落地并提交**（2026-10-22/23）：`cad-ui-core` popup/launch/admission、
  新 crate `cad-desktop-shell`、React UI 归并 `apps/desktop-ui`、Wayland `place_below`、Windows
  child-HWND 宿主。门禁：Tier 0 编译全 rc=0（含 Windows msvc `clippy/check/build`、mingw `build`、
  wasm 空壳 check、i18n 716 键、file-size 851）；Linux 生产 Wayland 有界运行与 Observer 判读见上表与
  [`docs/validation-dom-on-top-production-2026-10-23.md`](validation-dom-on-top-production-2026-10-23.md)。
  **透明修复后的像素复采有界 PASS**（几何满亮度、无蒙层；About 覆盖层 PASS；textEdit 编辑器
  内容未像素证明、光标抑制非确定性）；UI “DOM 测试”是源码结构/纯函数契约，不是运行时挂载。
- **Windows**：实现完成，但视觉/运行时 **NOT RUN**，上限为 Tier 0 编译 + Wine 拒绝合同 smoke；
  真 Windows 上的 spike-1/4/5 **PENDING user real-Windows spike**。Wine 不能验收透明/层序/视觉
  （DComp stub，bug 55432/58921）——任何 Wine 像素结论必须写
  `NOT VERIFIED (Wine limitation, bug 55432/58921)`。
- **DOM-on-top 之后仍未运行 / 未支持**：DPR>1/分数缩放（只测 `scale=1`）、N>1 次 generation 的
  运行期重放（仅代码路径验证）、toplevel 替换、GPU 设备丢失、动态 opaque region/合成开销、
  vendor 广度、几何/像素精度、性能/60fps、跨合成器。
- **最终 Oracle（W3 attempt3）：ACCEPT-WITH-LIMITATIONS（无 blocker）** —— **有界本地验收**（GNOME/Mutter +
  Quadro P620 + `scale=1`），不是完整产品/跨平台/vendor/golden/性能验收；X11 视觉**未**由 observer 判读
  （仅运行证据 PASS）。X11 的 `dom-canvas` 也仍只有**用户手动确认**，无 agent 像素/输入证据。
  **该终判属本轮之前的合成方式**（CAD-on-top）；DOM-on-top 的终判见生产验证记录。

- **P6 最终验证已执行（有界、分区）**：前端 43/43 + 构建、`cargo fmt/clippy`、四个 Python 门禁与十个
  Python 契约（含 18 项迁移守卫）、`--locked` 编译/wasm/workspace 测试（1825 passed/0 failed/19 ignored）、
  真实硬件 GPU（Quadro P620 / Vulkan / 真实 GTK XWayland）的 open+渲染 smoke、原生分区生命周期
  （forced unrealize→新 XID + generation 2、自然 exit 0）、外部 WM minimize→restore 与真实 resize；
  完整命令/退出码/日志见 `docs/validation-react-linux-migration-2026-10-16.md`。**历史证据**：该 XWayland
  运行路径在 2026-10-22–24 被显式拒绝（exit 4），2026-10-24 起改走 `dom-canvas`；无论哪种状态，
  旧结论都不得作为当前后端结论。
- **仍未验证 / 未支持**：vendor DWG 兼容、精确视觉 golden、`input→visible` 性能、60fps 声明、
  真实鼠标光标锚定像素验收、真实 portal picker、设备丢失/跨平台一致性、打包。**gate 结论**：Gate P6
  attempt2 **ACCEPT-WITH-FIXES**（文档限定已应用）；observer 终判所观察截图**无重大视觉缺陷**；
  **有界本地 Linux 迁移验收通过**，**不是**完整 CAD 产品/跨平台/vendor/golden/性能验收。应用侧
  `unminimize()`+强制 unrealize 序列**未解决**。
  旧桌面 UI 阶段的视觉/性能数字属历史证据，不能移植为 React 宿主结论。
- 旧桌面 UI 真实 GPU 测试套件与其多进程 runner 已退役，**无 cargo-test 等价替代**；P6 的真实 GPU 程序
  由 env-gated 证据驱动 + 硬件 Vulkan 完成，**不得**用软件后端或旧结论冒充，也不等同于旧 7 用例套件。
- 不承诺跨语言稳定 IPC；不扩张系统权限。

## 隐私 / 锁状态

截图/证据**仅本地保存，未上传**。脚本不改变会话锁状态；不得声称 always locked。
