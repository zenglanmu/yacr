# AutoCAD 风格 UI 参考基线与许可截图边界

本文定义本仓库的“AutoCAD 风格界面基线”能证明什么、不能证明什么，以及未来若
拿到**本机许可的 AutoCAD 参考截图**时应如何做受限对照。它是内部工程文档，不是
产品验收声明，也不进入 UI 文案或发行说明。

## 当前基线（可运行、可重复）

- **Fixture**：`apps/desktop-ui/test/fixtures/autocad-ui-layout.json`
  - 来源：按 AutoCAD 2024 桌面解剖（区域栈、比例、油色）翻译为本项目的目标值，再由本
    项目 CSS token 与布局规则实测锁定；**不是**对许可 AutoCAD 截图的像素转录。
  - 锁定内容：titlebar 30px、ribbon bar 26px、ribbon 92px、doc tabs 26px、layout tabs
    26px、statusbar 26px、command row 26px、ViewCube 128px、NavRail 56px、图层 11 列
    网格、属性两列网格，以及 dark/light chrome 色与 capture 画布背景（dark `#212830`、
    light `#ffffff`）。
- **静态契约**：`apps/desktop-ui/test/autocad-ui-layout.test.ts` 锁定 fixture 与
  `style.css` / `layers-palette.css` / `properties-palette.css` 的一致性。
- **真实截屏对照**：`scripts/autocad-ui-baseline.py` 读取 `cad_capture_full` 产出的真实
  全窗 PNG，按 fixture 检查：
  1. 视口是完整 chrome 帧；
  2. titlebar / ribbon tabs / ribbon band / document tabs / layout tabs / statusbar
     的主色（容差 `--max-delta`，默认 3）；
  3. 工作区主导色等于 capture 配置的 native canvas 背景；
  4. 命令行输入域存在且高度/像素量合理；
  5. 底部带顺序无重叠、无倒置。
  自测 `scripts/test-autocad-ui-baseline.py` 用合成帧证明通过/篡改失败两条路径。
- **脚本证据**：`docs/evidence/autocad-ui-2026-12-17/layout-baseline-report.json`、暗/浅
  首页截屏，以及 `docs/validation-autocad-ui-2026-12-17.md` 的验证表。

## 许可参考截图的边界（诚实声明）

- 本仓库与当前开发环境**没有**许可 AutoCAD 安装或其界面截图；AutoCAD 是 Autodesk 的
  专有商业软件，界面截图的再分发受许可限制，不能把外部截图、渲染图或遥测复制进仓库。
- 因此本项目**没有**做“与许可 AutoCAD 截图的逐像素 diff”或“像素级复刻已证明”的结论。
  当前所有“AutoCAD 风格”结论仅限于：自有解剖 fixture 的结构/色板基线、DOM 契约测试、
  真实宿主截屏的目视审阅与可重复输入探针。
- 桌面解剖中的区域顺序、常用控件形态（ribbon 面板、图层管理器、当前层画廊、视觉样式
  画廊、属性面板、ViewCube/NavBar、Options 对话框）是参照公开文档与界面常识实现的独立
  重写，不包含任何 AutoCAD 资源文件或商标图形。

## 可选外部参考对照模式（`--reference` / `--reference-spec`）

`scripts/autocad-ui-baseline.py` 现支持可选的**外部参考截图**对照（仅用路径读取，
脚本不复制/提交参考图）。参考图（例如本机许可 AutoCAD 截图）必须放在仓库外，例如
`/tmp/opencode/reference/`。对照规格 JSON 使用**归一化坐标**，两端可有不同分辨率：

```bash
python3 scripts/autocad-ui-baseline.py --dark /tmp/opencode/target-dark.png \
  --reference /tmp/opencode/reference/autocad-dark.png \
  --reference-spec /tmp/opencode/reference/regions-dark.json \
  --json /tmp/opencode/reference/report.json
```

规格示例（数值仅为示例，实际按参考图测量）：

```json
{
  "regions": [
    {"name": "titlebar", "box": [0.0, 0.0, 1.0, 0.03],
     "colorTolerance": 12, "meanTolerance": 18,
     "shareTolerance": 0.25, "paletteTolerance": 24},
    {"name": "workspace", "box": [0.05, 0.25, 0.95, 0.85]}
  ],
  "boundaries": [
    {"name": "ribbon-doc-tabs", "y": 0.241, "tolerance": 0.01, "minContrast": 4}
  ]
}
```

