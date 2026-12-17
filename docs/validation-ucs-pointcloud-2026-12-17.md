# UCS、右键“确定”与点云支持（2026-12-17）

## 1. 范围与已接线行为

- **UCS 用户坐标系**：活动 UCS 是活动视口的 `WorkPlane`（`cad-domain/src/work_plane.rs` 提供
  `normal`/`from_three_points`/`world_point`/`local_point`/`transform`/`rotated_local`/`validate`/
  `ray_work_plane`）。
  - `UCS` 命令：`WORLD`、`ORIGIN <x> <y> [z]`（当前 UCS 坐标，含本地 Z）、`X|Y|Z <deg>`（绕本地轴）、
    `3POINT <9 数字>`、`SAVE|RESTORE|DELETE|LIST`、`PREVIOUS`（有界栈）；
  - `UCSMAN`：`LIST/?`、`RESTORE <name>`、`DELETE <name>`（`SAVE` 走 `UCS SAVE`）；
  - `UCSICON ON|OFF|TOGGLE`：会话图标开关 + `cad_status.ucs` 投影；桌面 UI 左下角绘制实时轴叠加；
  - `PLAN`/`PLAN CURRENT|UCS`/`PLAN WORLD`：世界朝向走既有 2D top/plan 路径，倾斜/旋转 UCS 用对齐
    平面法向的 3D 透视相机并输出 `plan.perspective_fallback`；
  - 键入坐标（`HostController::capture_typed_tool_point`）、指针投影（`Viewport::screen_to_world`
    对非世界 UCS 做射线-平面求交）与 RECTANG/CIRCLE/ARC/ELLIPSE/POLYGON/SPLINE/WIPEOUT 平面创建
    经 UCS 本地坐标 ↔ 世界坐标转换；世界 XY 路径保持逐字节不变。
  - 具名 UCS 与 `PREVIOUS` 栈是**会话/视图状态**，不写 `cad-db`、不升 revision、不入历史，Viewer 合法；
    **尚未持久化到 `.ymodel`**。
- **右键“确定”**：绘制工具进行中时右键菜单首段提供上下文项 `menu.capture.confirm`
  （“确定”/“Confirm”），经共享命令漏斗派发 `CONFIRM`，与 Enter 等价；无活动工具时该项不显示。
- **点云打开/显示**：
  - 解码器 `cad-resources/src/pointcloud/` 支持 LAS（未压缩 1.0–1.4）、PLY 顶点云（ASCII/二进制；
    带面 PLY 仍归网格连接器）、PCD（ASCII/二进制；`binary_compressed` 具名拒绝）、XYZ/ASC、PTS、
    PTX、CSV；上限 5,000,000 点；错误保留 `pointcloud.*` 标记；LAZ 显式拒绝。
  - 文档模型为 `SemanticGeometry::PointCloud`（`cad:PointCloud`，class ordinal 22）+
    内容寻址 `BundledKind::PointCloud` 资源（`resources/pointcloud/<key>`，扩展名
    `las|ply|xyz|asc|pts|ptx|pcd|csv`）；`.ymodel` `FORMAT_MINOR` 升到 **62**。
  - 表示层 `DisplayPrimitive::Points` 由场景展开为零长线段对（复用现有 1px AA 线管线）；
    `DecodedPointCloudCache` 按资源键缓存并由 `CadSceneController` 在文档引用的键集未变时复用；
    超过 1,000,000 点时均匀抽稀显示并报 `pointcloud.display_decimated`；RGB 每通道 6 级量化近似。
  - `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`（`-POINTCLOUDATTACH` 同实现）：
    经宿主 named-file 桥读文件，原生载体后台 worker 解码（phase `decode`/`finalize`，
    `cad_status.pointCloudAttachProgress` 投影 + 前端状态栏进度，终态
    done/stale/cancelled/failed 状态行），按活动 UCS 的 `WorkPlane` 基点/旋转与 UCS 局部原点/缩放
    生成 `AcDbPointCloud` 并内嵌资源；创建走共享 create 漏斗，一条事务/一步撤销。坏扩展名/无文档/
    Viewer/`dom-canvas` 在宿主读取前或按名拒绝。

## 2. 实际执行（2026-12-17，Linux）

