# 机械设计域 UI 复刻第 10 轮：状态栏 / 工具 / 注释比例 / 选择循环 / 参考平面文案去开发口吻（2026-12-25）

第 10 轮清理用户可见文案中的开发口吻：去掉“未接线 / 宿主 / 未建模 / 尚未实现 /
not implemented / not modelled / cad_status / 命令漏斗”等内部说法，改写成用户能懂、
同时保留真实行为与限制的表述。不改功能、键集、语言数量、TSX、Rust、命令或行为。

## 改动范围

唯一文案权威 `crates/cad-ui-core/i18n/{zh-CN,en}.json`，本轮只改以下 10 个 key：

| key | 中文新文案 | 英文新文案 |
|---|---|---|
| `status.pick_unwired` | 当前无法取点：画布位置无法对应到模型坐标 | Picking a point is unavailable: the canvas position cannot be mapped to model coordinates |
| `tool.options.unavailable` | 当前命令没有可调参数。 | The current command has no adjustable parameters. |
| `status.tool_parameter.mtext_attachment.hint` | 多行文字框与文字的附着位置：三行分别是顶部、中部、底部，每行再分左、中、右，默认左上。仅对多行文字 MTEXT 生效——单行文字 TEXT 没有附着点，固定落在插入点。不支持设置行距、分栏、背景填充与绘制方向 | Which point of its box an MTEXT hangs from: top, middle or bottom row, each left, centre or right; default top left. Applies to MTEXT only — TEXT has no attachment and stays single-line at its insertion point. Line spacing, columns, background fill and drawing direction are not supported |
| `tool.prompt.insertblock.type_name` | 输入本图中已有块的名称（没有可选的块列表） | Type the name of an existing block in this drawing (no block list is available to choose from) |
| `tool.prompt.blockdefine.type_name` | 输入新块的名称（不提供属性、动态块选项，也不能选择保留或删除原对象） | Type a name for the new block (attributes, dynamic-block options and a retain/delete choice are not available) |
| `status.tool_parameter.scale_text_factor.hint` | 有限且严格大于 0 的比例；按此比例缩放文字和多行文字的字高（以及多行文字的换行宽度）。1.0 不产生变化，不会被接受 | A finite factor strictly greater than 0; it scales the glyph height of Text and MText objects (and the MText wrap width). 1.0 makes no change and is not accepted |
| `status.annotation_scale.title` | 显示图纸 CANNOSCALE 表头的注释比例。在此选择比例会更新 CANNOSCALE；仅模型空间的注释性 TEXT/MTEXT 按比例缩放。纸空间按各布局的比例显示；不支持 ANNOALLVISIBLE 与 ANNOAUTOSCALE。SCALELISTEDIT 编辑图纸比例列表。 | Annotation scale from the drawing's CANNOSCALE header. Choosing a scale here updates CANNOSCALE; only model-space annotative TEXT/MTEXT is scaled. Paper space uses each layout's own scale; ANNOALLVISIBLE and ANNOAUTOSCALE are not supported. SCALELISTEDIT edits the drawing's scale list. |
| `status.selection_cycling.dialog_hint` | 点击某一行会像 Shift+Space 一样逐个循环候选，直到停在所选行；不能直接跳到指定候选。按 Enter 前进到下一个候选，按 Esc 关闭且不改变当前选择。 | Clicking a row cycles through candidates one step at a time, like Shift+Space, until it reaches that row; you cannot jump straight to a chosen candidate. Press Enter to step to the next candidate, or Esc to close without changing the current selection. |
| `status.tool_parameter.polyline_width.hint` | 多段线的均匀宽度，以顶点为中心（0 表示细线）；不支持逐段变宽 | Uniform width of the polyline, centred on the vertices (0 draws the hairline); per-segment taper is not supported |
| `mechanical.item.datum_plane.hint` | 创建一个平行于世界 X/Y/Z 平面、带给定偏移的命名参考平面；以 100×100 闭合矩形画在 DATUM_<name> 图层上（一步撤销）。仅作参考几何，不支持在其上建草图。 | Create a named reference plane parallel to a world X/Y/Z plane at a typed offset, drawn as a 100x100 closed rectangle on a DATUM_<name> layer (one undo step). Reference geometry only; sketching on it is not supported. |

