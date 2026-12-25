# 机械设计域 UI / 能力复刻第 96 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 计数/格式/真实运行时问题并验收。本轮交付四条主线：

1. **Task Pane 文件资源管理器真正打开文件**：新 Tauri-only `cad_open_path` 命令 + 5 个宿主
   seam + 文件行可点击打开（`80775e126`）。
2. **配合对齐翻转 + 锁定旋转**（新真实命令 `MATEFLIP`、新配合种类 `LOCKROTATION`、
   `.ymodel` minor **77**、`flipped` 持久化）（`66a57eab2` + 主控修复 `1e4d931f7`）。
3. **文档上下文 + Simplified Interface 按类型切换 CommandManager**：`cad_status.documentKind`
   （part / assembly / drawing）+ Basic Assembly Tools / Basic Drawing Tools 两个简化页签组
   （`29307685b`）。
4. **Context Toolbar 官方偏好 `Show flip alignment and lock rotation after quick mates`** +
   Quick Mates 之后真实的 Flip Alignment / Lock Rotation 跟随按钮（`ac6adc989`）。

另有主控整合提交：`1e122ecb1`（目录计数/文案/格式/边缘键修复整合）、`47310d4a2`（插件子模块
命令归属镜像）、`36bbc38d8`（宿主文件格式）、`f1c60c76e` 之前为第 95 轮。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `80775e126` | **`cad_open_path` + File Explorer 打开文件**：`cad-ui-core` registry 新 tauri-only 行；`ShellRecentHost` trait 加 `open_path(&str)`（`Started`→Ok、`Busy`→`open.busy: ...`、错误原文）；5 宿主实现（Linux/Windows/macOS/iOS/Android 各自 owner-thread 编组调用 `session.open_path`）；`cad-desktop-shell` 手写命令 + impl（无 seam → `unsupported-runtime: cad_open_path`，空路径 → `openpath.invalid_payload`）；Web 适配器显式拒绝 `unsupported-runtime: cad_open_path`；`FileExplorerBody` 文件行改为真实按钮，点击 `joinDesignCenterPath` 后 `invoke('cad_open_path', { path })`，在途/加载禁用，拒绝原文 `role=alert`；新增文件行 hover/focus/disabled/error 样式；测试更新 + `docs/validation-mechanical-ui-r96-openpath.md`。 |
| `66a57eab2` | **配合对齐翻转 / 锁定旋转**：`MateKind::LockRotation`（`lock_rotation`）+ `MateRow.flipped`（default false，false 省略；老 JSON 缺字段=false）；求解器原点 `Parallel` flip 目标 `-local_x(first)`；子元素面/边 `Coincident`/`Parallel` 法向翻转语义；`LockRotation` 存/解有符号相对角（创建时写入、二次求解 no-op，被其它配合转走后末轮“锁定优先”拉回）；新 `CommandId::MateFlip` + `MATEFLIP`（无 payload；最后一条可翻转配合：`Parallel`、带子元素 `Coincident`；拒绝 `mateflip.no_mate`/`mateflip.unsupported_kind: <token>`/`mateflip.takes_no_argument`；几何变化一事务一撤销；翻转标记进会话 mates 表持久化；元数据不进 undo）；`MATE LOCKROTATION` 语法（仅整组件）；前端 catalog/域准入/语法/helpers；`.ymodel` minor **77**（`FORMAT_MINOR`、`FORMAT_MINOR_MATE_ALIGNMENT`、`has_mate_alignment()` tier、`document_minor` 顶部判定、`ymodel.unsupported_minor` 读 gate、minor 表测试）；大量 Rust 合同测试 + `docs/validation-mechanical-ui-r96-mateflip.md`。 |
| `29307685b` | **文档上下文 + Simplified CommandManager 按类型**：`CadStatus.document_kind`（camelCase `documentKind`，无文档省略）；派生（`snapshot/document_kind.rs`）：活动空间 Paper → `drawing`；模型空间含任意 `SemanticGeometry::Insert` → `assembly`；否则 `part`；前端 `cad-status-shape.ts`/`cad-status-parse.ts` 容忍缺失与未知；`ribbon.ts` 新 `BASIC_ASSEMBLY_TOOLS`/`BASIC_DRAWING_TOOLS`（各 6 个真实 large 按钮，复用 normal ribbon 行，无 pending）与 `MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND`、`mechanicalDocumentKind()`；`chrome.tsx` 按 `documentKind` 选简化页签，`bandKey` 含 kind（切换类型重挂载回首个 non-accent）；Help Center 遍历三套简化页签（新行全部复用 normal token，计数不变 158）；i18n 两新 tab 键；测试 + `docs/validation-mechanical-ui-r96-dockind.md`。 |
| `ac6adc989` | **Quick Mates 跟随选项**：`context-toolbar-store.ts` 新 `showFlipAlignmentLockRotation`（默认 true；旧 v1 缺字段默认 true；错类型整包默认；同 key）；Customize → Toolbars → Context Toolbar 新 checkbox（官方顺序 quick mates 后、shortcut menu 前；`toolbarsAtDefaults` 纳入；Reset 恢复）；新纯模型 `selection-quick-mate-options.ts`（Flip → `MATEFLIP` 仅 parallel 后；Lock → `MATE LOCKROTATION` 两种 kind 后；`quickMateEntryEnabled` 准入；selection identity 来自 `breadcrumbSelectionIdentity`；reducer 清除）；`SelectionQuickMates.tsx` 派发 quick mate 后记录 lastQuickMate，同 selection 且偏好开启时渲染两个真实按钮，禁用不派发，selection 变化/偏好关/组件隐藏清除；i18n +3 键；测试 + `docs/validation-mechanical-ui-r96-quick-mate-options.md`。 |
| `1e4d931f7` | **主控修复（真实 bug）**：`mesh:edge-index:<n>` 是对“按坐标排序的唯一边列表”的下标，组件一平移排序就变，导致第二次求解（MATEFLIP / 重开）把边解析到别的边（新 `an_edge_coincident_mate_flip_reverses_the_edge_direction` 测试实测失败）。改为新持久化键 `mesh:edge-vertices:<a>:<b>`（显示网格顶点下标，`transform_geometry` 原位变换顶点保持顺序，故跨所有放置稳定）；旧 `mesh:edge-index:<n>` 与原始坐标键仍可读；`canonical_sub_element`/`resolve_mate_ref` 相应更新；测试断言同步。 |
| `1e122ecb1` | 跨 lane 计数/文案/格式：`draw.kind` 标签 877→878、hint 751→752 与出新 digest（`draw.kind.mateflip`+`.hint`）；`draw.kind.mateflip.hint` 改写去除开发术语（按 `ui-copy-clean-batch10` 的用户文案规则）；`cad-app/src/command_id/ids.rs` 1008→998 行（压缩 `MATEFLIP` 与 `DIMLINEAR` 注释到 1000 门禁内）；`cargo fmt --all` 全量格式；`document_kind_projection.rs` `ObjectId` 改 `cad_domain::ObjectId`；插件命令镜像补 `MATEFLIP`。 |
| `47310d4a2` | 插件子模块 `plugins/ai-agent` 的 `MECHANICAL_COMMANDS` 加 `MATEFLIP`（子模块提交 `a714dce`；**未 push 远端**，仅本地 gitlink）。 |
| `36bbc38d8` | 5 宿主 recent seam 文件 `cargo fmt`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r96-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r96-openpath.md`、
`docs/validation-mechanical-ui-r96-mateflip.md`、
`docs/validation-mechanical-ui-r96-dockind.md`、
`docs/validation-mechanical-ui-r96-quick-mate-options.md`。

## 2. 本轮用户可见变化

- Task Pane 文件资源管理器：文件行不再是只读静态行，点击即用真实路径打开文档
  （`cad_open_path`，宿主/导入拒绝原文显示）；目录行仍导航；Up/Refresh/路径输入保持。
- 装配体配合：`MATEFLIP` 翻转最后一条可翻转配合的对齐并重新求解（原点平行转 180°，面/边
  重合/平行翻转法向关系）；`MATE LOCKROTATION` 锁定当前相对旋转朝向；`.ymodel` 以 minor 77
  持久化 `flipped` 与 `lock_rotation`（旧档仍按原 minor 读）。
- Simplified Interface 的 CommandManager 现在按文档上下文显示：零件 → 基本建模工具、特征、
  草图、评估；装配体 → 基本装配体工具（插入零部件/重合配合/平行配合/更多配合/线性零部件
  阵列/替换零部件）、装配体、草图、评估；工程图（活动空间为图纸）→ 基本工程图工具（新建图纸/
  投影视图/材料明细表/智能尺寸/视图调色板/焊件切割清单）、工程图、草图、评估。
- Customize → Toolbars → Context Toolbar 出现官方第 5 个选项“快速配合后显示翻转对齐和锁定
  旋转”（默认开）；用 Quick Mates 建配合后（同 selection）出现“翻转对齐”（平行配合后）与
  “锁定旋转”（重合/平行后）两个真实按钮，走 `MATEFLIP` / `MATE LOCKROTATION`。
- 网格边配合持久化键改为顶点下标（`mesh:edge-vertices:a:b`），组件移动/重开/翻转后再求解
  仍指向同一条边（旧 `mesh:edge-index` 仍可读取）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-desktop-shell -p cad-host --all-targets --locked   PASS
cargo test -p cad-domain --lib assembly --locked                  PASS 10 passed
cargo test -p cad-app --lib --locked                              PASS 4634 passed / 0 failed / 3 ignored
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 20 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed（修复后）
cargo test -p cad-db --lib snapshot --locked                      PASS 120 passed
cargo test -p cad-store-zip --test mate_alignment_minor --locked  PASS 5 passed
cargo test -p cad-store-zip --test layer_settings_minor --locked  PASS 7 passed
cargo test -p cad-store-zip --lib minor --locked                  PASS
cargo test -p cad-store-zip --locked                              PASS（全部测试目标）
cargo test -p cad-ui-core --lib --locked                          PASS 1436 passed / 0 failed / 1 ignored
cargo test -p cad-ui-core the_open_path_seam_maps_started_busy_and_platform_errors --locked PASS
cargo test -p cad-ui-core the_pinned_command_name_is_stable --locked PASS
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS
cargo test -p cad-host --lib mechanical --locked                  PASS 16 passed
cargo test -p cad-desktop-shell --lib --locked                    PASS 93 passed
cargo test -p app-web --locked                                    PASS 156 passed
cargo check -p app-linux --all-targets --locked                   PASS
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-desktop-shell --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6233 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
python3 scripts/check-i18n.py                                     PASS 10692 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7037 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy（workspace）；web/wasm 构建；Windows/
macOS/Android/iOS 交叉编译（本次只改了各宿主 `recent.rs` 的 trait 实现与格式，Linux 编译了
`app-linux`，其它宿主 **仅源码/契约，未编译验证**）；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）。部分运行使用独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r96-xdg`）让应用从默认 UI 状态启动
（不复用上一次运行持久化的 Simplified 开关）。截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r96-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r96-file-open.png/.log`（probe `probe-r96-open.js`，`--dwg /tmp/sw26-r94-a.ymodel`） | 通过 Task Pane 文件资源管理器读 `/home/zenglanmu/sources/rust/yacr/apps/desktop-ui/test/fixtures`（67 文件），点击 `mechanical-shell.ymodel` 文件行 | `beforeLabel=/tmp/sw26-r94-a.ymodel` → `afterLabel=/home/.../fixtures/mechanical-shell.ymodel`、`afterDomain=cad2d`、`openError=null`：**真实点击打开成功**（`cad_open_path` 端到端）；人工看图确认文档标签变为 mechanical-shell.ymodel 且内容为该文档。 |
| `r96-kind-part.png/.log`（probe `probe-r96-kind.js`，`/tmp/sw26-r94-a.ymodel`） | 打开机械域零件文档并 View > Workspace > Simplified Interface | `kind="part"`、`domain="mechanical"`、`activeSpace={"kind":"model"}`、`tabs=["基本建模工具","特征","草图","评估"]`、6 个 Basic Modeling 大按钮。 |
| `r96-kind-assembly.png/.log`（同 probe，`assembly-mechanical.ymodel`） | 派生自旧 `assembly-two-components.ymodel`：只把失效的 `application_domain:"assembly"` 改为 `"mechanical"`（旧 fixture 自 ADR-0053 后不可打开；派生副本重打包，未改原 fixture），打开后切换简化界面 | `kind="assembly"`、`activeSpace={"kind":"model"}`、`tabs=["基本装配体工具","装配体","草图","评估"]`、6 个按钮 `["插入零部件","重合配合","平行配合","更多配合（距离/角度）","线性零部件阵列","替换零部件"]`。 |
| `r96-kind-drawing.png/.log`（probe `probe-r96-drawing.js`，`drawing-mechanical.ymodel`） | 派生自旧 `drawing-sheet.ymodel`（`application_domain:"drawing"`→`"mechanical"`），打开后点击底部 `Sheet1` 布局页签切换活动空间，再切换简化界面 | 切换前 `kind="part"`、`activeSpace=model`；切到 Sheet1 后 `kind="drawing"`、`activeSpace={"kind":"paper","id":1}`、`tabs=["基本工程图工具","工程图","草图","评估"]`、6 个按钮 `["新建图纸","投影视图","材料明细表","智能尺寸","视图调色板","焊件切割清单"]`。 |

人工看图确认：零件简化界面 4 页签 + Basic Modeling 6 大按钮；装配体简化界面 Basic Assembly
Tools 6 大按钮（左树显示 PART_A/B/C 与 配合 文件夹）；工程图简化界面 Basic Drawing Tools
6 大按钮（Sheet1 活动、标题栏/尺寸可见）。

未能验证：
- 真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/iOS 运行时；
  其它宿主 `ShellRecentHost::open_path` 只做了源码/契约，未编译或运行。
- 真实 GUI 点击 Quick Mates 菜单行后出现 Flip/Lock 按钮并点击执行（`MATEFLIP` /
  `MATE LOCKROTATION` 的后端合同测试与前端源码/模型测试通过，但真实宿主点击链未点验）。
- `MATEFLIP`/`MATE LOCKROTATION` 对真实含面/边子元素的 GUI 选择流程（菜单/选择面包屑）
  未点验；只验证后端测试与面/边夹具。
- 旧 `assembly-two-components.ymodel` / `drawing-sheet.ymodel` 因 `application_domain` 使用已
  移除的 `assembly`/`drawing` 域 token 而无法打开（历史 fixture 未修，仅为本轮截图派生修改
  副本）；派生副本不在主测试夹具里。
- 大目录/权限/符号链接/Windows 路径的 File Explorer 打开；窄屏滚动布局；像素 diff。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Cameras / Lights / Decals 真实数据仍缺；Task Pane 的 File Explorer 只做了
   打开文件（无“在应用文件夹中打开”、拖入图形区/设计树）。
2. Simplified Interface：Basic Assembly/Drawing Tools 已按本应用派生的 part/assembly/drawing
   上下文切换（非持久文档类型）；官方按文档类型的完整普通 CommandManager 页签切换、Markup
   等仍未实现；3DEXPERIENCE / Design Library 等联网内容按用户要求不实现。
3. 配合：翻转对齐只支持平行与面/边重合；LockRotation 为整组件原点配合；相切/同轴配合仍
   pending；Quick Mates 菜单仍只有重合/平行/更多配合面板；跟随按钮不读回宿主执行结果。
4. 零件/装配：Hole Wizard 完整能力（草图点/面法向/标准规格/特征历史重建）、圆周/镜像零部件
   阵列、其它载体运行时验证（`WELDCUTLISTEXPORT`、`cad_open_path` 等）。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试/构建，lane 文档的 NOT RUN 记录保持；`plugins/ai-agent` 的 gitlink 更新仅在本地
（未 push 远端），若后续推送需先把子模块提交发布到 `yacr-ai-agent` 远端。派生说明文件
（assembly-mechanical.ymodel / drawing-mechanical.ymodel）只用于本轮截图，不是主夹具。
