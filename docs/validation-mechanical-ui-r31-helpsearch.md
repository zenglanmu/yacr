# 机械设计域 UI 第 31 轮 Help Center 提示文本搜索验证（2026-12-25）

本轮落地：机械 Help Center 搜索同时匹配真实显示的提示（hint）文本，而不仅是
label、命令/动作 token 与 row id。

## 改动

- `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts`：
  `mechanicalHelpEntryMatches` 在既有本地化 label 与静态 `entry.search`
  命中之外，通过既有的 `mechanicalHelpHintText(localize, entry)` 读取当前
  catalog 的 hint 文本；只有 `hintKey` 非 null 且 catalog 真正携带该 key
  （localizer 返回值不等于 key）时，才对 hint 文本做 lower-case `includes`。
  缺失的 hintKey 保持隐藏，不匹配原 key 字符串；没有硬编码提示文本、没有新增
  或伪造 catalog key。`entry.search`（id / labelKey / dispatch token）、
  `filterMechanicalHelpEntries` 的类别与搜索语义、条目数量/去重/首项均未改变。
- `apps/desktop-ui/src/domains/mechanical/MechanicalHelpCenter.tsx`：未改。
  搜索输入仍把 `query` 与实时 `t` 交给
  `filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category, query, t)`，
  空状态与结果列表随过滤结果更新；行内 hint 仍由 `mechanicalHelpHintText(t, entry)`
  渲染。F1 打开、类别按钮、Run、Escape、焦点/恢复、hint 显示逻辑不变；无新
  命令、IPC、存储或 i18n key。
- `apps/desktop-ui/test/mechanical-help-search-hints.test.ts`（新增）：用真实
  catalog 文本验证：
  - 英文 `MEASUREGEOM` 的显示 hint（`DISTANCE / ANGLE / AREA / POLYLINE`）
    在 label/id/token 都不含该短语时仍命中，且全量过滤只命中该行；
  - 中文 `XLINE` 的显示 hint（“两点定义一段沿构造线的有限线段……”）同样命中，
    全量过滤只命中该行；
  - 缺失 hintKey（`LINE` 的 `draw.kind.line.hint`）不显示、不匹配原 key，
    identity localizer 也不产生匹配；`hintKey: null` 的行不命中 hint 文本；
  - hint 搜索与类别过滤组合（evaluate 命中 `MEASUREGEOM`、sketch 命中 `XLINE`，
    其它类别清空）；label、命令 token、row id、中文 label、空白查询的既有行为
    保持；
  - 源码守卫：匹配器读取实时 catalog、不硬编码 hint 文本或 key；对话框仍用同一
    hint helper 与共享过滤函数，未引入 IPC/存储调用。
  - 既有断言未放宽；原测试文件（已接近 1000 行上限）未追加内容，新套件单独放置。

## 验证

本轮按任务约束**未运行任何测试/构建命令**（全部 NOT RUN），等待主控统一执行。
最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/mechanical-help-search-hints.test.ts test/mechanical-help-center.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 未验证点

- 以上测试与 `npm test`（含 `tsc --noEmit`）、`check-file-size.py` 本轮均未运行；
  需主控确认新测试通过且既有 152 行/41 条可见 hint 断言不变。
- 未做浏览器/真实宿主运行验证：搜索框输入 hint 文本后的实时结果更新、类别切换、
  Run/Escape/焦点行为只依据既有组件测试与源码未改变来推断，运行时 NOT VERIFIED。
- 未使用系统截图工具，无新截图证据；未改 Rust 宿主、TaskPaneDefault、Corner 或
  i18n 目录。
