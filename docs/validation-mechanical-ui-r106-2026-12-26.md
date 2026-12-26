# 机械设计域 UI / 能力复刻第 106 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **`HOLE FACE ... [CBORE …|CSINK …]`** 平面面法向孔支持沉头/锥形沉头（`7baa07a0d`）。
2. **焊件型材库状态读取 + 面板列表**（`cad_status.weldProfiles`、列表/选择预填）
   （`3129acaed`）。
3. **`EXPLODEASSEMBLY <dx> <dy> <dz>` 方向形式**（`ea46e3fc6`）。
4. **内置页签追加命令上移/下移重排**（`bc4d8548d`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7baa07a0d` | **HOLE FACE + CBORE/CSINK**（lane `holefacefeat`）：语法 `HOLE FACE <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]`（3/6 token；FACE/POINT 同解析；删除 `hole.face_feature` 拒绝；双选项互斥 `hole.counterbore_csink`）；新 `crates/cad-app/src/app_hole/face_cutters.rs`（共享 CBORE/CSINK 校验 + 本地帧刀具与 T 变换）；`app_hole.rs` 面形式本地 +Z 帧造刀具后经 `T=translation(centroid)·R(-Z→inward)` 映射并逐个 `Boolean Subtract`：无附加 3 次 execute_solid（Extrude/Transform/Subtract 不变）、CBORE 6 次（cbore Extrude→Transform→Subtract→main Extrude→Transform→Subtract）、CSINK 6 次（本地 `Primitive(Cone)`→Transform→Subtract→main Extrude→Transform→Subtract）；校验/modeler/busy 全在首次 execute 前、失败零写入、尾部一次提交（一事务/一步撤销）；显式/POINT 路径行为与诊断逐字不变；`hole_grammar.rs`/`hole_argument.rs` 同步；i18n `hole.hint`/`hole.face_hint` 更新（去“不支持 CBORE/CSINK”）；前端 `hole.ts` FACE 模式追加/校验 CBORE/CSINK（签名不变）、`HolePanel.tsx` 面模式不禁用/不丢弃 CBORE/CSINK、`argument-commands.ts` FACE/POINT 合并 3/6 token 解析（993 行）；测试 `crates/cad-app/src/tests/drawing/hole_face_features.rs`（7：顶/侧/斜面 FACE+CBORE、FACE+CSINK、THROUGH 3-call、THROUGH+CBORE/CSINK 不受体高限制、CBORE/CSINK 拒绝、双选项、kernel 失败/Viewer 零写入）、`hole_face.rs` fake 扩 `Primitive(Cone)` 捕获（17）、`hole_arguments.rs` 9、`mechanical-hole.test.ts`。 |
| `3129acaed` | **焊件型材库读取 + 列表**（lane `weldprofilelist`）：新 `crates/cad-ui-core/src/session/status/weld_profile_status.rs`（`CadWeldProfileStatus { name, kind: "rect"\|"tube", width, height, wall: Option<f64> }`，camelCase，wall 仅 tube 序列化）；`CadStatus.weld_profiles`（`skip_serializing_if = Vec::is_empty` → wire `weldProfiles`，空时省略；`cad_status.rs` 999 行）；`assemble_status.rs`/`status_unsupported.rs`/`shell/tests.rs` 补字段；`session/snapshot.rs` 仅 `has_document` 时按插入顺序投影 `controller.session.weld_profiles`；新测试 `crates/cad-ui-core/src/session/tests/tests_weld_profiles.rs`（3：ADD RECT/TUBE 后 kind/dims/wall + camelCase；RENAME/DELETE 跟随；无文档空并省略键）；前端 `CadWeldProfileStatus`（`cad-status-types.ts`）、`CadStatus.weldProfiles?` + `weldProfilesOf`（`cad-status-shape.ts` 998 行）、新 `cad-status-parse-weld-profile.ts`（`isWeldProfile`/`isWeldProfiles`：tube 必须方形且正 wall；坏条目 `CAD_STATUS_INVALID`）接入 `cad-status-parse.ts`；`weldment.ts` `weldProfileSummary(profile, t)`；`WeldmentPanel.tsx` 型材库区用 `weldProfilesOf(shell.status)`：有文档时有型材则列 `<ul>` 行（名称 + 摘要 + “选择”按钮；`selectProfile` 只预填重命名“当前名称”与删除输入并清 error，不派发）、空态文案 `weldment.panel.profile.empty`、无文档不渲染列表且 fieldset 仍禁用；单 `invoke('cad_command')` + 宿主拒绝原文 `role=alert`；CSS 4 条机械作用域规则；i18n 6 对键 + `.profile.hint` 更新；测试 `mechanical-weldment-panel.test.ts`（parser 合法/缺省/坏类型、summary 双语、列表/空态/选中预填无 invoke、单 invoke、i18n）。无 schema/minor。 |
| `ea46e3fc6` | **EXPLODEASSEMBLY 方向形式**（lane `explodedir`）：新 `crates/cad-app/src/command_payload/payload_extra/explode.rs`（`ExplodeInput { dx, dy, dz }`）+ `CommandPayload::Explode(ExplodeInput)` 变体（`command_payload.rs` 保持 1000，压缩别处注释；`lib.rs` 根导出）；`app_explode.rs`：`Explode(input)` → `dx/dy/dz` 有限且非零否则 `explode.direction_invalid: the explode direction must be finite and non-zero`，每个选中顶层模型空间 INSERT 变换左乘 `Transform3::translation(delta)`（`T(delta)·old`）、不读/不校验 `ExplodeDistance`，选择校验/去重/错误码共用，一事务/一步撤销；`CommandPayload::None` 径向流程逐字不变；其它 payload → `explode.invalid_payload: EXPLODEASSEMBLY takes no payload or a direction (dx dy dz)`。cad-ui-core 语法 `EXPLODEASSEMBLY`（3 有限数字；`explode.argument`；缺参/多参/非数字/非有限拒绝；零向量到宿主）注册 `assembly_arguments.rs`/`commands.rs`/`argument_table.rs`/`point_style/argument_command.rs` 与 golden 列表；前端 `argument-assembly-grammar.ts` `ASSEMBLY_ARGUMENT_COMMANDS.EXPLODEASSEMBLY`（三有限数字；零向量到宿主），三个 `ARGUMENT_COMMANDS` 键序快照同步；i18n `mechanical.item.explode.hint` 两目录补充方向形式（无新键）；测试 `crates/cad-app/src/tests/drawing/explode_assembly.rs`（7：2 旧径向 + 5 新方向/拒绝）、`assembly_arguments.rs`（8）、`assembly-domain.test.ts` 等。无新 CommandId/名称/schema/minor。 |
| `bc4d8548d` | **内置页签追加命令重排**（lane `builtinreorder`，仅前端）：`custom-tabs.ts`（581 行）抽共用 `movedCommand`，`moveCommandInCustomTab` 复用；新增 `BuiltInTabCommandDirection`、`canMoveBuiltInCommand(state, tabId, index, direction)`、`moveBuiltInCommandInTab(state, tabId, from, to)`（拒绝未知/自定义/空 tabId、无 additions、空列表、非整数/越界、`from===to` → null 且输入不变；冻结新 state，仅改目标 tab additions 顺序；未知 token 可重排）；`CommandManagerCustomizeDialog.tsx`（988 行）内置追加目标 `.cm-customize__builtin-additions` 每行上移/下移按钮（复用 `cm-customize__move cm-customize__reorder`、`ribbon.customize_move_up/down` aria-label、首末禁用、handler `moveBuiltInTabCommand` → `moveBuiltInCommandInTab` → `setCustomTabs(next)` + `setAddErrorKey(null)`、目标不变）；自定义列表不变；i18n/CSS 复用；测试 `builtin-tab-additions.test.ts`（751 行：模型 + 对话框源码断言 + `withBuiltInAdditions` 顺序随 additions 变化）。 |
| `a96c06f22` | 主控修复：`explode_assembly.rs` 的 `app.history[&DocumentId(1)]` 改 `history.get(...).map(...).unwrap_or(0)`（4 处，空白 fixture 无历史条目）；clippy `clone_on_copy`（`first.clone()/second.clone()`、`spec.clone()` 去掉）；`mechanical-weldment-panel.test.ts` 的 tube 摘要期望 `40×40×3` → `40×40×4`（wall=4 的测试数据）；`cargo fmt`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r106-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r106-holefacefeat.md`、
`docs/validation-mechanical-ui-r106-weldprofilelist.md`、
`docs/validation-mechanical-ui-r106-explodedir.md`、
`docs/validation-mechanical-ui-r106-builtinreorder.md`。

