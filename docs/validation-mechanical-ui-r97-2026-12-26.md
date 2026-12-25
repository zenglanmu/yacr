# 机械设计域 UI / 能力复刻第 97 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 类型/行数/文案/真实运行时问题并验收。本轮交付：

1. **真实 `MATE CONCENTRIC`**（两个圆柱 B-Rep 面的同轴心配合、`flipped`、`MATEFLIP` 支持、
   `.ymodel` minor **78**）（`b7f6412a9`）。
2. **`COMPONENTPATTERN CIRCULAR`**（绕世界 Z 轴的圆周零部件阵列，等距规则与 LINEAR 共享）；
   UI 面板新增线性/圆周模式（`d76c6a6b1`）。
3. **DisplayManager Cameras（相机）页**：真实命名视图列表、`VIEW SAVE/RESTORE/DELETE`
   （`21e68e175`）。
4. **普通 CommandManager 按文档上下文显示页签** + 状态栏“编辑零件/编辑装配体/编辑工程图”
   （`da2c5b629`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b7f6412a9` | **`MATE CONCENTRIC`**：`MateKind::Concentric`；`MateRef::Axis{anchor,direction}`；`resolve_mate_ref` 对 `BrepSurface::Cylinder` 应用 placement 得到轴；`sub_element_delta`：轴方向对齐（`flipped` → `-d1`）、绕第二 anchor 旋转、平移到第一条轴线上最近点（保留沿轴滑动）；`apply_mate`：Concentric 必须两个圆柱面子元素（整组件/平面/边/混合 → `assembly.mate.concentric_reference`），其它 kind 拒绝 Axis；`MATEFLIP` 支持 Concentric；`MATE CONCENTRIC` 语法；`.ymodel` minor **78**（`has_mate_concentric()`、`FORMAT_MINOR_CONCENTRIC_MATE`、`document_minor` 顶部判定、minor 表/读 gate 测试、`FORMAT_MINOR` 77→78）；前端 `argument-assembly-grammar.ts`、`mate-types.ts`（pending 仅剩 tangent）、`MateList.tsx` 注释、i18n（`assembly.item.mate_concentric`、`assembly.mate.concentric`、更新 pending/more_mates 文案）；测试 `assembly_concentric_mate.rs`（5）、cad-domain/cad-ui-core/store-zip/前端套件。 |
| `d76c6a6b1` | **`COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`**：负载 `ComponentPatternMode{Linear{offset} | Circular{angle_deg,center}}` + `ComponentPatternInput{count,mode}`；`app_assembly_pattern.rs`（由 `app_assembly.rs` 拆出以守 1000 行门禁）共享源校验/事务/撤销；等距：`|angle|==360` → `angle/count`，否则 `angle/(count-1)`；副本 `transform = rotation_axis(Z, i*spacing, center).matrix_mul(&source.transform)`；拒绝 `componentpattern.{argument,count,offset,angle,center,selection,not_component,payload,cap,transform}`；`assembly_arguments.rs` 双形式；前端 `argument-commands.ts`、`component-pattern.ts` 新增 `componentPatternCircularCommand`、`ComponentPatternPanel` 线性/圆周模式；i18n 9 个成对键；测试 `assembly_circular.rs`（7）等。 |
| `21e68e175` | **DisplayManager Cameras 页**：`DisplayManagerTab` 加 `'cameras'`，顺序 `appearance, cameras, scenes, shadows, fog`；新 `DisplayCamerasBody.tsx` 读 `shell.status.views`（复用 `named-views.ts` 校验/命令构造与 `useNamedViewActionController`），显示名称/2D-3D/空间/camera eye-target 摘要；保存当前视图（名称输入 + `VIEW SAVE "<name>"`）、设为当前（`VIEW RESTORE "<name>"`）、删除二次确认（`VIEW DELETE "<name>"`）；busy/无文档/空状态、失败原文 role=alert、成功 role=status；机械域 CSS；i18n 8 对键；测试更新 + 新 `mechanical-display-cameras.test.ts`。 |
| `da2c5b629` | **普通 CommandManager 按 kind + 状态栏编辑上下文**：`ribbon.ts` 新 `MECHANICAL_RIBBON_TABS_BY_KIND`（part → 特征/草图/评估/视图/选项；assembly → 装配体/…；drawing → 工程图/…；复用同一 tab 对象；`MECHANICAL_RIBBON_TABS` 7 个不变、未知/缺省 kind 仍用全部 7 个）；`chrome.tsx` 普通机械域按 `documentKind` 选集、bandKey `mechanical-${kind}-band`（简化仍 `mechanical-simplified-${kind}`，其它域不变）；`status-facts.ts` + `StatusBar.tsx` 按 kind 显示 `mechanical.status.editing_{part,assembly,drawing}`；i18n +2 键；测试更新。 |
| `ffe4fedda` | **主控修复**：`app_assembly.rs` 1024 行 → 拆分 `app_assembly_pattern.rs`（702/332 行）并注册模块；`ids.rs` 1002→998、`command_payload.rs` 1001→998（压缩新增注释）；`assembly_circular.rs` 测试：`90.0` 类型标注、把“quarter-turn”测试的 angle 改成 360°（与等距规则一致：4 实例 = 90°/180°/270° 副本；原测试与 `partial_sweep` 规则自相矛盾）；移走孤立 doc 注释（clippy `empty_line_after_doc_comments`）。 |
| `505089bc1` | **主控修复（TS）**：`chrome.tsx` 的 `ordinaryKind` 显式标 `MechanicalDocumentKind | null`（`shell.status.documentKind` 为 any 导致索引报错）；`DisplayCamerasBody.tsx` 的 `views` 显式标 `readonly CadViewStatus[]`（`shell.status.views` any 导致隐式 any）；同步两条源级断言测试。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r97-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r97-concentric.md`、
`docs/validation-mechanical-ui-r97-circular.md`、
`docs/validation-mechanical-ui-r97-cameras.md`、
`docs/validation-mechanical-ui-r97-ribbonkind.md`。

