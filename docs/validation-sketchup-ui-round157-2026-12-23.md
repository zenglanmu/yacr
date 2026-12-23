# 概念域 SketchUp 风格 UI 第三十七轮（2026-12-23）

本轮 2 个并发 worktree lane：Materials 材质网格键盘导航、Styles 样式画廊键盘导航（均纯本地
焦点/无障碍增强，不改 click/命令）。主控合并、运行前端测试/构建/门禁；本轮无可见布局
变化（仅 Styles 增加 hint 行），未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试；本轮未做真实 DOM/键盘运行探针。

## 1. Materials 材质网格键盘导航（materials-keys）

- `materials-panel.ts` 新增 `MATERIAL_GRID_COLUMNS=5`、`MaterialGridKey`/
  `isMaterialGridKey`、`materialGridFocus`（按列数几何移动、边缘 clamp 不绕回、局部末行
  不越界、Home/End、空网格 -1、非法 from/columns 回落）、`materialGridColumnCount`
  （解析 computed `grid-template-columns` 轨道数与 `repeat(n, ...)`，无效返回 0）。
- `MaterialsPanel.tsx`（852 行）：新增唯一 `useRef` 存 tile 元素；唯一 `onKeyDown` 挂在
  材质网格 `<ul>`；仅 target 是启用的 `button.concept-materialsPanel__tile` 且识别为 6 键
  之一时处理：按 `getComputedStyle(ul).gridTemplateColumns` 真实列数（失败回退 5）计算
  目标 index，`preventDefault+stopPropagation`，边界/无效/禁用目标不移动，目标存在且未
  禁用才 focus；Enter/Space/其它键直接 return，不拦截、不手动 click、不重复 dispatch；
  无新 state/命令/IPC/存储；原有 onClick(PAINT)/预览/纹理/颜色/opacity/aria/右键菜单
  保留。新增 201 行 `concept-materials-keys.test.ts`（helper 6 键/几何/边界/局部行/Home/
  End/非法入参/列数解析；源码唯一 onKeyDown/目标限定/preventDefault/stopPropagation/
  禁用守卫/handler 无 Enter-Space-click-runCommand-setState-invoke-storage；useState 仍
  7、useRef 仅 1；现有行为不回归；CSS focus-visible；i18n 键集无品牌词）。**边界**：
  列数优先读 computed style、失败回退 5；边缘 clamp 不 wrap；禁用 tile 不处理；Enter/
  Space 原生 click 触发一次；未做真实 DOM/键盘验收。

## 2. Styles 画廊键盘导航（styles-keys）

- `styles-panel.ts`（136 行）新增 `STYLE_GALLERY_COLUMNS=5`、`STYLE_GALLERY_KEYS`
  （ArrowLeft/Right/Up/Down/Home/End）、`isStyleGalleryKey`、`styleGalleryNavigation(tokens,
  current, key, columns?)`：按真实 grid 行列移动、边缘 clamp 不绕回；2 个 tile/5 列时
  左右可移、上下不动；Home/End 首尾；空列表/未知 token 返回 handled:true,target:null；
  Enter/Space 返回 handled:false。
- `StylesPanel.tsx`（345 行）：tile 增 `data-style-token` 与 `onKeyDown`；`tileKeyDown`
  仅在 `styleAvailable` 时对已识别键 preventDefault+stopPropagation，按 helper 结果聚焦
  目标 `button[data-style-token]`（跳过 disabled，不改变 aria-pressed/不触发命令）；
  Enter/Space 不拦截，走原生 click（VSCURRENT 只执行一次）；全文件仅 tile 有 onKeyDown，
  Edit 表单/开关/输入/分组不受影响。i18n +1 `concept.styles.panel.keyboard_hint` 中英
  （共 10527）；无新 CSS（已有 focus-visible outline）。
- `concept-styles-panel.test.ts`：helper 网格/边界/Home/End/2 项/单列竖向/空列表；源码
  键盘接线与 Enter-Space 原生/不调用 runCommand/不触 disabled；onKeyDown 仅 1 处；
  无 invoke/新 IPC/假状态；`STYLE_GALLERY_COLUMNS===fixture.grid.columns`；i18n
  keyboard_hint。**边界**：列数 5 与 CSS 手工同步（测试 fixture 固定；响应式改列需同步）；
  纯焦点移动不改变选中样式；2 个 tile/5 列时 ArrowUp/Down 无目标（clamp 不动）；未做
  真实 DOM/键盘验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4658 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-CrdgvTM9.js 4,356,628 B）

python3 scripts/check-i18n.py       PASS: 10527 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6554 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4658/0）。新增/更新测试：
`concept-materials-keys.test.ts`、`concept-styles-panel.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；键盘仅本地焦点移动，不改变
选择/不执行命令；Enter/Space 由原生 click 执行一次；Materials 列数读取 computed style
失败回退 5、Styles 列数常量 5 与 CSS 同步；未做真实 DOM/键盘验收；本轮无可见布局变化
未另拍截图；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
