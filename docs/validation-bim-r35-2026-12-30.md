# UI 域 R35：命令行、欢迎页、共享弹出层、标题栏/QAT 审计加固（2026-12-30，总第 342 轮）

本轮 4 个子代理并行（`r35-commandline`、`r35-startpanel`、`r35-popupoverlay`、`r35-titlebar`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 命令行输入 | ① 历史上下键丢草稿（固定传 `draft:''`）→ 进入历史游走保存 `shell.command` 到 `historyDraft` ref，回到草稿恢复；② 历史游标残留 → submit/choose 重置 + 当前草稿≠`history[cursor]` effect 重置；③ IME：命令模式 ArrowUp/Down/Tab 未检查 composing、composing Escape 冒泡 blur、旧 `keyCode 229` 未覆盖 → 新 `commandLineImeOwnsKey`，`commandLineNavIntent` composing 返回 null，Escape composing 时 stopPropagation 不 blur/取消；④ 补 `role=combobox`/aria-haspopup/aria-controls + listbox id；无匹配容器 `role=status`；⑤ 高亮建议 `scrollIntoView({block:'nearest'})`；⑥ 点击历史行只 `setCommand` 焦点留按钮 → `line.choose(recall)` 写草稿/重置游标/聚焦输入框；⑦ 历史面板 `role=region`；⑧ 建议选项 `tabIndex={-1}`（焦点留 combobox）；⑨ `.commandline__keyword` 20→22px、sm 图标按钮 20→22px、`.completion`/`.history-panel__entry` min-height 22px；⑩ 输入 `min-width:0`、建议行 id/label 省略不换行、badge 不压；⑪ 移动端不可用建议 title 采用 `suggestion.reasonKey` 与桌面一致并共享 listbox id。 |
| 欢迎/起始面板 | ① 最近/恢复快照 loading 只播报栏目名 → 用既有 `fileinfo.row.loading`（加载中/Loading）；② 最近文件行 key `${index}:${opaque}` 固定/取消固定或搜索过滤后 DOM 重建丢焦点 → `key={entry.opaque}`（宿主唯一身份），恢复快照仍用宿主 key；③ 恢复快照行截断无 title → 补 `title={name}`/`title={meta}`；最近文件位置 title 用 `location || displayName`；④ 恢复行 32px 图标溢出 28px 网格列 → `.start-panel .recent-files__row--recovery` 网格首列 32px；⑤ 窄窗动作按钮 label 缺省略 → `.start-panel__actions .ui-button__label` min-width 0/ellipsis + 按钮 min-width 0（≤900px min-width 140px 保留）；其余空/失败/不支持/打开拒绝/恢复过期走真实通道与 role=alert 锁定。 |
| 共享弹出层 | ① TextEditDialog/unknown kind/body-failure 缺焦点兜底 → PopupOverlay 记录 opener、卸载恢复（若仍 connected 且未聚焦）、焦点不在卡片时聚焦首个可用控件或卡片（不抢子 dialog 初始焦点）、冒泡阶段 Tab 兜底循环跳过 defaultPrevented/IME、焦点在嵌套 portal（ColorChooser/PlotStyle inspector）时不抢、错误边界 `onFailure` 焦点回 chrome；② unknown kind 且 requestedKind 空时标题/可访问名兜底 `status.toggle_unsupported`+POPUP_BLANK（无新键）；③ 遮罩不可点关闭 → `.popup-overlay` onPointerDown 仅 target===currentTarget 调 requestClose（卡片内起手拖出不误关）；④ 多路径并发关闭重复 → `closingRef` in-flight 防重，失败复位；⑤ `.popup-overlay` `overscroll-behavior: contain`；堆叠/移动 sheet/宽高/关闭按钮 label 锁定。 |
| 标题栏/QAT | ① app-mark 在 BIM/concept 是死按钮（只改 cad2d ribbon tab）→ `useRenderedDomain`，仅 cad2d 渲染真实 `<button>`（aria-pressed/File 切换），BIM/concept/mechanical 渲染 `aria-hidden` 装饰 span 并关闭 pointer/默认指针；② QAT `unavailableReasonKey` 未传 domain → 传渲染 domain，与准入同上下文；③ QAT 自定义下拉 min 220/max 320 可能超窄视口 → `min(220px, 100vw - 16px)`/`min(320px, 100vw - 16px)`；④ 工作空间名 `.titlebar__workspace` 补 min-width 0；⑤ 移除未用 Button import；TitleBar 不渲染文档标题（DocTabs 拥有，无 dirty 投影，不伪造未保存标记），Help/配置在其它 owner 锁定。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **462**、`ARGUMENT_COMMANDS` **425**、`EXPECTED_COMMAND_COUNT` 462）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11506** 不变）；所有修复复用现有键；`check-i18n.py` 通过。
- 修复：`command-log.test.ts` 旧 `!source.includes('tabIndex')` 被选项 `tabIndex={-1}` 命中 → 精准检查 log 列表无 tabIndex 且全文件 tabIndex 仅允许 -1；`titlebar-audit` per-entry 门控正则误命中 viewer `qat.filter(item=>item.id==='OPEN')` → 排除 viewer 过滤行后断言。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7788 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11506 keys** |
| `python3 scripts/check-file-size.py` | OK，**9110 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R34：cad-app **6311/3 ignored**、cad-ui-core **1858/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r35-2026-12-30/`：`01-commandline.png` + log + README；探针 `scripts/lib/linux-bim/r35-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-commandline.png`：在 BIM 域命令行输入 `lin` 后：输入框 `role="combobox"`、`aria-expanded="true"`、`aria-controls="command-suggestions"`、`aria-activedescendant="completion-LINE"`；建议列表 `role=listbox`，选项含 LINE 直线 / LINETYPE 线型 / LINKIFC / LINKREVIT / LINKREVITMODEL / BREAKLINE 等；按 ArrowDown 后 `aria-activedescendant` 变为 `completion-LINETYPE`，建议区高亮移动。
- 备注：尝试无文档启动截欢迎页（`capture-full.sh --no-build` 不带 `--dwg`）时脚本仍以 `synthetic-four-lines.dwg`/cad2d 打开（未进入 StartPanel），该次误截图已从证据目录移除；StartPanel 本轮无运行截图，仅源码/模型 audit 测试。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 命令行：历史草稿/游标/IME/ARIA/滚动/22px 为模型/源码测试；真实中文/日文 IME 组合输入、WebView scrollIntoView、屏幕阅读器 combobox 播报、移动端 44px 行未验证；只做了建议列表截图。
- 欢迎页：loading 朗读/稳定 key/title/32px 轨道/窄窗按钮省略仅源码契约，无运行截图（无文档抓图尝试失败，已移除误图）；真实最近/恢复快照运行链路未重跑；窄窗/1920/主题视觉未目视。
- 弹出层：焦点兜底/遮罩 pointerdown/关闭防重/嵌套 portal 不抢焦点/标题兜底仅源码契约；真实键盘/嵌套 ColorChooser/PlotStyle inspector/移动端 sheet 未做 DOM/截图；共享层无 busy（各 dialog 自管忙保护）；未知 kind 标题复用 status 文案。
- 标题栏/QAT：BIM/concept app-mark 改为装饰性 span（不再打开 Backstage；若希望可打开需提升共享状态，本轮未做）；viewer 仅 OPEN；域名拒绝原因/窄视口钳制/长名省略仅源码契约；TitleBar 无文档标题/未保存标记（DocTabs 拥有、无 dirty 投影）；窄窗/读屏/极窄下拉 flip 未目视。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