- **区域/色板**：`regions[].box = [x0,y0,x1,y1]`（0..1）在两图上裁剪同一相对区域，
  比较主色（`colorTolerance`，默认 12/通道）、平均色（`meanTolerance`，默认 18）、
  主色占比差（`shareTolerance`，默认 0.25）与 top-3 色板（`paletteTolerance`，默认 24）；
  任一项超差即 FAIL。
- **间距/边界**：`boundaries[].y` 是参考图量得的归一化水平带边界位置；在两图
  `y ± tolerance` 窗口内寻找相邻行平均 RGB 的最大跳变，要求两端都 ≥ `minContrast`
  （默认 4）；用于检查标题栏/ribbon/标签/工作区等带的相对位置与可见分隔。
- **自测**：`scripts/test-autocad-ui-baseline.py` 用合成参考帧证明通过、参考区域改色
  失败、平坦带内伪造边界失败三条路径。
- **当前证据边界**：**未对任何许可 AutoCAD 截图运行过**（本环境无许可截图）；自测只
  使用合成帧，不产生真实软件对照结论。

## 未来若获得本机许可参考截图（不提交仓库）

1. 把许可截图放在仓库外（例如 `/tmp/opencode/reference/`），不要 `git add`，不要写入
   `apps/landing`、README、release notes 或 `docs/evidence/`。
2. 统一窗口条件：同 DPR、同 chrome 区域裁剪（只比较应用内容区，不比较系统标题栏/桌面）、
   同主题（dark/light 分开）。
3. 先做**区域与间距**对照：按归一化坐标记录 titlebar/ribbon/tabs/command/status 等区域
   的像素边界与相对高度，允许比例容差（建议 ≤2px 或 ≤1%）；再做**色板**对照：对每个区域
   取主色与关键语义色（背景/文字/强调/画布），允许每通道容差（建议 ≤8，因不同显示器色域/
   合成器可能偏移），并显式区分“本项目 token 色板”与“参考软件原始色板”，不要为了匹配
   参考色而偷偷改掉本项目的主题对比度目标。
4. 结果只记录在本地证据目录（`docs/evidence/` 已被 gitignore）与本轮内部验证记录中，
   标注参考截图的许可来源/日期/主题，并明确样本量（通常 1–2 张不等于全界面验收）。
5. 若参考截图不可得，继续以 `autocad-ui-baseline.py` 的自有 fixture 对照与真实输入探针
   作为回归门禁；不要用合成图像或下载的第三方截图冒充许可参考截图。

## 当前不可验证项

- 真实物理键鼠 / Wayland 合成器原生输入（现有 OS 探针是 Xvfb + X11 XTEST 虚拟显示）。
  2026-12-17 在本机 GNOME/Mutter Wayland 会话（`wayland-0`，session active）尝试：
  - `wtype -k a` → `Compositor does not support the virtual keyboard protocol`（exit 1）；
  - `ydotoold` 创建了 `event16`（`ydotoold virtual device`），但 `ydotool mousemove`
    后 XWayland `xdotool getmouselocation` 未变化，应用页事件计数保持 0；
  - `org.gnome.Mutter.RemoteDesktop.CreateSession` 初次在短连接上返回路径但进程退出即
    消失，持久 `Gio` 连接可 introspect 到 `org.gnome.Mutter.RemoteDesktop.Session`
    （含 `NotifyPointerMotionAbsolute/Relative`、`NotifyPointerButton`、
    `NotifyKeyboardKeycode/Keysym`），随后 `CreateSession` 返回
    `org.freedesktop.DBus.Error.Failed: Session creation inhibited`，无法建立可重复的
    原生 Wayland 注入会话；没有绕过权限或改用系统桌面截图。
  这些尝试未作为验收证据；真实 Wayland/物理输入仍 **NOT VERIFIED**。
- Windows / macOS / Android / iOS / Web 运行时。
- 与许可 AutoCAD 的逐像素 / 逐控件像素级等价。
