# DWG 打开与渲染测试指南

> **2026-10-16 迁移更新（2026-10-23/24 增补）**：桌面宿主已改为 **React/Tauri + 原生 Wayland 子表面**
> （`apps/app-linux`，bin `yacr`，`scripts/run-react-linux.sh`）；早期桌面 UI 与其测试脚本已退役，
> Web/Android UI 为 NOT IMPLEMENTED 占位。下文提到真实 winit + 早期桌面 UI、浏览器 Playwright、
> `check-web-*.mjs`/`verify-ui.sh` 等**已退役**；当前真实 GPU 路线见 `docs/react-linux-app.md`
> 「证据机制」与 `scripts/collect-evidence.sh`。**2026-10-24 起（ADR 0024 阶段 ④）**：X11/XWayland
> **正常启动**，走 `surfaceMode=dom-canvas`（wasm CAD 会话画进 DOM `<canvas>`）；两种载体都用同 UID
> Mutter `ScreenCast` 抓帧（`ffmpeg -f x11grab` 与 `gnome-screenshot` 的 X11 回退在本会话**全黑**）。
> **历史**：2026-10-22–24 X11 曾在 GTK 初始化前被拒绝（`yacr: unsupported-backend: x11` + exit 4）；
> **当前**的运行期拒绝是 WebGL2 缺失（`yacr: unsupported-runtime: webgl2` + exit 6）。
> Windows 宿主已实现但视觉 **PENDING user real-Windows spike**。旧桌面 UI 阶段的运行证据不得复用。

## 1. 测试顺序与结论

**有真实显示/GPU 时以真实硬件 GPU 为主测试**（桌面 = 当前 React/Tauri 宿主经
`scripts/run-react-linux.sh` 启动 + 硬件 Vulkan，env-gated 证据驱动；**历史**：真实 winit 窗口、
Android 模拟器 `-gpu host`、headful 浏览器）。**只有确无显示/GPU 的环境**才回退 Linux 原生离屏
wgpu + Mesa lavapipe（不依赖桌面显示服务；用 lavapipe 时须显式 `--software`）。**历史**：曾用
WASM + Playwright 做第二层集成测试；浏览器 UI 已退役。软件渲染通过不等于真实 GPU/真机通过。

必须分别记录三个结论：

1. **打开通过**：实际导入文件，实体数/空间/单位合理，没有解析失败。
2. **出图 smoke 通过**：真实后端提交且生成非空图像；浏览器必须呈现新文件，不能保留旧纹理。
3. **视觉验收通过**：与参考图核对后的几何/文字/布局完整性结论。

退出码 0、非空截图、`error=None` 均不能单独证明视觉正确。
`Partial` 允许其他内容继续查看，但不能报告整图完整。记录缺项而不是改为空成功。
已执行的 canteen 回归及缺陷证据见 [validation-dwg.md](validation-dwg.md)。

### 真机回归批量入口（`scripts/run-real-gpu-e2e.sh`）

> **2026-10-23：本节已退役，勿当可用流程。** 该脚本与 `app-linux::host::validation` 的
> `#[ignore]` 用例已随旧桌面 UI 宿主退役，**不再存在于当前树**。现行入口是
> `scripts/collect-evidence.sh`（构建 → 真实 `yacr --open` → 同 UID Mutter `ScreenCast` 截图 →
> `results.tsv`）。以下文字仅作历史记录。

> **应用内整窗截图（2026-12-08）**：若只需要应用内容区（CAD + React UI，不含 OS 标题栏/桌面
> 其它窗口），用 `bash scripts/capture-full.sh --dwg <file> --out <png>`（底层
> `cad_capture_full`）。它用 WebKitGTK 自己的 `WebView::snapshot` + CAD 回读合成，**不调用
> 系统截图、不读 framebuffer、不解锁会话**。Mutter `ScreenCast` 仍用于整屏/多窗口证据；
> 两者不要互相冒充。X11/`dom-canvas` 明确拒绝 `fullCapture`。

