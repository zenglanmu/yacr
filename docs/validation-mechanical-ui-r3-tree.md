# 机械设计域 UI 复刻第 3 轮：左侧管理器（2026-12-25）

本轮只改机械域左侧管理器：

1. 设计树根节点显示真实文档 basename（与选择面包屑同一 `documentBasename`），完整路径
   放在根行 `title` 供悬停查看。文档身份、`labelRef`、特征读取、选择和命令派发不变。
2. 管理器右侧新增真实可交互分隔条：拖动改变管理器宽度（session 级 chrome 状态，默认
   286px，范围 220–520px，键盘左右键 16px，Home/End 到边界）；渲染为
   `role="separator"`（`aria-orientation="vertical"`、`aria-valuemin/max/now`、
   `aria-label`）并支持 pointer capture 与 focus-visible。
3. 纯宽度运算放在 `domains/mechanical/tray-resize.ts`，不访问 DOM、存储、IPC 或文档；
   不新增命令，不写 `localStorage`/`sessionStorage`，不跨域渲染。

## 新增 i18n key

- `mechanical.tray.resize`：zh-CN「调整管理器宽度」 / en「Resize manager」。

## 证据边界

- 本轮所属并行 lane 明确不运行任何测试或构建；以下均为 **NOT RUN**：
  - `npm test` / `npm run build`
  - `node --test test/mechanical-tray-resize.test.ts`
  - `node --test test/mechanical-manager-chrome.test.ts`
  - `node --test test/mechanical-tree-filter.test.ts`
  - `node --test test/selection-breadcrumbs.test.ts`
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
- 新测试只做纯函数执行与源码/样式/目录文本契约检查，没有 DOM、浏览器、真实宿主或
  真机输入证据。
- 未验证：真实 X11/Wayland/Windows/macOS/Android 宿主下的拖拽手感、指针捕获释放、
    滚动条不遮挡、窄窗口下 220px 最小宽度、显示器 DPI 缩放、键盘焦点顺序；切换文档或
    重挂载后的宽度行为（组件本地 state，重挂载回默认 286px）；真实画布重排与 GPU 呈现。
- 未改 Rust、TitleBar、StatusBar、DomainRibbonBand 或共享 `style.css`。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-tray-resize.test.ts \
  test/mechanical-manager-chrome.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/selection-breadcrumbs.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```