能力边界保持诚实：

- 取点：明确“无法取点”，用画布位置无法对应到模型坐标解释，不再暴露内部接线状态。
- 工具选项：当前命令没有可调参数。
- MTEXT 附着：仅对 MTEXT 生效，TEXT 仍是固定插入点的单行文字；行距、分栏、
  背景填充与绘制方向明确不支持。
- INSERT：仍要求输入已有块名称，并明确没有可选的块列表。
- BLOCK：不提供属性、动态块选项，也不能选择保留或删除原对象。
- SCALETEXT：比例必须有限且严格大于 0；1.0 不产生变化、不会被接受。
- 注释比例：选择比例会更新 CANNOSCALE；仅模型空间注释性 TEXT/MTEXT 按比例缩放；
  纸空间按各布局的比例显示；ANNOALLVISIBLE 与 ANNOAUTOSCALE 不支持；
  SCALELISTEDIT 仍可编辑比例列表。
- 选择循环：点击一行与 Shift+Space 一样逐个循环，不能直接跳到指定候选；
  Enter 前进到下一个候选，Esc 关闭且不改变当前选择。
- 多段线宽度：均匀宽度、以顶点为中心、0 为细线；不支持逐段变宽。
- 参考平面：平行于世界 X/Y/Z 平面、带偏移、100×100 闭合矩形画在
  DATUM_<name> 图层、一步撤销；仅作参考几何，不支持在其上建草图。

## 测试更新

- `apps/desktop-ui/test/insert-block.test.ts`
  - 移除对旧文案 `not implemented` / `尚未实现` 的断言；改为断言
    中英文都写出“块列表 / block list”的缺失，且不再含开发词。
- `apps/desktop-ui/test/block-define.test.ts`
  - 移除对 `not implemented` / `尚未实现` 的断言；改为断言
    `not available` / `不提供`、并保留属性/动态块/保留或删除语义，且不含开发词。
- `apps/desktop-ui/test/text-parameters.test.ts`
  - MTEXT 附着提示由 `not implemented` / `尚未实现` 更新为
    `not supported` / `不支持`，其余 MTEXT-only、TEXT 单行、默认左上与
    行距/分栏/背景/方向断言保留。
- `apps/desktop-ui/test/tool-parameters-polyline.test.ts`
  - 英文提示由 `taper is not implemented` 更新为 `taper is not supported`，
    中文仍断言“逐段变宽”。
- `apps/desktop-ui/test/scale-text.test.ts`
  - 中文 1.0 被拒绝的断言由 `/拒绝/` 更新为 `/不会被接受/`，
    其余比例规则、字高与换行宽度断言保留。
- 新增 `apps/desktop-ui/test/ui-copy-clean-batch2.test.ts`
  - 10 个 key 在双目录都存在、非空、双语不同、不含开发词
    （未接线/宿主/未建模/尚未实现/not implemented/not modelled/cad_status/
    命令漏斗/画布→世界等）；
  - 双目录键集与占位符一致；
  - 保留真实语义词：取点/参数/MTEXT 附着范围/块列表/新块属性/注释比例模型空间范围/
    选择循环 Shift+Space/Enter/Esc/多段线均匀宽度与“不支持逐段变宽”/参考平面与
    “不支持在其上建草图”。

## 证据边界

- 按本轮指令**未运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/ui-copy-clean-batch2.test.ts test/insert-block.test.ts test/block-define.test.ts test/text-parameters.test.ts test/tool-parameters-polyline.test.ts test/scale-text.test.ts test/statusbar.test.ts test/selection-cycling-dialog.test.ts test/mechanical-copy-clean.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-architecture.py`
- 仅做静态核对：`git diff --check`、JSON 可解析（`json.load`）、双目录排序键集一致、
  10 个 key 占位符一致、对 10 个新文案做开发词正则扫描且命中数为 0。
- 未验证：真实 UI 文案渲染后的长度换行/截断、英文在窄托盘/状态栏中的布局、
  真实桌面宿主上的交互行为；本轮不改行为，因此不声称新增运行证据。