真实机器桌面回归的**唯一入口**是 `scripts/run-real-gpu-e2e.sh`（真实 winit 窗口 + 硬件
Vulkan，绝不设置 `VK_ICD_FILENAMES`，并清除继承的软件 ICD）。它把 `app-linux`
`host::validation` 下 6 个 `#[ignore]` 用例各自放进**独立进程**串行执行：

```bash
YACR_TEST_DWG=/abs/sample.dwg bash scripts/run-real-gpu-e2e.sh
bash scripts/run-real-gpu-e2e.sh --list   # 只列出用例与所需环境变量
```

- 必须为每个用例单独起一个 `cargo test ... --ignored --test-threads=1` 进程：其中两个用例
  打开真实 winit 窗口，而 winit **每个进程只允许一个事件循环**；若在同一进程里批量
  执行，第二个窗口用例会以 `Error initializing winit event loop: EventLoop can't be
  recreated` 失败。该失败是运行方式问题，不是产品缺陷。
- 每轮证据目录必须全新：脚本生成 UTC 时间戳根目录
  `${YACR_REAL_E2E_ROOT:-/tmp/opencode/yacr-real-gpu-e2e}/<UTC-YYYYmmdd-HHMMSS>/`，并为每个
  用例传入一个**尚未创建**的子目录（`YACR_DESKTOP_EVIDENCE` / `YACR_REAL_E2E_OUTPUT`）。
  桌面用例以 `create_dir` 拒绝已存在的目录，复用旧目录会 panic。
- 需要 `YACR_TEST_DWG`（真实 `.dwg` 绝对路径）；未设置时脚本明确报错并非零退出。
- 某个用例失败**不会**跳过其余用例；脚本最后打印逐用例 PASS/FAIL 汇总表，任一项失败即非零
  退出，并保留每个用例日志尾部。

## 2. 样本与资源管理

默认外部语料目录：`~/sources/cad-test-files/`。当前批测脚本只扫描目录第一层的
`.dwg`（扩展名大小写不敏感），不递归；建议保持平铺、文件主名唯一。

```text
cad-test-files/
  anteen.dwg
  anteen-remove-color.jpg
  sample-02.dwg
  sample-02-reference.png
```

- 每个 DWG 尽量配对应参考图，注明模型/纸空间、相机、隐藏图层、字体和参考软件。
- 缺参考图只能做打开/出图 smoke，不算黄金图验收。
- 需要扩充时可从 <https://dwgmodels.com/> 的**免费图纸**选择建筑、机械、块/文字等样本。
  记录下载页 URL、日期、文件 SHA-256、许可/使用限制；免费下载不意味着允许再分发。
- **授权明确、可再分发的图纸与参考图可以提交进 `fixtures/` 并记入 `fixtures/manifest`**
  （`provenance` 记录来源 URL、日期、许可与 SHA-256；仓库现有 QCAD flange 样本）。大批量
  或授权不明的样本仍放仓库外（`~/sources/cad-test-files/` 或 `/tmp/opencode`）。不要为了
  测试修改 acadrust 或添加 Cargo patch。
- 字体目录与图纸目录分开。原字体缺失时显式注明使用了哪个回退字体；
  不能把回退排版说成原字体正确。默认面是提交的 `Noto Sans CJK SC`（`osifont` 次选），它也是
  CJK locale 的最后一项；宿主实际加载/失败/缺失以只读 `cad_fonts` 报告（桌面/移动/Web 的
  `FONTS` 字体管理器）为准。字体来源/授权见 [fonts.md](fonts.md)。
- 已提交的开源 QCAD `flange` DXF 及其参考图见 `fixtures/dxf/qcad-flange/`；DXF 离屏
  渲染与参考对照用 `scripts/check-dxf-reference.py`，本轮证据见
  [validation-dxf-flange.md](validation-dxf-flange.md)。
- QCAD `examples/` 其余 DXF 语料见 `fixtures/dxf/qcad-examples/`；解析/表示回归用
  `crates/cad-cli-tools/tests/dxf_samples.rs`，批量出图与覆盖报告用
  `scripts/check-qcad-examples.py`。图元覆盖与未完成项见
  [dxf-entity-coverage.md](dxf-entity-coverage.md)。