## 2. 本轮用户可见变化

- Hole 面板的“使用选中的面法向”模式现在可用沉头孔（CBORE）/锥形沉头（CSINK）：选中平面面后
  `HOLE FACE <直径> <深度|THROUGH> [CBORE …|CSINK …]` 沿面法向在面形心处切出沉头/锥沉孔。
- 焊件面板的“型材库”区从文档状态列出已有型材（名称、类型与截面尺寸），点“选择”预填重命名/删除
  输入框；无型材时显示空态提示。
- 装配体爆炸可选择方向：`EXPLODEASSEMBLY <dx> <dy> <dz>` 按给定向量平移选中的顶层插入；
  不输入方向时保持原径向爆炸。
- Customize 的内置页签“已添加的命令”列表可上移/下移（首末按钮禁用），页签上的“自定义命令”
  panel 按钮顺序随之改变。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo check -p cad-ui-core -p cad-desktop-shell -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4738 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1470 passed / 0 failed / 1 ignored
cargo test -p cad-app --lib explode_assembly --locked             PASS 7 passed
cargo test -p cad-app --lib hole --locked                         PASS 89 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 17 passed
cargo test -p cad-ui-core hole_arguments --locked                 PASS 9 passed
cargo test -p cad-ui-core weld_profiles --locked                  PASS 3 passed
cargo test -p cad-ui-core shell::tests --locked                   PASS 15 passed
cargo test -p cad-ui-core explode_assembly --locked               PASS 1 passed
cargo test -p cad-ui-core assembly_arguments --locked            PASS 8 passed
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked PASS 1 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6412 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10918 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7137 files, limit 1000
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
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r106-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r106-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r106-hole-face-feat.png/.log`（probe `probe-r106-holefacefeat.js`，`/tmp/sw26-r94-a.ymodel`） | 点“孔” → 勾选“使用选中的面法向” → 读沉头/锥沉复选框禁用状态 → 勾选 CBORE → 发 `HOLE FACE 4 5 CBORE 8 2`（未选面） | `faceBox=true`；勾选面法向后 `cboreDisabled=false`、`csinkDisabled=false`、`cboreChecked=true`；状态栏 `InvalidInput("hole.face_selection: HOLE FACE needs exactly one selected planar face of one exact solid body in model space of this document …")`。 |
| `r106-weld-profiles.png/.log`（probe `probe-r106-weldprofile.js`，`/tmp/sw26-r94-a.ymodel`） | 发 `WELDPROFILE ADD P1 RECT 40 60`、`WELDPROFILE ADD T1 TUBE 50 3` → 读 `cad_status.weldProfiles` → 点“焊件” → 读列表行 → 点首行“选择” → 读重命名/删除输入预填 | `addErrors=[]`；`weldProfiles=["P1:rect:40x60:-","T1:tube:50x50:3"]`；`listRows=["P1矩形（RECT） 40×60选择","T1方管（TUBE） 50×50×3选择"]`；`selectButton=true`；`prefill={renameFrom:"P1",deleteName:"P1"}`。 |
| `r106-builtin-reorder.png/.log`（probe `probe-r106-builtinreorder.js`，`/tmp/sw26-r94-a.ymodel`） | 右键页签 → 自定义 → 命令页目标选“草图” → 添加“圆角边”“旋转凸台/基体” → 读行顺序 → 点“下移 圆角边” → 读顺序 → 关闭 → 点“草图”页签 | `addedFillet=true`、`addedRevolve=true`、`before=["FILLETEDGE","REVOLVE"]`、`downButton=true`、`after=["REVOLVE","FILLETEDGE"]`；草图页 `panelTitles=["绘制","修改","关系","自定义命令"]`、`tailButtons=["穿透","旋转凸台/基体","圆角边"]`。 |

未能验证：
- `HOLE FACE` + CBORE/CSINK 的真实 kernel 切割结果（fake modeler 断言 Extrude/Cone/Transform 矩阵/
  两次 Subtract 顺序；真实 solidcore 上 `Transform` 旋转约定与多次布尔精度/朝向 NOT VERIFIED）；
  GUI 中选中平面面后切沉头孔未点验。
- 焊件型材的本地持久化重开后的列表（status 快照测试覆盖 ADD/RENAME/DELETE；探针在同一会话内
  读到真实列表，未重启）；行内“选择”只预填，未点验重命名/删除派发。
- `EXPLODEASSEMBLY` 方向形式的真实 GUI 输入/命令行走插入与位移（Rust 7 项测试用 fixture 变换
  断言 `T(delta)·old`、拒绝与撤销；未在 UI 命令行键入演练）。
- 内置追加重排后的 localStorage 刷新回读（store 模型测试覆盖；探针未重启）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；相切仅圆柱面、对称仅平面面、同心不支持
   球面。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；无草图右键“改为构造线”；SWEEP
   构造线+显式轮廓+开放链同选仍 `sweep.ambiguous`。
3. 孔：`HOLE FACE` 只支持平面面，形心为边界取样平均（可能不在面内）、不校验孔在体内；无线程/
   标准孔规格；`HOLE POINT` 忽略点 z；修订表 4 列宽固定。
4. 焊件：型材列表无行内重命名/删除（只预填）；`WELDSYMBOL` 引线不持久化关联；自定义页签
   命令重排无拖拽；内置追加/自定义命令管理的拖拽排序未做。
5. Design Table、Markup/Layout 页签未实现；真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍
   NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`HOLE`/`EXPLODEASSEMBLY`
沿用；焊件型材列表/内置追加重排为前端/状态读取）。`plugins/ai-agent` 子模块所有权镜像无需
再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/`1d2056c` 仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
