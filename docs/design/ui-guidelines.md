# MpvKit 界面与前端规范

更新：2026-12-07。合并原前端规范与视觉/动效基线；实际功能边界与已实现行为见[当前基线](../current.md)。

## 原则与 Mantine 9.7.3 约束

- 采用 WinUI 3 / Fluent 原则并以 **Mantine 9.7.3** 实现（不引入第二套控件封装或表单引擎，不用 PostCSS preset，不依赖内部私有类名或运行时 CDN）。
- 修改前端前必须先读仓库内[Mantine LLM 索引](../vendor/mantine/llms.txt)及实际组件对应的[快照正文](../vendor/mantine/README.md)，按锁定的 9.7.3 类型声明核对 props 与 Styles API；**严禁改写快照原文**。
- 根节点仅渲染一个 `MantineProvider`（`createTheme` 统一主题、`respectReducedMotion: true`），先导入 `@mantine/core/styles.css`（或经验证的按需样式），再导入 `src/style.css`；`vite.config.ts` 仅忽略 Mantine `"use client"` 指令告警。
- React 仅维护展示/编辑状态和受控 IPC，不承担文件合并、归属、备份、恢复或注册表逻辑。

## 视觉基线与平台外观

| 项目 | 规范 |
| --- | --- |
| 窗口与导航 | 默认 `560×760`、最小 `480×600`，无侧栏；配置页右上角设置 `ActionIcon`、设置页左上角返回 `ActionIcon`，每页仅一个 `h1`。 |
| 留白与边距 | 采用 `4/8/12/16/24/32`；页面水平内边距常规 `24px`、宽 `<=520px` 时 `16px`，内容最大宽 `720px`；两页共用窗口基底，底部操作区固定不遮末行。 |
| 排版与字体 | Windows 优先 `"Segoe UI Variable", "Segoe UI", "Microsoft YaHei UI", sans-serif`，Linux 用系统 CJK Sans；页标题 `28/600`、分组外标题 `14/600`（下距 8、组间 24）、行主文案 `14/400`、辅助说明 `12/400`。 |
| 控件与圆角 | 卡片/输入/按钮圆角 `4px`，弹窗 `8px`；设置行最小高 `64px`、内边距 `16px`，说明在左、控件在右（换行仍靠右）；文字按钮保留 `sm` 最小高度，允许换行并保证中英文边缘 ≥4px 安全距离。 |
| 表面与颜色 | 中性色为主，强调色固定 `#A84BD6`（`brand` 色阶），不提供用户自定义颜色或系统取色；状态必须有文本，不能仅靠红绿。高对比模式下回退系统 `Canvas`/`CanvasText`/`ButtonText`。 |
| 平台基底 | Windows 保留 DWM Mica；Linux 保留 KWin 系统标题栏装饰与阴影（不建 GTK HeaderBar），内容区按 Wayland 能力模糊或实色。 |

## 组件、弹窗、动效与无障碍

- **控件语义**：输入（`NativeSelect`/`Checkbox`/`Switch`）必须关联可见 `label` 或 `aria-labelledby`；`Button` 显式写 `type` 并用真实 `disabled`；`Accordion` 保持正确 heading 层级且 `Control` 内不嵌按钮；页面与弹窗均用 `ScrollArea` / `ScrollArea.Autosize`（8px 轨道、`type="auto"`，溢出才显示，可键盘聚焦），避免内外双滚动条。
- **弹窗与反馈**：确认/下载/校验/安装/结果留在同一 `Modal`（宽 560，复杂明细可用至 720），不叠第二层确认；已知总量用 `Progress` + 真实百分比，未知阶段用 `Loader` + 一行状态（按钮不承载进度）。普通结果用 `role="status"` + `aria-live="polite"`，真实错误用 `Alert`（`role="alert"`）；危险操作默认聚焦取消/关闭；异步操作禁用按钮前保存 `previewOrigin` 并在关闭时回焦（触发器失效时回焦导航按钮）。
- **动效**：仅保留切页 `Transition`（`fade-up` 200ms `ease-out`，随 `page` key 触发，不重播数据刷新）、`Accordion`（180ms）、`Modal`（160/120ms）与 `Tooltip`（120/90ms），尊重 `prefers-reduced-motion` 并保留 CSS 0s 兜底；禁止为了退出动画延迟业务切换。
- **uosc 与播放器菜单**：严格遵守上游原文零修改与仅公开接口原则，短标签单语言生成；修改 UI 或文案时同步更新[离线预览](../preview/README.md)并跑通窄窗（480/560/720）、双语、深浅/高对比、200% 文本与 `reducedMotion` 检查。
