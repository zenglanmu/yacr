# 概念域点击验收 + CC0 glTF 夹具（2026-11-30）

本轮把临时的概念域点击脚本收敛成仓库内验收用例，并补一个外部的、可开放使用的
3D 夹具。证据分两层：**真实 GPU（NVIDIA Quadro P620）** 的 UI/命令运行，
以及软件 SwiftShader 的同套用例（用于无显示环境）。两者都只证明 UI 接线与会话命令，
不是像素、性能、native 宿主或 `.skp` 验收。

## 1. 新增验收用例

> Linux 客户端（真实 `app-linux` + `house.skp`）的本轮证据在
> `docs/validation-linux-concept-2026-11-30.md`；本文件保留浏览器用例的独立记录。

- `scripts/web-ui-concept-case.cjs` + `scripts/lib/web-ui-concept/{driver,scene,sweep}.cjs`
- 接入 `scripts/web-ui-smoke.cjs`，与既有 viewport / command 用例共用 server、浏览器和报告：
  - 通过真实点击 **New blank drawing** 建文档；
  - 通过 dock 域切换器点击 **Concept modelling**，断言文档 `applicationDomain=concept`；
  - 断言 8 个工具栏组、**69** 个工具单元、9 个顶层菜单、13 个默认托盘面板；
  - 工具栏点击 `Line` / `Rectangle` + 画布取点 + Enter，点击选中线并 `Erase`；
  - **Follow Me ×2**：每次点击画矩形轮廓 + LINE 路径，Outliner 多选两条 2D 行，
    点击 `Follow me` 后按 Enter，生成一个 `AcDbSubDMesh`；
  - 在 Outliner 选中两个网格行，点击 `Union`，断言两个操作数被一个结果体替换
    （实体数 `7→6`，网格行 `2→1`）；
  - 点击 `Isometric`，断言 `cad_status.view.mode=3d`；
  - 9 个菜单逐个打开；最后对 69 个工具单元做一次有界 sweep（文件命令跳过；
    禁用单元记录 `title`，拒绝必须带新 alert 或新 command-log error）。
- 结果：**35/35 checks 通过**（真实 GPU 与 SwiftShader 各一次，均带 `--evidence`；
  不传证据目录时三条截图检查不计入，为 32/32）。SwiftShader 证据目录：
  `/tmp/opencode/concept-swiftshader-20261130T101927/`。

## 2. 真实 GPU 运行

本机 Xwayland（GNOME Wayland 会话）上以 headed Chromium 运行，强制 ANGLE Vulkan +
NVIDIA ICD：

```bash
DISPLAY=:0 \
XAUTHORITY=/run/user/1000/.mutter-Xwaylandauth.ICLLZ3 \
XDG_RUNTIME_DIR=/run/user/1000 \
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/nvidia_icd.json \
NODE_PATH=<playwright-node_modules> \
node scripts/web-ui-smoke.cjs --gpu --case concept --evidence <dir>
```

- 渲染器回读：`ANGLE (NVIDIA, Vulkan 1.4.312 (NVIDIA Quadro P620 (0x00001CBD)), NVIDIA)`
  —— 真实独显，不是 SwiftShader。
- 概念域用例：`PASS concept domain: 2D clicks, Follow Me meshes, mesh Union, toolbar sweep (35/35 checks)`；
  `PASS 1/1 cases (35/35 checks)`，退出码 0。
- 证据目录（本机）：`/tmp/opencode/concept-gpu-official-20261130T101801/`，含
  `concept-domain.png`、`concept-3d-union.png`、`concept-after-sweep.png`。
  同一环境的整套 `--gpu` 运行（9 cases）记录在
  `/tmp/opencode/web-ui-smoke-gpu-20261130T100533/`；其中概念域仍 35/35，其他用例的既有失败见 §5。
- `--gpu` 与 `--case concept` 是 `scripts/web-ui-smoke.cjs` 的新可选项：前者 headed、
  去掉 SwiftShader 参数、使用真实适配器（需要 X11/XWayland `DISPLAY`，没有时在启动前显式
  失败）；后者只跑概念域用例。默认仍是全部用例 + SwiftShader，输出继续标注软件渲染。

## 3. 外部 CC0 3D 夹具