| 命令 | 结果 |
|---|---|
| `cargo check -p cad-app --locked` | exit 0 |
| `cargo test -p cad-app --lib --locked` | exit 0（**3987 passed / 3 ignored**；含 UCS、PLAN、UCSICON、右键无关的会话/渲染/点云附件/开图契约） |
| `cargo test -p cad-ui-core --lib --locked` | exit 0（**1117 passed / 1 ignored**；含 typed UCS/PLAN/UCSICON/POINTCLOUDATTACH 语法与宿主读取前拒绝） |
| `cargo test -p cad-host --lib --locked` | exit 0（**564 passed**；含 `POINTCLOUDATTACH` 终态状态行） |
| `cargo test -p cad-resources --lib --locked pointcloud` | exit 0（**26 passed**；LAS/PLY/PCD/XYZ/PTS/PTX/CSV 解码与拒绝） |
| `cargo test -p cad-domain --lib --locked` | exit 0（**320 passed**；含 work_plane 5） |
| `cargo test -p cad-db --lib --locked` | exit 0（**548 passed**） |
| `cargo test -p cad-representation --lib --locked` | exit 0（**395 passed**） |
| `cargo test -p cad-scene --lib --locked` | exit 0（**102 passed**） |
| `cargo test -p cad-domain --lib --locked ymodel` | exit 0（**48 passed**；点云 payload 往返、未知字段拒绝） |
| `cargo test -p cad-db --lib --locked point_cloud` | exit 0（**5 passed**；bounds/transform/快照往返/非法拒绝） |
| `cargo test -p cad-store-zip --lib --locked` | exit 0（**49 passed**；minor 链） |
| `cargo test -p cad-store-zip --test archive --locked` | exit 0（**18 passed**） |
| `cargo test -p cad-store-zip --test point_cloud_minor --locked` | exit 0（**2 passed**；点云写 minor 62 并可读回） |
| `cargo test -p cad-representation --lib --locked point_cloud` | exit 0（**4 passed**；Points 变换、未解码资源诊断、不可见不绘制、显示步长） |
| `cargo test -p cad-scene --lib --locked points` | exit 0（**7 passed**） |
| `cargo test -p cad-geometry --lib --locked` | exit 0（**91 passed**） |
| `cargo test -p cad-measure --lib --locked` | exit 0（**62 passed**） |
| `cargo test -p cad-spatial --lib --locked` | exit 0（**60 passed**） |
| `cargo test -p cad-cli-tools --lib --locked` | exit 0（**43 passed / 1 ignored**；`build-representation` 计数新增 `points`） |
| `cargo test -p app-web --locked` | exit 0（**155 passed**） |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | exit 0（有既有未使用函数 warning） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | exit 0 |
| `cargo check -p app-web --target wasm32-unknown-unknown --no-default-features --features viewer --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p <touched-crate> --all-targets --locked -- -D warnings`（`cad-domain`/`cad-db`/`cad-store-zip`/`cad-resources`/`cad-representation`/`cad-scene`/`cad-spatial`/`cad-measure`/`cad-geometry`/`cad-app`/`cad-host`/`cad-ui-core`/`cad-cli-tools`/`cad-connector-acadrust`/`cad-connector-gltf`/`cad-connector-mesh`） | 全部 exit 0 |
| `(cd apps/desktop-ui && npm test)` | exit 0（`tsc --noEmit` + **2633 passed**；含右键 Confirm、UCS 语法/图标、POINTCLOUDATTACH 语法与进度/状态栏） |
| `python3 scripts/check-architecture.py` | exit 0（42 packages acyclic） |
| `python3 scripts/check-file-size.py` | exit 0（5556 code files ≤ 1000 lines） |
| `python3 scripts/check-file-naming.py` | exit 0 |
| `python3 scripts/check-command-docs.py` | exit 0（0 mismatches） |
| `python3 scripts/check-i18n.py` | exit 0（4697 keys，2 catalogs） |
| `python3 scripts/check-tauri-capabilities.py` | exit 0 |
| `python3 scripts/check-fixture-manifest.py` | exit 0 |

## 3. NOT RUN / NOT VERIFIED

- **全量测试**：未运行 `cargo test --workspace --locked -- --test-threads=1`（按仓库“只验证改动范围”规则运行上述分 crate 用例）。
- **真实 GUI/GPU/像素**：未启动 Linux `native-below` 宿主、未做截图或真实鼠标右键菜单/点云显示验收；
  右键“确定”、UCS 图标、点云渲染与状态栏进度均只有 Rust/前端契约与单元测试证据。
- **其它载体运行时**：Windows/macOS/Android/iOS/Web 的运行时全部 **NOT VERIFIED**（仅 workspace /
  wasm 编译与 host 契约）；`dom-canvas`/Web 只读查看器不提供 `POINTCLOUDATTACH`（按名拒绝）。
- **真实点云文件与性能**：未用真实 LAS/PLY/PCD 大样本测试，未测内存/解码耗时/帧率；显示抽稀
  （1,000,000 点上限）与缓存复用只有单测，不是性能验收；L0/L1 golden 未做。
- **未实现边界**：具名 UCS 未持久化到 `.ymodel`；倾斜 UCS 的 `PLAN` 仅有透视相机回退（无正交
  投影路径）；点云测量、`PCEXTRACT*`、裁剪、颜色映射/样式、点云管理器、导出到其它格式均未实现；
  `POINTCLOUDATTACH` 的当前实现为“先嵌入内容寻址资源再创建实体”（两步 revision，实体创建本身
  一条事务/一步撤销）；后端解码器无逐点进度计数，进度 `done/total` 为 indeterminate。