## 2. 本轮用户可见变化

- 装配配合面板新增真实“同轴心配合”（两点圆柱面选择、`MATE CONCENTRIC`）；相切仍 pending。
  同轴心配合保留沿轴滑动，`MATEFLIP` 可翻转轴对齐；`.ymodel` 含同轴心配合时写 minor 78。
- 线性零部件阵列面板新增模式选择：线性（原行为）与圆周（实例总数、角度、中心 X/Y/Z），
  圆周副本在世界空间绕 Z 轴旋转；满 360° 与部分扫掠的等距规则与 SolidWorks 一致。
- DisplayManager 新增“相机”页：列出文档真实命名视图（名称、3D/2D、空间、视点/目标），
  可保存当前视图、设为当前、删除（真实 `VIEW` 命令）；空/无文档有明确提示。
- 普通 CommandManager 页签随文档上下文变化：零件只显示 特征/草图/评估/视图/选项，装配体
  显示 装配体/…，工程图（活动图纸时）显示 工程图/…；状态栏显示“编辑零件/编辑装配体/
  编辑工程图”。旧宿主缺 `documentKind` 时保留全部 7 页签。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked  PASS
cargo test -p cad-domain --lib assembly --locked                  PASS 12 passed
cargo test -p cad-app --lib --locked                              PASS 4643 passed / 0 failed / 3 ignored
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 20 passed
cargo test -p cad-db --lib snapshot --locked                      PASS 120 passed
cargo test -p cad-store-zip --test mate_concentric_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test mate_alignment_minor --locked  PASS 5 passed
cargo test -p cad-store-zip --lib minor --locked                  PASS
cargo test -p cad-ui-core --lib --locked                          PASS 1436 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6246 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  PASS（clean 后 12m43s）
python3 scripts/check-i18n.py                                     PASS 10713 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7046 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

