# 机械设计域 UI / 能力复刻第 108 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **镜像零部件 `MIRRORCOMPONENT <X|Y|Z> [<offset>]`**（新命令 ID；复制型镜像；装配体页签
   “镜像零部件”行 + 新托盘面板）（`55721ad75`）。
2. **`DRAWSMARTDIM` 支持可见模型 ARC → 半径标注 `R…`**（`3c5457eb1`）。
3. **Customize 两类“已添加命令”列表拖拽重排**（`931181c5b`）。
4. **焊件型材行内删除（两步确认）**（`f4690aa14`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `55721ad75` | **镜像零部件**（lane `mirrorcomponent`，50 文件）：新 base `CommandId::MirrorComponent`（Work-only；`capabilities.rs`、`application_edit_dispatch.rs`、`drawing_command.rs`）+ `CommandPayload::MirrorComponent(MirrorComponentInput { plane: WorldAxis, offset: Option<f64> })`（`payload_extra/mirror_component.rs`；`ids.rs`/`command_payload.rs` 压缩注释后各 1000 行）；新 `crates/cad-app/src/app_assembly_mirror.rs`：选择非空顶层模型空间 INSERT（拒绝码 `mirrorcomponent.selection`/`foreign_document`/`not_addressable`/`not_component`/`missing`），`M = T(2k·axis)·reflection_axis(plane)`（`offset` 缺省 0；非有限/2k 溢出 `mirrorcomponent.offset`；裸/错 payload `mirrorcomponent.argument`；变换失败 `mirrorcomponent.transform`），每个源 INSERT 创建新 INSERT（同 block、`transform = M·source.transform`、attributes 克隆、同 layer/Model、新 id/draw_order），原件保留，一事务/一步撤销，`objects` 新 id，诊断 `mirrorcomponent.applied`，Viewer `PermissionDenied` 零写入；无 schema/minor。cad-ui-core：`parse_mirrorcomponent_argument`（X/Y/Z 大小写不敏感 + `parse_signed_decimal` 可选 offset）、selector/`ARGUMENT_SELECTORS`/base 命令表/argument_command 分支、`EXPECTED_COMMAND_COUNT` 367→368、golden 列表、`command_vocabulary` 同步。前端：`argument-assembly-grammar.ts` `MIRRORCOMPONENT`（×3 `ARGUMENT_COMMANDS` 快照）、`command-domains.ts`、`catalog.ts`、`helpers-host-names-a.ts`；新 `MirrorComponentPanel.tsx` + `mirror-component.ts`（轴单选 X/Y/Z 默认 X、可选偏移、默认空、本地校验、单 `invoke('cad_command')`、无文档禁用、宿主拒绝 `role=alert`）；`SHELL_ACTIONS.mirrorComponent`/panel-actions/tray 末尾 `assembly.mirrorComponent`/slots/tray-body/registry；装配体页签 `ASSEMBLY_COMPONENTS` 行 `mechanical.mirror_component`（icon mirror，无 hintKey）；帮助 162→163（candidates 128→129、hidden 119→120，explicit 34/visible 43 不变）、`draw.kind` 标签 883→884 与摘要（zh `5605b4e4fdc7dc22b1f4d8ae8a341d5927548c9b47050eebf8bfe16dc2b18067`，en `86fd41fd7b265dc52b894e85e49027c405171d58079b6181a03f0cbd59aa23de`）；i18n 11 对键；测试 `crates/cad-app/src/tests/assembly_mirror.rs`（4：矩阵/offset/多组件/旋转缩放/属性/去重/撤销/拒绝/Viewer）、`assembly_arguments.rs`（9）、`mechanical-mirror-component.test.ts`（9）。边界：镜像副本为 det=−1 普通 INSERT，真实渲染/命中/配合求解 NOT VERIFIED，不创建派生零部件文件。 |
| `3c5457eb1` | **ARC 半径智能尺寸**（lane `arcdim`）：`app_drawing_items.rs` 的 `draw_smart_dim` 接受顶层模型空间 `Arc`（与 CIRCLE 同校验：layer 可见且未冻结、法向 ±Z 面向活动视图、圆心与弧中点投影均在 `viewport.paper_bounds()`、radius 有限 >1e-9、|sweep|>1e-12）；`mid_angle = start + sweep/2`，模型中点复用 `app_extended_w9_draw::arc_point`（+Z `(cos,sin)`，−Z `(−cos,sin)`）；`sheet_w.rs` 抽出共享 `radial_dimension_entities(rim, anchor, prefix, value)`（LINE+TEXT、layer 0、draw_order 100/101、字高 3.5），`diameter_dimension_entities` 签名/公式不变，新增 `radius_dimension_entities(mid, radius)`（rim=纸面弧中点、anchor=mid+(4,4)、prefix `R`）；文本 `R{radius:.2}`；诊断 `drawing.smart_dimension` 含 `radius {:.2}`；其它几何仍 `drawsmartdim.not_line`（消息更新 "LINE, CIRCLE or ARC"）；i18n `drawing.item.smart_dimension.hint` 两目录更新；测试 `smart_dim.rs`（14：新增 6 个 ARC 用例含 −Z normal、隐藏/冻结、弧中点出界、退化；旧 ARC 拒绝改为 ELLIPSE → not_line）；`ui-copy-clean-batch4.test.ts` 同步。无新 CommandId/payload/schema/minor。 |
| `931181c5b` | **Customize 拖拽重排**（lane `customizedrag`，仅前端）：新 `AddedCommandsList.tsx`（104 行；两类“已添加命令”列表共享行渲染：`draggable`、DragStart `setData('application/x-yacr-added-command', token)`+`setData('text/plain', token)`、`effectAllowed='move'`、DragOver `preventDefault()`+`dropEffect='move'`、Drop `preventDefault()` 读 MIME/text 回退、上移/下移/移除/aria/data/未知 token/空态不变）+ `added-command-drag.ts`（40 行纯函数 `addedCommandDropMove(commands, source, target)` → `{from,to}|null`）；`CommandManagerCustomizeDialog.tsx` 988→948 行（只留目标/空态/接线：自定义 `onMove → moveCustomTabCommand`、内置 `onMove → moveBuiltInTabCommand`，目标不变）；`from = indexOf(source)`、`to = 目标行下标`（模型语义已确认：移除 from 后插入到下标 to），仅 `from>=0 && from!==to` 调 onMove；跨列表/跨 MIME/同行 no-op；无新存储/IPC/命令/i18n；测试 `added-command-drag.test.ts`（纯 helper + 组件源码断言）+ `custom-tabs.test.ts`/`builtin-tab-additions.test.ts` 断言迁移同步。 |
| `f4690aa14` | **型材行内删除两步确认**（lane `weldrowactions`，仅前端）：`WeldmentPanel.tsx`（439 行）`pendingDelete: string|null`；行内按钮：`pendingDelete !== name` → “删除”（只 `setPendingDelete(name)`，不派发）；`===` → “确认删除”（先 `setPendingDelete(null)` 再 `void run(weldProfileDeleteCommand(name), weldmentPanelInvalidKey('profileName'))`）与“取消”（清 pending）；`selectProfile` 清 pending；三个按钮 aria-label 为“本地化标签 + 空格 + profile.name”；复用 `.assembly-mates__apply-button` 与既有 `disabled={locked}` fieldset；单 `invoke('cad_command')` 漏斗、`role=alert`、无 confirm/timer/storage；i18n 3 对键 `weldment.panel.profile.{delete_row,delete_confirm,delete_cancel}`；CSS 最小规则 `.weldment-panel__profile-row > button { flex: 0 0 auto; }`；测试 `mechanical-weldment-panel.test.ts`（708 行）同步 + 新用例“首击不派发、确认才派发、取消无派发”。 |
| `1753c560d` | 主控修复：`crates/cad-app/src/tests/assembly_mirror.rs` 编译错误（`model_space()` 返回 `Vec<&DbEntity>` → `.into_iter().filter`）；镜像测试点坐标把**源局部点**误当世界点（源 INSERT 放在 (4,2,3)：副本 `apply_point((1,2,3))` 实为世界 (5,4,6) 镜像后的 (−5,4,6)，offset 测试改用源局部原点/平面上的世界点推导），期望修正为 `M·source` 的真实结果；`ids.rs` 1001→1000（合并 PARAM 注释两行，修 file-size 门禁）；`plugins/ai-agent` 子模块 `command-ownership.ts` 加 `MIRRORCOMPONENT`（子模块提交 `fdbfe9b`，**本地 only，未推送**）并更新 main gitlink。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r108-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r108-mirrorcomponent.md`、
`docs/validation-mechanical-ui-r108-arcdim.md`、
`docs/validation-mechanical-ui-r108-customizedrag.md`、
`docs/validation-mechanical-ui-r108-weldrowactions.md`。

## 2. 本轮用户可见变化

- 装配体页签 → 镜像零部件：面板选世界平面 X/Y/Z 与可选偏移，点“镜像零部件”后为每个选中的顶层
  零部件生成镜像副本（原件保留，副本带反射变换）；拒绝原文显示。
- 图纸中智能尺寸选中可见模型圆弧 → 写 `R<半径>` 文本与引线。
- Customize 的“已添加的命令”列表（自定义与内置页签）可直接拖拽行重排，上移/下移/移除按钮不变。
- 焊件面板的型材列表行内有“删除”，首击仅进入确认态（确认删除/取消），确认后才派发删除命令。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib --locked                              PASS 4767 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1471 passed / 0 failed / 1 ignored
cargo test -p cad-app --lib assembly_mirror --locked              PASS 4 passed
cargo test -p cad-app --lib smart_dim --locked                    PASS 14 passed
cargo test -p cad-ui-core assembly_arguments --locked             PASS 9 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS 15 passed
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked PASS 1 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6431 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10942 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7153 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r108-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r108-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r108-mirror-component.png/.log`（probe `probe-r108-mirrorcomponent.js`，装配体夹具 `assembly-mechanical.ymodel`；零件夹具无“装配体”页签，故在装配体夹具上验证） | 切到“装配体”页签 → 点“镜像零部件”行 → 读面板 → 点“镜像零部件”（无选择） | `tabs=["装配体","草图","评估","视图","选项"]`、`ribbonButton=true`、`panel=true`、`radios=3`、`applyButton=true`；状态栏 `InvalidInput("mirrorcomponent.selection: MIRRORCOMPONENT mirrors the selected components; select at least one component")`。 |
| `r108-weld-row-delete.png/.log`（probe `probe-r108-weldrowdelete.js`，`/tmp/sw26-r94-a.ymodel`） | `WELDPROFILE ADD P1 RECT 40 60` → 焊件面板 → 行“删除 P1” → 读按钮/状态 → “取消 P1” → 再“删除 P1”→“确认删除 P1” → 读状态 | 初始按钮 `["选择","删除 P1"]`；首击后 `["选择","确认删除 P1","取消 P1"]` 且 `weldProfiles=["P1"]`（未派发）；取消后回到 `["选择","删除 P1"]`；确认后 `weldProfiles=[]`、`rowGone=true`、`error=null`。 |
| `r108-customize-drag.png/.log`（probe `probe-r108-customizedrag.js`，`/tmp/sw26-r94-a.ymodel`） | 新建自定义页签“我的工具” → 添加“直线”“矩形” → 用合成 `dragstart`→`dragover`→`drop`（同一 `dataTransfer`）把第一行拖到第二行 | `draggable=["true","true"]`；`before=["LINE","RECTANG"]`；`after=["RECTANG","LINE"]`；`transferStore=["application/x-yacr-added-command","text/plain"]`（WebKitGTK 中合成 DragEvent + 自定义 dataTransfer 生效）。 |

