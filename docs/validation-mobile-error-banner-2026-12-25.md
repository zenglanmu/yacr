# 移动端底部错误横幅修复（2026-12-25）

## 问题

移动端底部命令栏的错误横幅（`.mobile-commandbar__message`）此前：

- 允许 `overflow-wrap: anywhere` 换行，长错误会占多行高度；
- 只有“打开错误详情”按钮，没有关闭/取消入口；
- 与桌面状态栏的单行省略表现不一致。

## 改动

- `MobileCommandBar`：错误横幅改为 `.mobile-commandbar__errorbar` 一行；文本按钮仍打开可复制错误详情；新增真实关闭 `IconButton`（`icon="close"`，`aria-label`/`title` 来自 `error.status.dismiss`），点击调用 `shell.dismissError()`。
- `mobile-commandbar.css`：`.mobile-commandbar__message` 固定 44px 高、`white-space: nowrap`、`overflow: hidden`、`text-overflow: ellipsis`；文本由内部 `span` 省略；移除 `overflow-wrap: anywhere`。
- `ShellValue` 新增 `dismissError`；`App` 记录 `dismissedError`（当前被关闭的错误原句），只过滤展现在 chrome 的 `displayedError`，不写 `status.error`，错误清空后重置该状态；不同错误句仍会重新显示。
- i18n 新增 `error.status.dismiss`：en `Dismiss error` / zh-CN `关闭错误提示`。

## 验证

| 检查 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit)` | EXIT 0 |
| `(cd apps/desktop-ui && npm test)` | **6167 passed / 0 failed** |
| `node --test test/error-banner.test.ts test/mobile-layout.test.ts test/mobile-actions.test.ts test/mobile-layout-guards.test.ts` | 37 passed / 0 failed |
| `python3 scripts/check-i18n.py` | OK：10655 keys，两语言一致，静态引用可解析 |
| `python3 scripts/check-file-size.py` | OK：7006 code files ≤1000 行 |
| `git diff --check` | 通过 |

## 边界

- 未运行 cargo/Rust 测试或构建（本修复仅 TS/CSS/i18n，未改 Rust）。
- 未做真机/截图/像素验证；单行与关闭行为由源码契约和前端单测覆盖。
- 关闭只隐藏当前匹配的错误句；宿主 `status.error` 事实仍由宿主持有，错误变化或清空后横幅按新句子重新显示。