- 文件：`fixtures/gltf/BoxVertexColors.glb`（1,924 B，SHA-256
  `9c48227f33b0ba2fbcf23b98ebf60d1c8ae0c6e6c5281e0aa3cc58affee10382`）。
- 来源：Khronos glTF-Sample-Assets `Models/BoxVertexColors`，固定提交
  `5bad5aaa0bbb5d0f9cdc934e626f27d0df1e79b8`；**CC0 1.0**，作者 Marco Hutter。
  细节在 `fixtures/gltf/SOURCE.md`、`fixtures/manifest`（id
  `khronos-box-vertex-colors-cc0`）与 `THIRD_PARTY_NOTICES.md`。
- 内容：闭合单位立方体，24 个逐面顶点 / 12 个三角形，`POSITION`+`NORMAL`+`COLOR_0`，
  无材质/纹理/UV；不是合成字节。
- 导入契约：`crates/cad-connector-gltf/tests/cc0_box_vertex_colors.rs`
  （`cargo test -p cad-connector-gltf --test cc0_box_vertex_colors --locked`）断言
  `Complete`、一个 mesh 实体、24 顶点/12 三角形、24 个顶点色、无 UV/纹理/PBR，
  以及 +Y-up→+Z-up 后的包围盒 `x 0..1, y -1..0, z 0..1`。**1 passed**。
- 边界：Web 部署包只编译 DWG/DXF，所以点击验收**不能**打开这个 GLB；3D 体由
  Follow Me 点击构建，GLB 夹具只由上面的 Rust 导入契约覆盖。

## 4. 同轮门禁

- `WITH_FONTS=0 bash scripts/build-web-ui.sh` → EXIT 0（产物只是构建证据）。
- `python3 scripts/check-fixture-manifest.py` → `manifest OK ... 50 fixture(s)`。
- `python3 scripts/check-file-size.py` → OK（新文件均低于 1000 行）。
- `cargo fmt --all -- --check` → PASS。
- `cargo test -p cad-connector-gltf --test cc0_box_vertex_colors --locked` → 1 passed。

## 5. 既有用例修复与边界

同一轮把 `web-ui-smoke` 的既有失败修到全绿（**9/9 cases，274/274 checks**，
SwiftShader；证据目录 `/tmp/opencode/web-ui-smoke-final-*`）。修复后的 command case 也在
真实 P620 上单独跑过（`--gpu --case command`，**80/80**，证据
`/tmp/opencode/command-gpu-final.log`）：

- 4 个 mobile 视口不再期望 `.mobile-commandbar` 常驻；当前 compact chrome 默认隐藏
  该栏，测试改为断言 `.mobile-commandbar-toggle` 可见、点击后 bar 出现、再点消失
  （390 交互用例也先点击 trigger 再读命令草稿）。drawer 的 “no panel-wide…” 检查
  只拒绝真正的面板级拒绝文案，接受开始页的 “未打开图纸” 提示。
- 命令用例在 `OPEN` 后先点击 DWG 提示卡的 **Got it**，再开始 `LINE`；否则卡片的
  位置会吞掉第二次取点。
- 命令输入改为先点击字段、逐键输入，并等待**精确命令行**成为高亮后再 Enter。之前
  用一次 `fill` 后立刻 Enter，会与建议高亮的 React effect 竞争，`LINE` 可能提交成
  `CENTERLINE`（真实 UI 行为；测试现在按用户输入路径固定住）。

边界不变：

- 本文件只覆盖 **Web/`dom-canvas` + Chromium**；Linux 客户端的 SKP 证据另见
  `docs/validation-linux-concept-2026-11-30.md`。Windows、macOS、Android 仍 **NOT RUN**。
- Follow Me 结果是非精确 `AcDbSubDMesh`；Union 只验证“两个网格 → 一个结果体”的
  命令路径，没有做体积/拓扑/像素级校验。sweep 只验证每个单元的**入口**：
  `tool-started` 的 30 个单元被 Escape 取消，不代表完整语义。
- 修绿的是**测试对当前 UI 的期望**，不是新的产品能力；不应把 `web-ui-smoke` 的软件
  渲染结果当作 GPU、像素、性能或 native 宿主验收。