以下命令均从仓库根目录运行。每轮使用新的专用输出目录，避免旧 PNG/JSON 冒充本轮结果：

```bash
export CORPUS="$HOME/sources/cad-test-files"
export RUN="/tmp/opencode/yacr-dwg-$(date +%Y%m%d-%H%M%S)"
export FONT_DIR="$HOME/sources/cad-test-fonts"
mkdir -p "$RUN"
git rev-parse HEAD > "$RUN/revision.txt"
git diff --stat > "$RUN/working-tree.txt"
```

`RUN` 是可替换的测试产物路径；提交号与工作区差异都要记录，因为未提交修复也影响结果。
字体可复用本机已有资源。确认授权后，需获取项目 Web 字体集时运行：

```bash
scripts/fetch-fonts.sh "$FONT_DIR"
```

## 3. 第一层：原生快速反馈

前提：项目 Rust 工具链、Python 3、可用的 Vulkan 真实 GPU。`scripts/check-dwg-native.py`
默认真实 GPU（不强制 `VK_ICD_FILENAMES`，由 Vulkan loader 选真实设备）；软件 Mesa lavapipe
须以 `--software`（或 `--icd /usr/share/vulkan/icd.d/lvp_icd.json`）显式开启并标注 SOFTWARE；
无 GPU 且未开启时脚本明确报错而不静默降级。

```bash
cargo build -p cad-cli-tools --release --locked
python3 scripts/check-dwg-native.py "$CORPUS" "$RUN/native" \
  --font "arial=$FONT_DIR/arial.woff" \
  --font "simplex=$FONT_DIR/simplex.shx" \
  --font "txt=$FONT_DIR/txt.shx" \
  --font "romans=$FONT_DIR/romans.shx"
```

这是 canteen 的显式回退组合，不是所有图纸通用的精确字体配置。按样本增减重复的
`--font name=path`。不传 `--font` 可隔离几何问题，但不包含文字渲染验收。
原生 CLI 还会自动加载可执行文件同级的 `fonts/` 目录（若无 `--font` 时图纸字体缺失，
默认面是 `Noto Sans CJK SC`，`osifont` 次选；仓库根 `fonts/` 含两者），见 `docs/fonts.md`。
打开后可用 `FONTS` 查看只读报告（`cad_fonts` 的 loaded/failed/unresolved；不重试、不写字体）。

脚本依次独立执行 `scan` → `build-representation` → `render`，每阶段重新导入；
默认 2160×1520，可用 `--width 1080 --height 760` 降低调试分辨率。
默认走真实 GPU，并核查 Vulkan 后端与适配器（`--software` 软件模式则核查 lavapipe）；
不需要启动 X11/Wayland。

每图输出 `<name>-scan.json`、`<name>-build-representation.json`、
`<name>-render.json`、各阶段 stderr、`<name>.png`；`summary.json` 汇总 SHA、
墙钟耗时、实体数、Partial 原因、表示种类和帧统计。失败非零退出，其他样本继续测试。
墙钟耗时包含进程启动及该阶段全部工作，不是纯解析时间或统计性能基准。

### 参考图人工对照（忽略颜色）

1. 先核对整图方向、四周范围、各子图相对位置，排除上下镜像和 fit 错误。
2. 确认比较的是同一模型/布局、同样的图层可见性，裁去不同边距，按等比例缩放对齐。
3. 检查门窗/桌椅/轮廓/块实例、轴线、圆弧/曲线、标注、文字和表格内容。
4. 检查填充、孔洞、遮挡和绘制顺序；文字存在不等于内容/对齐/尺寸正确。
5. 不比较色相；参考图水印不算缺失图元。JPEG 压缩、抗锯齿、线宽与边距差异要单独注明。

如生成黑白前景对照图，先按原生图像与背景的 RGB 差异取前景，再将前景置黑、背景置白。
**这种二值化会把全部填充变黑**，只能辅助定位布局/轮廓，不能据此验收填充灰度或线宽。
没有对齐、掩码和容差约定，不输出或宣称 SSIM/IoU、图元完整率等自动保真分数。

