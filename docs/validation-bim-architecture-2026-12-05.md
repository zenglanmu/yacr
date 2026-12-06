# Validation — BIM 建筑模块与命名视图（2026-12-05/06）

状态标签：**Linux 原生 Wayland 有真实运行证据；Windows / macOS / Android / Web 未运行（NOT VERIFIED）**。

## 环境

- 宿主：Linux，GNOME/Mutter Wayland 会话（`WAYLAND_DISPLAY=wayland-0`），NVIDIA Quadro P620（Vulkan，`device_type=discrete_gpu`），scale=1。
- 二进制：`target/release/yacr`（`cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol`）。
- UI：`apps/desktop-ui` 的 `npm run build` 产物嵌入 Tauri custom protocol。
- 截图来源：`scripts/screencast-capture.py`（同 UID Mutter ScreenCast，非 X11 读回、非无头浏览器）。
  鼠标/键盘：`ydotool`（root 启动 `ydotoold`），绝对坐标按屏幕 0.5× 因子标定（靶点 2×）。
- 证据帧只保存在本地会话目录 `/tmp/yacr-evidence/shots/`（**不提交**）。本文只引用能读出事实的帧。

## 已观察到的行为

| 步骤 | 证据帧 | 事实 |
|---|---|---|
| 新建空白图（cad2d） | `09-newdoc.png` | 空白文档，命令行可见 |
| 画一条 LINE 并选中 | `24-line.png` / `25-selected.png` | 一条 `AcDbLine` 被选中（夹点可见） |
| 切换应用域到 BIM | `29-bim.png` | 顶部 Revit 式 ribbon + 左侧属性/项目浏览器 + 左下视图控制栏；域=建筑信息模型 |
| 建筑 → 墙（ribbon，预选一条 LINE） | `/tmp/yacr-evidence/shots/44-selectwall.png`（另有 `32-wall.png`、`36-fileinfo.png`） | 选择变为对象 ID 2，类型 `AcDb3dSolid`；文件信息“实体数”从 1 → 2；BIM 浏览面板出现 `wall` 分类 / `Wall 1` / `Dimensions (6)` / `Identity Data (6)`（已声明） |
| 建筑 → 标高（ribbon，裸 `LEVEL` 读会话 `ELEV`） | `/tmp/yacr-evidence/shots/46-level2.png` | BIM 浏览面板变为 **2 个构件**：`level`/`Level 1`/`Level Data (3)` 与 `wall`/`Wall 1`；实体数 4（line+wall+level line+label） |
| 视图 → 创建 → 立面（裸 `ELEVATION`） | `/tmp/yacr-evidence/shots/48-elevation.png` | 项目浏览器 **视图** 分组出现 `Elevation 1 — 三维视图`（新命名视图行，`cad_status.views` 投影） |
| 点击 `Elevation 1` 行 | `49-restore.png` | 触发 `VIEW RESTORE` 与场景加载；**发现并修复**了一个真实缺陷：立面存的是 3D 正交相机，presenter 以 `render.requires_perspective` 拒绝（`cad present failed: render failed (frame) : Frame("InvalidInput(\"the 3D render path needs a perspective projection\")")`）。修复后立面改用按范围拟合的透视相机并有契约断言。 |

## 未在此轮验证（诚实边界）

- 修复后的 `ELEVATION` 恢复在同一真实会话中**重测通过后才算完成**（见下节“修复后复测”）。
- `WALL` 的网格/着色像素证据：本轮只观察到实体被选中时的边线高亮与属性/BIM 行；
  没有做像素/着色断言。软件渲染与模拟器不当 GPU 证据。
- `ROOM`/`GRIDLINE` 的 ribbon 路径需要闭合边界/第二条基线选择，本轮契约测试覆盖
  （`cad-app/src/tests/drawing/architecture.rs`），真实 GUI 未逐条点击。
- 其它载体（Windows/macOS/Android/Web）运行时 NOT VERIFIED；`WALL` 在无 solid modeler 的
  载体按 `unsupported-runtime: solid-modeler` 拒绝（契约测试覆盖）。
