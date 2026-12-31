# BIM/UI 域 R38：项目信息同步标题栏、命名视图/视口替代/快速选择对话框审计（2026-12-30，总第 345 轮）

本轮 3 个子代理 + 1 个后端代理（`r38-projectsync`、`r38-namedviews`、`r38-viewportoverrides`、`r38-quickselect`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮新增/改进

| 范围 | 行为摘要 |
|---|---|
| 项目信息同步标题栏 | `PROJECTINFO SET|CLEAR <field> <value>` 成功后，除更新 `project_info` 外，遍历所有 sheet 把对应标题字段 TEXT 改为新值/默认：name→Project、number→ProjectNumber、client→Client、issue_date→IssueDate、author→Author；value 沿用 PROJECTINFO 现有规范化；CLEAR 对应字段恢复 `DrawingTitleField::default_text(scale)`（PROJECT/PROJECT NO./CLIENT/ISSUE DATE/AUTHOR）；缺失锚点旧表跳过不补写；其它字段/文本不动；`address/status` 不涉标题栏维持原路径。事务语义（裁决 B）：项目信息表写入保持既有 1 revision/无 undo；标题同步为一次实体事务（全部 sheet 同批）→ 有文本变化时再 +1 revision、记录 1 个 `DrawingUndoRecord`；无 sheet/无锚点/标题已一致时不产生空实体事务；表值不变但标题被 DRAWTITLE 改过时仅跑标题事务（`projectinfo.updated` 消息含 synced N title block field(s)）；诊断 code 保持 `projectinfo.updated/cleared`；`outcome.changes` 合并表+paper scope，`objects` 为被改写标题实体 id；实体数不变。 |
| 命名视图对话框 | ① 主对话框与嵌套 New View 命令执行中（busy）Escape/遮罩/关闭/OK/Cancel 原可关闭 → 统一 `requestClose` busy 阻止（Escape 仍 preventDefault/stopPropagation 防泄漏），按钮补 `named_views.pending.busy` title 与 aria-busy；② loading 原被当“未打开图形” → 区分 loading 用既有 `field.loading`，`namedViewActionDisabledReason` 增 loading；③ 主管理器与 New View 共用同一 `useNamedViewActionController`，保存成功后管理器显示 `named_views.notice.saved`；打开 New View 前清旧 outcome；④ 嵌套打开时主对话框 aria-hidden；名称输入 aria-describedby/id（name note/name error）；OK disabled title 统一 `okDisabledReason`；⑤ 长名称 title/表格固定布局/overflow-wrap/确认区 wrap/tabs 横向滚动/notice 样式；⑥ 头部/New/操作列/确认/页脚按钮/tab/radio ≥22px；⑦ 真实 host 只有 VIEW SAVE/RESTORE/LIST/DELETE，无 RENAME 不伪造。 |
| 视口图层替代对话框 | 真实组件是 `VPLAYER REMOVEOVERRIDES [<index>]|ALL` 的确认对话框（非图层属性编辑器；宿主仅建模 layer_overrides 冻结映射，颜色/线型/线宽/可见性/打印未建模且不伪造 payload）。修复：① 头部关闭 18→22px；② busy 时 Escape/遮罩/关闭/取消统一 `handleClose` 守卫，Close/Cancel disabled，Escape/遮罩拦截；③ 静态重复 id 改 useId；dialog aria-describedby 关联范围说明+视口计数；根与两个删除按钮 aria-busy；删除按钮 title 精确命令 + aria-describedby；长图层名消息 title；④ footer flex-wrap/min-width 0、正文 flex/overflow auto/overscroll contain、消息/范围 overflow-wrap anywhere、按钮 max-width 100%、禁用样式；无新键/无虚构属性 payload。 |
| 快速选择对话框 | ① 值含括号会被宿主 `split_tokens` 拆词（前端未拆）→ `quick-select.ts` 值含空白或 `(`/`)` 时双引号包裹（内嵌双引号仍拒，trim 语义不变）；② busy 时 Escape/backdrop/关闭按钮可关闭 → 统一 `requestClose` busy 阻止，关闭/取消 disabled+busy title，成功仍 onClose；③ 接入 `useConfirmDialogFocus`（dialogRef 范围/valueRef 初始焦点/回 opener），提交时禁用控件、dialog 根 tabIndex -1 承接焦点；④ aria-describedby=quick-select-hint、aria-busy、dialog tabIndex -1；禁用对象类型下拉 title；⑤ 预览命令单行省略+title、属性选项 span+title、行标签省略；⑥ 选项/单选复选行/输入/图标按钮 ≥22px（coarse 40px）；卡片/表单/body flex 1 1 auto/min-height 0/纵向滚动、footer 换行、≤380px 单列；无新键。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；复用现有键；`check-i18n.py` 通过。
- 修复：viewportoverrides audit 把 `use-layer-vp-actions.ts` 注释中的 `cad_status` 误判为 I/O/写入 → 测试改 stripComments，并允许 hook 读取 `shell.status` 投影（纯函数 `layerVpContextFrom`），仍禁用写入/镜像；projectsync 按主控裁决 B（标题同步独立实体事务，项目信息沿用既有不可撤销表写入）实现并写实测试。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6330 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1863 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **710 passed** |
| `cargo test -p cad-store-zip --locked` | 集成 6/4 等通过（lib 49，未改 store） |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7882 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11511 keys** |
| `check-file-size.py` | OK，**9127 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r38-2026-12-30/`：`01-project-sync.png` + log + README；探针 `scripts/lib/linux-bim/r38-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-project-sync.png`：`PROJECTINFO SET name Pump Station 2/number PS-2026-001/client Acme Engineering/issue_date 2026-12-30/author Jane Q. Public` + `MAKEDRAWING` 后标题栏 8 字段为 .../PS-2026-001/Acme Engineering/...（before）；再执行 `PROJECTINFO SET number PS-2027-009`、`PROJECTINFO SET client Harbor Works` 后 `titleFields` 变为 `PS-2027-009`/`Harbor Works`，其余 Project/Author/IssueDate 不变；打开管理>标题栏与尺寸面板 8 输入值同步为 `YACR DRAWING`/`SHEET 2/2`/`SCALE 1:0.01`/`Pump Station 2`/`Jane Q. Public`/`PS-2027-009`/`Harbor Works`/`2026-12-30`；图纸右下标题栏显示 `PS-2027-009` 与 `Harbor Works`。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 项目信息同步：仅 SET/CLEAR 到 5 个标题字段（address/status 不改标题）；项目信息表写入沿用既有不可撤销语义（UNDO 仅恢复标题文本、项目信息保持新值，REDO 再同步）；CLEAR 对未设置字段保持原 no-op 不重置标题；旧表缺锚点不补写；长值可能超单元格未截断；仅验证 8 字段标题栏；多格式 A3/A2/ANSI 自动同步仅测试覆盖锚点/迁移。
- 命名视图：loading/busy/焦点陷阱/嵌套 aria-hidden/保存 notice 为源码契约；无真实渲染/读屏；触控提升可能轻微改高度；真实视图保存/恢复/删除运行链路未重跑。
- 视口图层替代：仅移除替代确认对话框；颜色/线型/线宽/可见性/打印逐视口替代未建模（不伪造）；窄窗换行/22px 未目视。
- 快速选择：括号引号修复为纯模型测试；焦点陷阱/busy/窄窗/40px coarse 未真实渲染；无匹配/结果状态仍由宿主/命令准入权威（不伪造）。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
