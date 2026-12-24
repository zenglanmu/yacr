# 机械设计域 PropertyManager 键盘确认/取消（第 10 轮，2026-12-25）

本轮为机械域特征编辑 PropertyManager 增加键盘确认/取消：焦点在编辑字段中时，Enter 与
绿色勾按钮走同一个共享 `submitFeatureEdit(t)`，Escape 与红色叉按钮走同一个共享
`cancelFeatureEdit()`。不新增命令、IPC、存储或 i18n 键，不修改 Rust、TaskPane、Copy、
HeadsUp 或 Confirmation Corner。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/property-keyboard.ts` | 新增纯函数 `propertyKeyboardAction(event, busy)`：先忽略 `defaultPrevented`、IME 组合（`isComposing === true` 或 `keyCode === 229`）与 `busy`；Escape 返回 `cancel`（编辑根内字段、按钮、容器都可取消）；Enter 仅当目标为 `INPUT` 且 `type="number"` 时返回 `submit`，按钮上的 Enter 返回 `none` 以保留按钮自身点击；其它键返回 `none`。模块不调用 `invoke`、不含命令名/存储/宿主访问。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalPropertyManager.tsx` | 编辑根 `.mechanical-property` 增加 `onKeyDown={onEditKeyDown}`；处理器从 React 事件中取 `key`、`event.nativeEvent.isComposing`、`event.keyCode`、`event.defaultPrevented`、`event.target` 与 `edit.busy` 交给纯函数。`cancel` 时 `preventDefault()` + `stopPropagation()`（避免 shell 同键 blur/取消其它状态）后调用共享 `cancelFeatureEdit()`；`submit` 时 `preventDefault()` 后 `void submitFeatureEdit(t)`。按钮/字段/错误/disabled/ARIA 逻辑保持不变，不本地改 store。 |
| `apps/desktop-ui/test/mechanical-property-manager.test.ts` | 新增纯契约测试（数字输入 Enter 提交、按钮/非数字输入/容器 Enter 不提交、Escape 各处取消、busy/IME/keyCode 229/defaultPrevented/其它键不动作）与组件源码契约测试（`onKeyDown` 在根容器、事件字段映射、调用共享 `submitFeatureEdit(t)`/`cancelFeatureEdit()`、Escape `stopPropagation`、无 `invoke`/新命令/存储、`property-keyboard.ts` 无宿主调用）；把新模块加入 ≤1000 行检查列表。既有按钮、字段、ARIA、i18n 键集与行数断言未放宽。 |
| `docs/validation-mechanical-ui-r10-pmkeys.md` | 本记录。 |

## 2. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**系统截图工具：

```text
cd apps/desktop-ui && node --test test/mechanical-property-manager.test.ts   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm test                                                   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm run build                                              NOT RUN (本轮未运行)
python3 scripts/check-file-size.py                                               NOT RUN (本轮未运行)
python3 scripts/check-i18n.py                                                    NOT RUN (本轮未运行)
```

主控可执行的最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/mechanical-property-manager.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
```

## 3. 未验证点

- 组件/纯函数/测试的实际运行结果：**NOT RUN**（由主控执行）；`tsc --noEmit` 与浏览器构建同样未运行。
- 真实宿主中的键盘行为：焦点在数字输入时 Enter 的 `cad_command` 往返、Escape 取消后
  面板/Confirmation Corner 的同步消失、IME 组合与中文输入法提交：**NOT VERIFIED**
  （仅纯函数与源码契约覆盖）。
- 焦点在按钮上按 Escape 的浏览器默认行为、以及 `stopPropagation` 对 shell 其它 Escape
  状态的实际影响：**NOT VERIFIED**（按 `ParameterControls.tsx` 的既有模式接线）。
- 视觉/像素与多载体（Windows/macOS/Android/Web）运行时：**NOT VERIFIED**。
- 本轮没有新增 i18n 键、命令、IPC、存储或文档写入；`submitFeatureEdit` 仍是唯一
  `FEATUREEDIT` 提交路径，`cancelFeatureEdit` 仍是本地重置。