修复渲染问题后运行串行契约，避免并发软件 GPU 测试互相干扰。下列命令显式钉住 lavapipe
软件 ICD 是该离线单测的确定性特例（可在无 GPU 环境复现），不是这些工具/脚本的默认：

```bash
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  cargo test -p cad-render-wgpu -p cad-cli-tools --locked -- --test-threads=1
```

需要实际执行外部图纸的 CLI render 契约时，额外设置 `YACR_TEST_DWG` 为该 DWG 的绝对路径。
不设置时此项会跳过，不能将其计作真实样本证据。完整核心门见 `AGENTS.md`。

### 全量 workspace 测试：必须排除 `cad-render-wgpu` 并单独串行（2026-10-28 实测）

**这是测试 harness 的设备争用限制，不是代码缺陷**；证据只覆盖**测试运行方式**，
**不是** GPU 渲染/像素/视觉验收结论。

现象（本机实测，树 `1f0829f`）：直接跑默认并行 harness 的

```bash
cargo test --workspace --exclude app-android --exclude app-web --locked
```

会在 `cad-render-wgpu` 的 `tests/accelerated_tier` **挂住而不是失败**：1 个用例完成后，22 个
卡住超过 12 分钟，GPU 利用率 0 %、约 1.3 GiB 显存被占住，所有线程停在 futex 等待。判读要点是
**没有失败输出、没有断言错误，进程只是不前进**。原因是并行 harness 同时创建多个 wgpu device，
在 4 GiB 显存上互相争用（把并行度调低只会降低概率，**不构成**可依赖的行为）。

因此全量测试必须**拆成两步**（即 `AGENTS.md` 的「GPU/CLI 用例串行跑」）：

```bash
# 1) 除 GPU 渲染器外的全部 workspace 测试（并行 harness 可用）
cargo test --workspace --exclude app-android --exclude app-web --exclude cad-render-wgpu --locked

# 2) GPU 渲染器测试：单线程
cargo test -p cad-render-wgpu --locked -- --test-threads=1
```

本轮实测（同一台机器、同一会话内真实 GPU）：

| 命令 | 退出码 | 结果 |
|---|---|---|
| 上面第 1 条 | 0 | **3636 passed / 0 failed / 20 ignored** |
| 上面第 2 条 | 0 | **478 passed / 0 failed / 8 ignored**；`accelerated_tier` 23/23 用时 2.80 s |

机器上下文：单机 Linux 桌面会话，**NVIDIA Quadro P620（4 GiB 显存）**，真实 GPU（非软件渲染）。
具体计数随提交变化，**不要**把上面的数字当作长期门禁期望值；稳定的是**拆分形式**以及
「挂起 ≠ 失败」的判读方式。看到 `accelerated_tier` 长时间无输出时应先按串行形式重跑，再判断
是否真有回归。

## 4. 第二层：WASM + 浏览器（`dom-canvas`）

> **2026-10-24 的历史注记**：本节曾记录旧 web 宿主与已删除的 `DIST=`/`WITH_FONTS=`
> 流程。当前 Web 载体见 ADR 0024、[build.md](build.md)「浏览器 bundle」与 `AGENTS.md`；
> CI 的 `web-smoke` 是 SwiftShader 冒烟，`web-deploy` 是发布 job；两者都不是 GPU/像素验收。

只在原生调试收敛后执行；前提为 wasm target、匹配锁文件的 wasm-bindgen CLI 与外部 Chromium。
Web 默认产物**不含字体**：页面在 `open_bytes` 之后按需从同源 `fonts/` 取；发布站点由
`scripts/deploy-cloudflare-pages.sh` 用 `scripts/fetch-fonts.sh` 组装该目录（mlightcad 全量 +
提交的 osifont/Noto）再上传 Pages CDN。

```bash
# 默认会把字体包（mlightcad 全量 + 提交包）staged 到 dist-ui/fonts；
# 页面仍然在打开后按需懒加载。离线：WITH_FONTS=0（只放提交包）。
bash scripts/build-web-ui.sh

# 单独终端运行；端口占用时更换端口。
python3 scripts/serve-web.py --directory apps/app-web/dist-ui --port 8106

# 另一个终端：Chromium 软件渲染验收 + 证据目录。
node scripts/web-ui-smoke.cjs --url http://127.0.0.1:8106/ --verbose --evidence "$RUN/browser"
```

