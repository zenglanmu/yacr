# BIM/UI 域 R33：项目浏览器、操作提示、材质浏览器、标题栏字段面板审计加固（2026-12-30，总第 340 轮）

本轮 4 个子代理并行（`r33-projectbrowser`、`r33-instruction`、`r33-materials`、`r33-drawingfields`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 项目浏览器 | ① `views`/`sheets` 分组里的 `cad_status.layouts` 行此前不可激活 → 支持布局的行携带 `command: layoutSpaceCommand(id)`，点击/Enter 走 `shell.runCommand`（`SPACE #<id>`），`supported:false` 保持纯信息；② 文档事实统一用 `shell.documentLabel`（原 `status.documentLabel`），`buildBrowserTree` 加 `documentOpen` 覆盖；③ 节点/分组/meta 补 `title`、meta `min-width:0/ellipsis/flex:0 1 auto`、tree `overflow-x:hidden`、browser/filters/group-line/node-line `min-width:0`；④ chevron/占位 14→22px、分组名/可操作节点名 `min-height:22px`；⑤ 新增 `browserRowToggleFor` 纯函数实现 Left/Right 展开折叠与进入首子/返回父；活动行 `scrollIntoView({block:'nearest'})`；折叠/过滤使活动行消失清 `activeKey`；Escape preventDefault；切换过滤/搜索清旧 selectError。 |
| 操作提示（共享 InstructorPanel） | 实际 BIM `bim.instructor` 用共享 `InstructorPanel`（无 BimInstructor 文件）。修复：① 工具 key `trim().toLowerCase()` 规范化，步骤/hint 与 `toolStepPromptKey` 用规范化副本（不修改宿主快照）；② 补 BIM 工具图标映射 `draw.datumplane→bimReferencePlane`、`draw.revolve→bimRevolve`、`draw.sweep→bimSweep`、`draw.loft→bimLoft`；③ 窄托盘 title/hint/section/keys/media/empty/idle/link/step badge `overflow-wrap:anywhere`、步骤/导航行 flex-wrap、badge 不强制 nowrap；④ Learn more 20→24px、`touch-action:manipulation`、`:focus-visible`；导航按钮 `min-width:0/max-width:100%`；⑤ 下一步提示与无步骤 fallback `role=status`。 |
| 共享材质浏览器（BIM/concept） | ① 禁用 state 标签误导：文档已开但无选择导致 PAINT 不可用时 tile `aria-label/title` 仍说“打开图纸后才能涂刷” → `hasDocument` 传入，有文档用真实涂刷动作文案；paint-selected 按 no_document/empty/paint 三态文案（均既有键）；② 搜索清除 16→22px、搜索框 24px/输入 22px，复选框行与不透明度滑杆 `min-height:22px`；③ notice/empty/hint/invalid `overflow-wrap:anywhere`；④ 材质名称输入 `aria-invalid`（空/含引号/换行且可编辑时）+ `title`，不透明度数字框 `aria-invalid`（非有限/越界文本）；⑤ 核对真实 `cad_materials`/`shell.runCommand`/`canCommand` 通道、PAINT 共享+选择门禁、编辑/新建/复制/删除/保存/报告命令、稳定 key、CSS 作用域（concept-materials + BIM wrapper）。 |
| 标题栏与尺寸面板 | ① 草稿被无关 status 刷新清空（effect 依赖整个 sheet 对象）→ 依赖稳定 `fieldKey`（sheet id + 5 个 titleFields 内容），同内容刷新保留草稿、切表/宿主值变化才同步；② 切 sheet 清 error/notice/failedField（新增 `[sheetId]` effect）；③ 编辑失败字段时清该字段 error 与 `failedField`（aria-invalid 不残留）；④ 尺寸空坐标不再 `Number('')==0` 静默发 `DRAWDIM 0 ...` → trim 后空/非有限本地 `drawing.fields.dimension_invalid` 拒绝、不发 IPC、清旧 notice/失败标记；⑤ 成功 notice `role=status`；⑥ 窄托盘 `min-width:0`、Apply 按钮 `flex:0 0 auto; min-height:22px; nowrap`、提示 `overflow-wrap:anywhere`（mechanical/BIM 双域）；5 字段顺序/命令/旧表空串/空值清除/唯一 `cad_command` 锁定。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **462**、`ARGUMENT_COMMANDS` **425**、`EXPECTED_COMMAND_COUNT` 462）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（本轮无新命令，未推送插件）。
- 本轮无新/删 i18n 键（**11503** 不变）；所有修复复用现有键；`check-i18n.py` 通过。
- 修复：`bim-project-browser-audit` 测试正则多逗号/`key={section.key}` 位置错误（实际在 `project-browser.tsx` map 调用处）→ 修测试；`concept-domain.test` `toolStepPromptKey(tool)` 断言 → `toolStepPromptKey(canonicalTool)`；`drawing-fields-audit` effect 提取正则只捕获第 1 个 setter → 改单捕获组捕获三行 reset；boot 环境等无其它。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7750 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11503 keys** |
| `python3 scripts/check-file-size.py` | OK，**9102 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R32：cad-app **6306/3 ignored**、cad-ui-core **1858/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r33-2026-12-30/`：`01-browser.png`、`02-instructor.png` + 2 log + README；探针 `scripts/lib/linux-bim/r33-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-browser.png`：执行 `MAKEDRAWING` 后项目浏览器树显示 视图（模型空间 / Layout1 0 个视口 / Sheet1 1 个视口），节点为可操作 `.bim-dock__node-name.is-action`；点击 Layout1 行后 `activeSpace.kind=paper`；画面显示树层级/图标/计数，布局行可激活。
- `02-instructor.png`：点击 建筑 > 墙后活动工具进入直线工具（顶部操作条 直线 / 直线长度 / 直线角度 / 取消，状态栏“指定第一个点”）；展开托盘“操作提示”面板：`panelPresent=true`，文本含“直线 单击起点，再单击终点。可在测量框中输入长度和角度。工具操作 下一步 指定第一个点 按键 回车确认 · Esc 取消 演示动画不可用 上一步 下一步 了解更多…”；画面可见步骤/按键/媒体占位/上一步/下一步。
- 两份日志均 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 项目浏览器：布局行 `SPACE #<id>` 实际切换仅验证 activeSpace.kind=paper（未断言具体 layout id）；键盘 Left/Right/Space/Home/End 与 scrollIntoView 为源码/模型测试，未真实键盘；chevron/占位 14→22px 使行高约 22px 的密集度未目视；树中 Layout1 出现两次（视图/图纸）未排查是否重复表现（按现有分组）。
- 操作提示：点击“墙”后实际进入直线工具（tool 投影如既有行为，未改）；Learn more/演示动画不可用状态未做链接真机；role=status 读屏未验证；长文本 38% 滚动区未目视。
- 材质浏览器：hasDocument 文案区分/PAINT 选择门禁/Aria 为源码契约；搜索框 24px 与清除 22px 图标对齐、5 列网格 286px 实际渲染、BIM/mechanical wrapper 级联未目视；编辑/预览等既有行为未变。
- 标题栏面板：草稿保留/切表清理/空坐标拒绝为模型/源码测试；旧表 Apply 仍依赖宿主报错；5 行面板窄托盘滚动未目视；未验证所有载体的 `DRAWTITLE` 运行期拒绝呈现。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
