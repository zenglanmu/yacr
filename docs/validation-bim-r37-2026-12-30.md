# UI 域 R37：功能区、视图立方、导航栏、共享右键菜单审计加固（2026-12-30，总第 344 轮）

本轮 4 个子代理并行（`r37-ribbon`、`r37-viewcube`、`r37-navigation`、`r37-contextmenu`），主控合并、验收测试、截图、提交推送；本轮无新命令/新表/新 i18n 键（无需 registry）。用户可见文案不出现产品名/开发说明。

## 1. 本轮审计发现与修复

| 范围 | 真实缺陷与最小修复 |
|---|---|
| 功能区（Ribbon/DomainRibbonBand） | ① 页签 `role=tab` 条无方向键/Home/End/roving tabIndex → 新增纯函数 `ribbonTabStep`，两个页签条支持方向键环绕、Home/End（忽略修饰键组合），焦点跟随选中；DomainRibbonBand 通过目标按钮 `.click()` 激活，保留 BIM File 页签 backstage capture 单一路径；② `Ribbon.tsx` aria-selected/is-active 原用 `shell.ribbonTab` 与解析回退页签不一致 → 改用解析后的 `tab.id`，页签加 title；③ 面板标题 span 加 title、子分组 `role=group`+title；④ BIM 作用域触控：面板 launcher 16→22×22（right -2）、小按钮行 20→22px（3×22+2 gap 在 75px body 内）、变体 caret 22px 命中区（::before inset，不增列宽）、页签 20px 视觉+2px 空气线命中区=22、变体菜单项 min-height 22；未改 fit 宽度断言。 |
| 视图立方 | ① 菜单忽略 `onDismiss.restoreFocus`/运行菜单项后焦点落 body → 记 `triggerRef`，键盘打开/运行/Escape/Tab 关闭后回焦触发控件；② 仅 onContextMenu、键盘菜单锚点 (0,0) → 新纯函数 `viewCubeMenuKey`（ContextMenu/Shift+F10，忽略修饰键/IME）与 `viewCubeMenuAnchor`，ViewCube 两种状态根节点接 onKeyDown，锚定 ViewCube 边界盒；③ 隐藏后旧 anchor 遗留 → `useViewCubeContextMenu(visible)` 不可见清空 anchor/trigger；④ 长标签可能画面外 → 绘制前按面 `face.polygon` clip（保留字号收缩）；⑤ `.viewcube__unavailable` 继承 pointer-events none 导致 title/右键不可达 → pointer-events auto + `.viewcube:focus-within .viewcube__unavailable` 焦点轮廓；六面/Home/菜单/拖拽真实通道/禁用项/触控保持。 |
| 导航栏/导航坞 | ① **运行时缺陷**：`NavRail` 条件调用 hooks（`useSidebarContributions`/`useActiveSidebarId` 在 `if (!open) return null` 之后，紧凑布局展开时 hooks 数量变化会崩溃）→ 全部 hooks 移到 early return 前（含 `useRenderedDomain`）；② ORBIT 恒禁用但 title 用通用 unsupported → 改用共享 `unavailableReasonKey(id,{status,pending,domain})` + `t(reason,{command})`，`view.orbit.gesture`/busy/无文档真实原因，aria-label 保持短名；③ 垂直 `role=toolbar` 补 aria-orientation=vertical；新增 Up/Down/Home/End 焦点移动（跳 disabled，preventDefault+stopPropagation 防 Home 触发全局 FIT）；折叠按钮 aria-controls={open?'navrail':undefined}、NavRail id=navrail，折叠焦点留 toggle；④ `.navrail__button.navrail__button:disabled` 覆盖禁用色顺序；⑤ 清注释 CJK；真实命令 FIT/ZOOMIN/ZOOMOUT/PAN/ORBIT/NAVBAR 与面板 action 锁定。 |
| 共享右键菜单 | ① 替换同一已挂载菜单/启用状态变化后 activeIndex 过期 → `id:enabled` 签名重置活跃项（等价模型重渲染不清）；② Ctrl/Alt/Meta 组合键不关闭 → 修饰键组合关闭并还焦点但不 preventDefault/stopPropagation（快捷键仍到达）；单独修饰键不关闭；③ header 弹层（Quick Configurations/Quick Mates）键盘被父菜单 capture 抢占 → 焦点在 `[data-context-menu-child]` 时跳过处理；④ 滚动长菜单高亮跑出折叠区 → 活跃项 `scrollIntoView({block:'nearest'})`；⑤ leading 变化纳入 placement 重测；⑥ `.context-menu` min/max-width `min(…,100vw-16px)`、菜单项 flex:none+min-height 22（移动 44）、`.context-menu__command` shrink/ellipsis/45% 上限+title、分隔线/header flex:none；⑦ `menuItems` 容错 null section（`section?.items`）。 |