`web-ui-smoke.cjs` 强制 ANGLE/SwiftShader，运行标注 `rendering=software`；它检查页面无未捕获
错误/失败请求、布局断点、CAD canvas 非单色与命令链，但**不是** GPU、性能或像素正确性证据。
证据目录里的截图只能辅助定位，不能当视觉 golden。

打开真实图纸后读取 `cad_fonts`（`FONTS` 面板）：

- `requested` 是去重后的命名面，`textNeeded` 表示有字但未命名面；两者都空时页面不 fetch 任何
  字体字节。
- `defaultFace` 为 `NotoSansCJKsc-Regular.otf` 时表示默认面已注册；`localeMissing=null` 只表示
  宿主找到了 locale 面，不表示字形视觉正确。
- `failed=0` 不代表字体齐全（未知名会被跳过）；`registered=0` 的有字图纸不能判视觉通过。
- 懒加载失败发布在 `__YACR_FONT_PACKAGE_ERROR__`，且 `cad_fonts` 保留 `fonts.failed`；图纸仍
  打开，但文字不应按“已正确排版”验收。

CLI 的显式 `--font`/同级 `fonts/` 与 Web 的 CDN 懒加载策略不同，应分别描述两端文字结果。

## 5. 证据采集的持久规则（DOM-on-top 教训，2026-10-23）

这些规则来自本轮真实踩坑；对 `scripts/collect-evidence.sh` 与任何手工截图都适用：

1. **取景必须包含可见几何**。曾用几乎退化的几何（亚像素尺寸）做生产透明复核：CAD 层是否被
   DOM 遮住**看不出来**，截图“非空”却毫无判别力。夹具必须含足够大的图元（跨视口、可辨识的
   线/弧），并记录 `entityCount` 与 CAD rect。
2. **截图前必须确认应用在前台**。曾有一帧抓到的是 Chrome/终端窗口（Observer 判为
   **INVALID wrong-window**），而不是 `yacr`。脚本要验证目标窗口/标题或使用窗口自身
   drawable；Wayland 的整屏 `RecordMonitor` 帧更要逐帧确认应用可见、未被其它窗口覆盖。
3. **fixture 的层序 ≠ 生产 UI 的透明度**。回归夹具自己的 DOM 结构可以正确遮挡/混合，但产品
   `.shell`/`.workspace`/`.workspace__canvas` 曾涂不透明底导致 CAD 不可见（已修 `6e4bf06`）。
   夹具 PASS **不能**替代生产布局的像素证据。
4. **每次运行用新目录**；保留失败/超时记录；`results.tsv` 以**稳定标记行**为第一分类依据：
   当前拒绝是 `yacr: unsupported-runtime: webgl2`（→ `UNSUPPORTED_RUNTIME`，exit 6）；历史拒绝
   `yacr: unsupported-backend: x11`（→ `UNSUPPORTED_BACKEND`，exit 4，2026-10-22–24 已不再产生）
   仍保留解析，用于识别旧二进制/旧构建。截图抓不到时记 `missing` + 原因，**不要**编造路径。
5. **说明边界**：ScreenCast 帧是整屏合成（可能含其它窗口，仅本地读判、不上传）；截图只是像素，
   **不等于**视觉正确性、精度或 vendor 结论，也不证明 OS 级输入到达了应用；一次 Observer PASS
   不推广到其它合成器/DPI/GPU。

## 6. 交付记录

每轮在验证文档记录：代码版本/未提交差异、样本 SHA/来源、参考图、字体与回退、
命令、实际适配器、图像尺寸、三层结论、耗时范围、剩余缺项，以及证据目录。
保留失败/超时记录，修复后的证据用新目录；不要覆盖或引用旧 passed 冒充本轮通过。
新增可重现缺陷同步补契约测试与交接说明，不把单文件 smoke 推广为全 DWG 兼容。
