# ADR 0120：Linux X11/XWayland 回到 `native-below`（托管 X11 顶层 CAD 窗口）

- 状态：**Accepted（2026-12-15）**。已实现于 `apps/app-linux`，并有本机
  X11/XWayland + 真实 GPU 截图证据；边界见第 6 节。
- 相关 ADR：[ADR 0023](0023-dom-on-top-cross-host-composition.md)（DOM-on-top 合成模型）、
  [ADR 0024](0024-dom-canvas-wasm-cad-path.md)（`dom-canvas` 载体；其 Linux X11 桌面选择被本文修订，
  浏览器 `app-web` 路径不变）。
- 证据：`docs/validation-x11-native-below-2026-12-15.md`、
  `docs/evidence/linux-x11-native-2026-12-15/`。
- 需求：`CAD_IMPLEMENTATION_SPEC.md` §21（React 树不按平台分叉；`native-below` 或 `dom-canvas`
  都是已建模载体，由宿主数据标志选择）。

## 1. 背景与复现结果

ADR 0024 曾将 Linux X11/XWayland 切到 `dom-canvas`（wasm/WebGL2）。本机
`docs/validation-gui-x11-2026-11-28.md` 记录该载体因 WebGL2 不可用按
`yacr: unsupported-runtime: webgl2`（退出码 6）拒绝。2026-12-15 重新研究 X11 原生路径，
在本机 GNOME/Mutter Wayland + XWayland（`GDK_BACKEND=x11`）+ Quadro P620 上确认：

1. **同一个 GDK toplevel 里的 sibling 子窗口不能 alpha 合成**：透明 WebKit 子窗口会覆盖
   CAD 子窗口的像素，合成器只看到透明洞，显示应用背后的内容（对应 2026-10-22 失败现象）。
2. **Mutter 把 override-redirect X11 窗口合成在 managed 窗口之上**，与 `XQueryTree` 的根栈序
   无关（把 override-redirect CAD 窗口移到 owner 区域会盖住 DOM；根栈查询它在 owner 之下）。
3. **`_NET_WM_STATE_BELOW` 是全局底层**：managed CAD 窗口若带 BELOW，另一个位于 Yacr 之后的普通
   窗口会出现在透明 CAD 区域（实测 OpenCode 在其后，CAD 区域显示黑色）。因此必须保持在普通层中
   紧邻 owner 之下，而不是全局 below。
4. **depth-32 WebKit 子窗口的透明重绘**：若不清屏，半透明 DOM 像素（`rgba(...,.55)`）在每次
   repaint 上累积 alpha（`XGetImage`：premultiplied 140 → 232 → popup 重绘后 253/255，即变成
   不透明）。需在 WebKit 绘制前用 cairo `Operator::Source` 清成透明。

## 2. 决策

- **D1**：Linux 桌面宿主 X11/XWayland 选择 `SurfaceMode::NativeBelow`（`backend::ResolvedBackend::X11`）；
  `dom-canvas` 继续保留为 `app-web`/浏览器载体，不再由 Linux 桌面 X11 选择。退出码 4 与
  `yacr: unsupported-backend: x11` 仍是历史合同，不产生。
- **D2**：X11 CAD 表面是 app-owned **managed、undecorated 顶层 X11 窗口**（`ipc`：`_MOTIF_WM_HINTS`
  decorations=0、`_NET_WM_STATE_SKIP_TASKBAR`/`SKIP_PAGER`、`WM_HINTS.input=False`），尺寸/位置跟随
  已接受的 DOM CAD rect，每次同步用 `XConfigureWindow(CWSibling|CWStackMode=Below)` 放到 owner
  根级祖先紧邻之下；owner 不可见/最小化时 `XUnmapWindow` 隐藏。`GtkDrawingArea` 在两个后端都只是
  非 native 的布局矩形。
- **D3**：矩形 window 创建/几何/输入形状与 Wayland 一致：CAD 窗口不接收 OS 输入（DOM `.native-input`
  单漏斗；managed 窗口在 owner 之下且 `input=False`），仍由唯一 `SurfaceProbePresenter` 渲染；
  不新增第二条 presenter。
- **D4**：X11 下 WebKit 子窗口 `connect_draw` 先用 `Operator::Source` 清成透明再 `Proceed`；
  Wayland 路径不变。
- **D5**：`stacking_regression` 的 X11 诊断报告 managed CAD 顶层的根栈关系
  （`established-native-top-level-below-dom`），不把子窗口 sibling 模型当运行契约。

## 3. 被否决的备选

- **继续 `dom-canvas`**：本机 WebGL2 不可用，且浏览器载体不等于原生 CAD 路径；X11 用户直接拒绝
  不可接受（需要研究原生实现）。`dom-canvas` 代码保留给 Web。
- **同父 sibling 子窗口**：无法在 X11 下 alpha 合成（见 §1.1）。
- **override-redirect CAD 顶层**：Mutter 始终按更高层合成（§1.2），DOM 被盖住。
- **managed + `_NET_WM_STATE_BELOW`**：其他普通窗口会透出（§1.3）。
- **让 CAD 窗口接收 OS 输入或另开输入通道**：违反单一输入漏斗（ADR 0023 D2）。
- **每帧整幅回读/纹理共享**：维持原有单 presenter、无整幅回读不变量；本次不需要。

## 4. 后果

- 正面：Linux 两个后端共用同一 `native-below` 数据路径/React 树/输入漏斗；X11 能用真实
  Vulkan 呈现并叠 DOM（含半透明面板与跨 chrome/CAD 边界的 DOM 弹窗）；Wayland 行为不变。
- 代价/风险：X11 依赖「managed 顶层的根栈关系」，需每次同步维护（同步/移动/缩放/焦点事件），
  且仍需在每个窗口状态变化时隐藏 CAD 顶层；不同 X11 WM 的装饰/堆叠策略可能不同（**未验证**）。
  WebKit 透明子窗口的 `Operator::Source` 清屏是 X11 必需的防御（否则半透明 DOM 累积 alpha）。
- 文档修订：ADR 0024 的 Linux 桌面 X11 选择被本文取代；`docs/compatibility.md` 平台表、
  `AGENTS.md` 平台表按 2026-12-15 更新。

## 5. 验证与复现

见 `docs/validation-x11-native-below-2026-12-15.md` 与
`docs/evidence/linux-x11-native-2026-12-15/`：本机 XWayland/GNOME/Mutter、Quadro P620 Vulkan、
scale=1，debug custom-protocol build，Mutter ScreenCast 合成帧（production 与 stacking fixture
各一次，popup/合成输入帧）。未运行全 workspace gate/release collect-evidence；**NOT VERIFIED**
包括独立 Xorg、其它 WM/合成器、DPI>1/多显示器、真实物理输入、性能与像素精度。
