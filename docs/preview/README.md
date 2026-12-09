# 离线 UI 预览

使用官方 Tauri `mockIPC` 与内存场景在浏览器中预览真实两页应用，不调用系统包管理器、不写入真实配置，也不能代替原生 WebView / 播放器验收。

```sh
node docs/preview/build.mjs
node docs/preview/check.mjs
```

- 产物输出到 `.local/ui-preview/preview.html`；`build.mjs --serve` 监听 `http://127.0.0.1:1516`。
- `check.mjs` 默认使用 Edge（Linux 可通过 `MPVKIT_BROWSER` 指定 Chromium），覆盖双语、深浅/高对比主题、480/560/720 窄宽、200% 文本缩放、动效与弹窗边界。
- URL 参数支持 `?updates=linux`、`updateFailure=download|verify|cancel|install`、`updateUnknown=1`。
- 实际运行规则与限制见[当前基线](../current.md)与[测试入口](../testing.md)。