- 全量门禁与全量测试：本轮只跑改动 crate 的测试、fmt、clippy、file-size、architecture、
  i18n 与前端 `npm test`；未跑 `cargo test --workspace`（NOT RUN）。

## 修复后复测（2026-12-06 00:35）

- 重建二进制（`Finished release ... in 8m 03s`）后重跑同一 GUI 流程：新建空白图 → 画/选一条
  LINE → 切换到 BIM → 建筑/墙 → 视图/立面 → 点击项目浏览器的 `Elevation 1`。
- `/tmp/yacr-evidence/shots/53-restore2.png`：视图切到立面（状态栏 `3D`），**没有** `cad present failed`；
  `grep -c "render failed" app2.log` = 0（修复前为 1）。
- 同一会话的恢复快照（`XDG_CONFIG_HOME` 下 `recovery/*.ymodel`）可直接读出落盘事实：
  - `elements/*.json`：实体 1 是 `AcDbLine`；实体 2 是 `AcDb3dSolid`，`exact.brep` 为 z=0..3、
    宽 0.2、长 440 的盒子，`display.mesh.vertices` 与 6 条 `edges` 都存在；
  - 同一 shard 的 `bim` 块：`category = "wall"`、`name = "Wall 1"`、psets =
    `Dimensions` / `Identity Data`；
  - `tables/views.json`：`Elevation 1`，`mode = "3d"`，`projection = { kind: "perspective",
    vertical_fov: 0.6 }`，`saved_2d_camera` 为当前平面相机。
- 结论：`WALL` 生成的是**精确 B-Rep 实体**且带 BIM 身份；`ELEVATION` 落盘的是 3D 透视命名视图。
  立面上该墙在 440 宽 × 3 高的拟合视图中表现为贴基线的窄带（截图比例所致），不是缺失。

## 第二轮（2026-12-06 01:20–01:40，含 DOOR/ELEVATION 的新二进制）

- 流程：新建空白图 → 画/选一条 LINE → 切换 BIM → 建筑/墙 → 选中墙（属性面板显示对象 ID 2、
  `AcDb3dSolid`）→ 建筑/门（裸 `DOOR`，默认 0.9×2.1、开口居中）→ 视图/立面 → 点 `Elevation 1`。
- 证据帧：
  - `62-wall3.png`：墙创建后 2D 视图；
  - `/tmp/yacr-evidence/shots/66-door.png`：门按钮按下、墙仍为选中对象；
  - `/tmp/yacr-evidence/shots/72-doorquery.png`：BIM 浏览面板显示 **2 个构件**：`wall`/`Wall 1` 与 **`door`/`Door 1`**
    （`Opening Data (5)` / `Identity Data (3)`，已声明）；
  - `/tmp/yacr-evidence/shots/73-elev3.png`：项目浏览器 `视图 (2)` 含 `Elevation 1`，恢复后视图为 3D 立面；状态栏 3D；
    `grep -c "render failed" app3.log` = 0。
- 同一会话的恢复归档（`config3/.../recovery/*.ymodel`）：
  - 实体：`AcDbLine`、`AcDb3dSolid`（`wall`/`Wall 1`，**10 个面**——布尔差集后的墙）、
    `AcDb3dSolid`（`door`/`Door 1`，`Opening Data`/`Identity Data`）；
  - `tables/views.json`：`Elevation 1` 为 `mode=3d`、`projection=perspective(fov 0.6)`。
- 这说明：`DOOR` 在真实会话中确实对墙做了布尔开洞（面数 6 → 10）并写入带宿主信息的门构件；
  `ELEVATION` 的可恢复状态与项目浏览器行一致。

## 本轮未验证

- `FLOOR`/`ROOF`、`GRIDLINE` 的 GUI 路径未逐条点击；由 `cad-app` 契约测试覆盖
  （`drawing::architecture`：FLOOR 的 -Z/厚度/体积、GRIDLINE 的命名线/气泡）。
- GUI 像素/着色、性能、真机之外的载体均不作结论。
