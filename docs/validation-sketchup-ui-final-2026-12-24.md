# 概念域 SketchUp 风格 UI 复刻最终验收汇总（2026-12-24）

本文件汇总 2026-12-24 概念域（concept）SketchUp 风格 UI 复刻的最终状态与证据。逐轮记录
见 `docs/handoff-archive/2026-12.md`（第 121 轮起）与 `docs/validation-sketchup-ui-round*.md`，
设计/交互取舍见 `docs/concept-sketchup.md` §6。

## 1. 覆盖范围（host 支持范围内）

- **壳层与主界面**：菜单栏/左工具栏/工具栏分组/顶部带/状态栏/命令行/域切换；默认面板、
  Docked/Floating/Custom 托盘、托盘拖拽/停靠/浮动/隐藏/管理；托盘标题栏、面板头、标签页的
  键盘上下文菜单（Shift+F10/ContextMenu）与焦点/关闭行为。
- **面板块**：
  * Scenes：列表/标签页/菜单/重命名/播放区间/区间设置/删除确认/搜索（含无匹配/清空/
    文档切换重置）、键盘导航；
  * Materials：Select/Edit 页、真实颜色/透明度/纹理字段/预览、Document/Builtin 调色板、
    In Model 过滤、搜索/无匹配/Escape、tile 网格方向键、编辑与删除命令；
  * Outliner：真实树、搜索/无匹配/Escape、折叠/展开、选择/重命名/分组/拖拽/菜单/缩放/
    删除等命令；文档切换重置 transient，且旧文档异步结果不再写回；
  * Components、Tags、Styles、Entity Info、Model Info（Credits/Rendering/Statistics/
    Units/File/Geo/Animation/Text/Dimensions/Components 等页）、Section Plane、Shadows/
    Fog/Soften 面板、Instructor、Help Center（分类/搜索/无匹配/Run Tool）、Scenes 标签、
    Toolbars 弹窗、Manage Trays 弹窗；
  * Preferences 全页：General、Drawing（含 MSAA/抗锯齿、捕捉/夹点/指针导航、orbit
    sensitivity/orbitPoleMode）、Graphics（wgpuBackend/MSAA/GPU 存储/GPU 预算）、
    Files（支持搜索路径、fontsDir、文件位置、refPathType、导出默认值 plotFormat/DXF/ACIS/
    pdfIncludeLayers、导入默认值 importMaxMeshEdges）、Shortcuts（搜索/捕获/清除/Reset/
    JSON 导入导出）、Workspace、Disabled 说明页。
- **真实 host 设置/命令**：所有已暴露控件优先走既有 `cad_set_setting`/命令 funnel/
  `cad_settings` snapshot；新增暴露了真实 root `refPathType` 到 `cad_set_setting`/
  `CadSettings`；补齐 `CadSettings` 的 `dxfVersion`/`acisVersion`；GPU 存储/预算、
  orbitPoleMode、importMaxMeshEdges、pdfIncludeLayers 等只用真实 host 字段。
- **明确不可用**：host 无对应模型/通道的官方面板控件保持禁用并显示中性说明，不填假数据、
  不伪造成功（如未建模的 PBR/纹理层、标签文件夹、部分 Model Info/Preferences 行为等）。
- **文档切换与异步边界**：Scenes/Materials/Components/Outliner/Tags/Help 等面板的本地
  搜索/草稿/错误/菜单/选择等 transient 在文档切换时重置；Outliner/Components/Tags/Help
  的旧文档异步回包忽略；仍存在无 host 请求取消、以 documentLabel 为身份、同 label 文档不
  区分、首帧 effect 前短暂保留旧 transient 等边界（见各轮 validation）。
- **品牌/文案**：用户可见文案仅走 `crates/cad-ui-core/i18n/{zh-CN,en}.json`，键集/占位一致；
  不出现 SketchUp/Trimble/2026/2027 品牌或“未建模/尚未实现/pending/not implemented/ADR/
  contract/stub”等开发口吻；测试有品牌/CJK/开发词扫描。

## 2. 最终验证（2026-12-24，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5139 passed / 0 failed
(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-CAXeGoGN.js 4,456,797 B）
python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6712 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

Rust 定向验证（近期）：`cad-ui-core` ref/export 设置测试 3 passed；`cad-host` refPathType
设置 6 passed、profiles 10 passed；`cargo build` EXIT 0。真实 Linux Wayland + Quadro P620
（scale=1）合成 DOM/截图验证（详见各轮 validation）：Scenes/Materials/Shortcuts/Outliner/
Tags/Help 搜索与无匹配/Escape、Files/Preferences 写入与取消/恢复、GPU 存储/预算显隐与
写入/回读、refPathType/orbitPoleMode 写入/回读、Files 拆分前后截图哈希一致。

## 3. 证据边界（未达到/未验证）

- **无参考截图自动逐像素 diff**：只做合成整窗截图人工审阅与部分截图哈希一致检查；不能
  声称逐像素完全一致。
- **仅 Linux Wayland/P620 + scale=1 有界运行证据**；X11/XWayland、Windows/macOS/Android/
  iOS/Web 运行时结论一律 **NOT VERIFIED**（仅共享层/类型/编译或既有历史证据，以平台表
  为准）。
- **真实 OS 鼠标/键盘/拖拽/Focus/IME/DPI/缩放** 未验证；合成 DOM 事件只证明受控组件→
  真实宿主状态/写入，不等于真实用户输入或像素验收。
- **无真实 WebView 重启/持久化文件重启保持**验证；本轮取消/恢复探针经 host IPC 恢复基线
  而非 UI 取消时另测；真实 host 写请求无取消；旧文档异步守卫以 documentLabel 为身份，
  同 label 文档不区分；文档切换首帧可能短暂保留旧 transient。
- 最近轮次未重跑全量 Rust/clippy/wasm 门禁；最近定向测试/ `cargo build` 结果见各轮
  validation。
- 无法由 host 支持的能力（如部分官方面板/字段）明确禁用并中性提示，不作为已完成功能。