## 2. 计数与一致性

- 本轮无新命令（`CommandId` 保持 **463**、`ARGUMENT_COMMANDS` **426**、`EXPECTED_COMMAND_COUNT` 463）；无新表（`.ymodel` minor 保持 **114**）；`pendingTools` 为空；插件镜像无变更（未推送插件）。
- 本轮无新/删 i18n 键（**11511** 不变）；修复复用现有键；`check-i18n.py` 通过。
- 修复：bim-ribbon-audit/domain-ribbon-placement/qat-location "one tab template" 计数把方向键处理器的 `querySelectorAll('[role="tab"]')` 选择器字符串误当模板 → 正则排除 `]` 结尾的选择器（`/role="tab"(?!\])/g`）；viewcube audit 把菜单项 id `viewcube.view.top` 误当 catalog key → 移除 id、保留组件实际引用键的双语存在断言。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | **7851 passed / 0 failed**；`npm run typecheck` PASS |
| `python3 scripts/check-i18n.py` | OK，**11511 keys** |
| `python3 scripts/check-file-size.py` | OK，**9121 files / limit 1000** |
| `python3 scripts/check-command-docs.py` / `check-architecture.py` | PASS（0 mismatches / 42 packages） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| Rust tests | 本轮无 Rust 源码改动，未重跑；沿用 R36：cad-app **6319/3 ignored**、cad-ui-core **1863/1 ignored**、cad-db **710**、cad-host **750** |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r37-2026-12-30/`：`01-viewcube-menu.png` + log + README；探针 `scripts/lib/linux-bim/r37-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-viewcube-menu.png`：在 BIM 域对 `.viewcube`（矩形 x1722 y217 128×128）派发 contextmenu；`.context-menu` 出现（`menuRole=menu`），菜单项 10 项：主页（等轴测）/俯视/仰视/前视/后视/左视/右视/等轴测/二维 / 三维/投影；画面中菜单在 ViewCube 右下方显示、带分隔线与图标、未溢出窗口。
- 日志 `cad command rejected=0`、`done:true`。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 功能区：页签方向键/Home/End/roving/aria-selected、22px 命中区为源码/模型测试；未真实键盘/触控；页签 20px 视觉+空气线 22px、小行 22px 在 75px body、launcher 22px 上探 3px 未目视；BIM fit 宽度沿用旧断言未改。
- 视图立方：键盘打开/焦点恢复/不可用框可交互/长标签裁剪为源码契约；真实 WebView ContextMenu/Shift+F10 事件、字型裁剪可读性、fallback 可点会拦截圆内绘图点击、320px/横屏/主题焦点轮廓未目视；菜单打开实证为鼠标 contextmenu（`menuFocused=false` 未用键盘路径）。
- 导航栏：hooks 顺序修复/方向键/aria-orientation/aria-controls/ORBIT 禁用原因仅源码契约；真实 React 运行时展开不崩溃未运行验证；`SteeringWheels`/`ShowMotion` 无实现（按现有真实 FIT/ZOOMIN/ZOOMOUT/PAN/ORBIT/NAVBAR，不伪造）；窄窗口/高 DPI/浅色主题视觉未目视。
- 右键菜单：组合键关闭/子弹层/焦点/定位/滚动/22px 仅源码与纯模型测试；IME/真实键盘/触控/窄视口 flip-clamp 未预览；未改菜单项内容/命令语义。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
