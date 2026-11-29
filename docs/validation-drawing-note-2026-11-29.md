# 工程图自由文本注释：DRAWNOTE（2026-11-29）

`DRAWNOTE x y <text>` 在活动图纸写一条纸张坐标的 TEXT 注释（3.5 mm、layer 0、`draw_order` 800）。
它是普通纸张实体：随 `.ymodel` 保存、作为一步撤销、不依赖第二个模型或关联视图。

## 1. 已接线

- **命令**：`DRAWNOTE <x> <y> <text>`，文本保留词间空格；仅活动 paper 图纸可用（`drawing.no_sheet`），
  x/y 必须有限（`drawing.note_position`），文本 trim 后非空（`drawing.note_empty`）、≤256 字节
  （`drawing.note_too_long`）、无控制字符/换行（`drawing.note_text`）。
- **实体**：`AcDbText`，`SpaceId::Paper(layout)`，layer 0，height 3.5，`draw_order` 800（BOM 表从
  1000 起，因此注释永远不被 BOM 重建删除）。
- **撤销/持久化**：实体 patch 一步撤销；作为普通图纸实体随 `.ymodel` 保存/打开（integration 测试
  覆盖两条注释）。
- **前端**：drawing 域托盘新增“注释”面板（X/Y/文字 + 添加），写 `DRAWNOTE x y <text>`；ribbon 的
  note pending 位与其 i18n 键已删除。命令词表升到 282。
- **明确未实现**：引线（leader）、背景遮罩、符号/焊接标记、注释样式与比例、注释与视图/实体的关联
  附着、多行文本与自动换行。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::note` | PASS（**3 passed**：写入/坐标/字高/一步撤销；词间空格保留与空/超长/换行/NaN 拒绝；无图纸拒绝） |
| `cargo test -p cad-app --test drawing_note --locked` | PASS（**1 passed**：两条注释保存/安装后仍在） |
| `cargo test -p cad-app --lib --locked` | PASS（**3632 passed**） |
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**，命令词表 282） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2189 passed**：DRAWNOTE 命令行、托盘槽位） |
| `cargo fmt --all -- --check` / clippy（cad-app、cad-ui-core、cad-store-zip、cad-db、cad-domain，`-D warnings`） / file-size / i18n（3942 keys） / architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（drawing 基线因新增托盘面板已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/drawing-note.png`。fixture 为 100×60 线框矩形 +
`MAKEDRAWING` + 两条注释（`(35,185) ROUGH MACHINED FINISH`、`(35,179) UNLESS OTHERWISE SPECIFIED`）：
注释以 3.5 mm 纸张文字画在图纸左上，左侧“注释”面板显示 X/Y 输入、文字输入与添加按钮。

## 3. NOT VERIFIED / 不在范围

- 只有单行自由文本；引线/箭头、背景遮罩、符号、注释样式/注释性比例、关联附着与多行换行未实现。
- 注释是普通纸张实体，不参与 BOM 计数，也不随视图缩放（纸面字号固定）。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