**环境事故记录（主控）**：一次截图尝试把 `HOME` 设为临时目录以隔离应用配置，导致 cargo 改用
临时 HOME 下的第二个 1.99.1 toolchain/registry 编译，之后恢复正常 HOME 时 target 中混入两套
toolchain 的对象文件，`app-linux` 链接报 `undefined hidden symbol ... precondition_check` /
`/tmp/r96-home/...`。已删除临时 HOME 并 `cargo clean`（释放 ~131 GiB，磁盘 178 GiB 可用），
从干净缓存重建 `app-linux` 成功；后续运行不再修改 `HOME`（只用独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`）。该事故不影响源码。

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r97-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r97-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r97-ribbon-part.png/.log`（probe `probe-r97-ribbon.js`，`/tmp/sw26-r94-a.ymodel`） | 打开零件文档（不切简化） | `kind="part"`、`tabs=["特征","草图","评估","视图","选项"]`、`state="编辑零件"`。 |
| `r97-ribbon-assembly.png/.log`（同 probe，`assembly-mechanical.ymodel`） | 打开装配体文档 | `kind="assembly"`、`tabs=["装配体","草图","评估","视图","选项"]`、`state="编辑装配体"`。 |
| `r97-ribbon-drawing.png/.log`（同 probe，`drawing-mechanical.ymodel`） | 打开图纸文档，点击底部 `Sheet1` 布局页签 | 切换前 `kind="part"`、`tabs=["特征","草图","评估","视图","选项"]`、`state="编辑零件"`；切换到 Sheet1 后 `kind2="drawing"`、`tabs2=["工程图","草图","评估","视图","选项"]`、`state2="编辑工程图"`。 |
| `r97-cameras.png/.log`（probe `probe-r97-cameras.js`，`/tmp/sw26-r94-a.ymodel`） | `cad_command` `VIEW SAVE "cam1"` → 左管理器切 DisplayManager → “相机”页 → 点击 cam1 的“设为当前” → 输入 `cam2` 并点“保存当前视图” | `saveAck={"accepted":true}`、`views=["cam1"]`、`body=true`、`names=["cam1"]`、`restoreButton=true`、`notice="当前视图已设为“cam1”。"`、`error=null`、`namesAfterSave=["cam1","cam2"]`、`notice2="已将当前视图保存为“cam2”。"`。 |

人工看图（多模态）确认：零件/装配体/工程图三张截图的普通 CommandManager 页签与状态栏文案
正确；`r97-cameras.png` 左面板显示“显示管理器”页签“外观/相机/场景/阴影/雾”，相机页列出
cam1/cam2 两行（三维 模型空间 透视、视点/目标摘要、设为当前/删除）与保存成功提示。

未能验证：
- 真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/iOS 运行时。
- 真实 GUI 中用鼠标在图形区选择两个圆柱面并点配合面板“同轴心”按钮的端到端链路（后端
  测试用真实 B-Rep 圆柱面夹具；UI 面板只有模型/源码断言）；`MATEFLIP` 对同轴心配合的
  GUI 点击流程未点验。
- 圆周零部件阵列的面板模式切换/真实点击派发（测试覆盖构造/源码；后端用真实命令夹具）。
- 相机页的删除二次确认真实点击（源码/模型测试覆盖；探针只点了设为当前与保存）。
- 大列表滚动、窄屏布局、像素 diff。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Lights / Decals 页真实数据（Cameras 为命名视图，不是镜头/视场对象）。
2. 配合：`MATE TANGENT`（相切）仍 pending；`CONCENTRIC` 只接受圆柱 B-Rep 面（圆锥/球/圆边
   未支持）；Quick Mates 菜单仍只有重合/平行/更多配合面板。
3. 普通 CommandManager 页签子集基于派生的 `documentKind`（非持久文档类型）；Markup 页签、
   Layout 页签等未实现；3DEXPERIENCE / Design Library 等联网内容按用户要求不实现。
4. Hole Wizard 完整能力、其余数组/镜像/草图构造几何、视图比例/旋转、明细表派生列等；
   其它载体运行时验证。
5. 真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`MATE`/`COMPONENTPATTERN`
沿用），插件 `ai-agent` 命令归属镜像无需更新。