未能验证：
- 镜像零部件的真实装配选择/镜像副本渲染与后续配合求解（Rust 4 项测试断言 `M·source` 矩阵、
  offset、多组件、属性、撤销、拒绝；探针只验证装配体页签的面板与无选择拒绝；镜像 INSERT 的
  det=−1 显示/命中 NOT VERIFIED）。
- `DRAWSMARTDIM` 的 ARC 半径标注纸面像素（Rust 14 项覆盖文本/引线/负法向/退化/越界；未点验
  GUI 选中圆弧与看图）。
- 焊件行删除的视觉布局（DOM 探针已验证按钮状态机；窄行 3 按钮布局 NOT VERIFIED）。
- Customize 拖拽的 OS 级鼠标手势（探针为合成 DragEvent；真实指针拖拽手感/焦点 NOT VERIFIED）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；相切仅圆柱面、对称仅平面面、同心不支持
   球面；镜像零部件无“派生零件/镜像实例标记”，镜像组件配合/求解未验证。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 ELLIPSE/
   SPLINE、角度尺寸。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z。
4. 焊件：型材行内重命名/删除已做（two-step）；`WELDSYMBOL` 引线不持久化关联；EXTRUDECUT 无
   UI 参数栏；Design Table、Markup/Layout 页签未实现。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增命令名 `MIRRORCOMPONENT`；
`plugins/ai-agent` 子模块所有权镜像提交 `fdbfe9b`（以及此前本地提交 `7972997`/`b8de27e`/
`948b5d3`/`1d2056c`）**只在本地**，推送前必须先在 `yacr-ai-agent` 远端发布，否则 CI 的子模块
checkout 会失败。
