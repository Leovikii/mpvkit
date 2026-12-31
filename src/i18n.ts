export const messages = {
  back: ["返回", "Back"],
  openLogs: ["打开日志文件夹", "Open logs folder"],
  githubRepository: ["在 GitHub 查看 MpvKit 仓库", "View MpvKit on GitHub"],
  logsUnavailable: ["日志写入不可用，本次操作不受影响。", "Logging is unavailable. Operations are unaffected."],

  installWithCore: ["未找到 MPV，将先安装 MPV，再安装播放配置。", "MPV is missing. Install MPV first, then playback configuration."],
  installBundleHint: ["安装播放配置和所需组件。", "Install playback configuration and required components."],
  nativePackageHint: ["在包管理器中完成操作和询问。", "Complete the operation and prompts in the package manager."],
  alsoRemoveCore: ["同时卸载 MPV", "Also uninstall MPV"],
  uninstallAction: ["卸载", "Uninstall"],
  waitingPackageManager: ["等待包管理器…", "Waiting for package manager…"],
  removingConfiguration: ["删除配置中…", "Removing configuration…"],
  coreResult: ["MPV 核心", "MPV core"],
  stageFailed: ["未完成", "Incomplete"],
  exitCode: ["退出码：{code}", "Exit code: {code}"],
  coreStillInstalled: ["检测到 MPV 已安装", "MPV is installed"],
  coreNotDetected: ["未检测到 MPV", "MPV not detected"],
  quickInstall: ["一键安装", "Install all"],
  repairInstallation: ["修复安装", "Repair installation"],
  installingComponents: ["正在安装组件…", "Installing components…"],
  completedItems: ["已完成", "Completed"],
  partialInstallation: ["MPV 已安装，组件未完成。请重新准备剩余组件。", "MPV is installed; components are incomplete. Prepare the remaining components again."],
  coreUnusable: ["MPV 核心不可用，请检查版本和系统安装状态。", "MPV is unavailable. Check its version and system installation."],
  prepareAgain: ["重新准备", "Prepare again"],
  exitApp: ["退出 MpvKit？", "Exit MpvKit?"],
  executingTask: ["正在执行，请稍候…", "Working, please wait…"],
  mpvAmbiguous: ["发现多个 MPV 安装位置，请核对安装位置后重试。", "Multiple MPV installations found. Check the installation paths and retry."],

  appUpdate: ["应用更新", "Application updates"],
  releaseNotes: ["更新日志", "Release notes"],
  previewUpdates: ["接收预览版更新", "Include preview releases"],
  checkingUpdate: ["正在检查", "Checking"],
  viewUpdate: ["查看更新", "View update"],
  updateCheckFailed: ["更新检查失败，可重试。", "Update check failed. Try again."],
  noStableRelease: ["尚无稳定版发布", "No stable release published yet"],
  newAppVersion: ["发现新版本 {version}", "Version {version} available"],
  noReleaseNotes: ["此版本未提供更新日志。", "No release notes provided."],
  updateDraft: ["请先保存配置。", "Save configuration first."],
  updateExit: ["安装完成后将自动重启 MpvKit。", "MpvKit will restart automatically after installation."],
  later: ["稍后", "Later"],
  downloadUpdate: ["下载更新", "Download"],
  installationPreview: ["安装预览", "Installation preview"],
  installUpdate: ["安装", "Install"],
  downloadingUpdate: ["下载中…", "Downloading…"],
  verifyingUpdate: ["校验中…", "Verifying…"],
  preparingUpdate: ["准备中…", "Preparing…"],
  installingUpdate: ["安装中…", "Installing…"],
  authorizingUpdate: ["等待系统授权或安装…", "Waiting for authorization or installation…"],
  updateComplete: ["已更新，正在重启…", "Updated. Restarting…"],
  updateCancelled: ["授权已取消，未安装。", "Authorization cancelled. Nothing installed."],
  updatePackageFailure: ["安装失败，请检查系统授权及包管理器。", "Installation failed. Check authorization and the package manager."],
  updatePackageUnmanaged: ["请先通过 Pacman 安装 MpvKit。", "Install MpvKit through Pacman first."],

  getWinget: ["获取应用安装程序", "Get App Installer"],
  installCore: ["安装", "Install"],
  downloadInstall: ["下载并安装", "Download and install"],
  viewConfig: ["查看配置文件内容", "View configuration contents"],
  linuxCoreManaged: ["由 Pacman 管理", "Managed by Pacman"],
  windowsCoreManaged: ["由 WinGet 管理", "Managed by WinGet"],
  upgradeCore: ["更新", "Update"],
  upToDate: ["暂无更新", "No updates available"],
  overwriteHint: ["将覆盖管理区内的手改，无备份。区外内容保留。", "Managed edits will be overwritten without backup. Other content stays."],
  wingetMissing: ["未找到 WinGet，请安装或更新 Microsoft 应用安装程序后重试。", "WinGet is unavailable. Install or update Microsoft App Installer, then retry."],
  wingetFailure: ["WinGet 未完成。请检查授权、源、网络和安装状态后重试。", "WinGet failed. Check permissions, sources, network and install status, then retry."],
  discardDraft: ["未保存的配置将丢失。", "Unsaved configuration will be lost."],
  discardAndClose: ["放弃并退出", "Discard and exit"],

  saveConfig: ["保存配置", "Save configuration"],
  configFile: ["配置文件", "Configuration file"],
  retainedFile: ["保留", "Retained"],
  saved: ["已保存", "Saved"],
  openConfigDirectory: ["打开配置目录", "Open configuration folder"],
  openDirectory: ["打开", "Open"],
  applyChanges: ["应用更改","Apply changes"],
  fileChanges: ["文件变更（{count}）","File changes ({count})"],
  writeHint: ["写入以下位置，请核对文件变更；不保留历史备份。","Review changes at this location. No historical backups are kept."],
  sources: ["组件来源","Component sources"],
  balancedHint: ["推荐日常使用，兼顾画质与性能。","Recommended for everyday use."],
  powerHint: ["降低渲染负担，适合低性能设备。","Lower rendering load for less powerful devices."],
  qualityHint: ["推荐独立显卡使用，卡顿时请降低档位。","A dedicated GPU is recommended; lower quality if playback stutters."],
  configuration: ["播放配置","Configuration"],
  uninstallHint: ["将删除此 MPV 配置目录及全部内容，包括手改、其他脚本和续播记录。", "Delete this MPV configuration folder and all contents, including edits, other scripts and playback positions."],
  installConfig: ["安装配置", "Install configuration"],
  configState: ["播放配置", "Playback configuration"],
  modifiedAt: ["修改时间","Modified"],
  unreadableTime: ["无法读取", "Unavailable"],
  checkUpdates: ["检查更新", "Check for updates"],

  playbackControls: ["播放控件", "Playback controls"],
  thumbnails: ["进度缩略图", "Seek thumbnails"],
  subtitleFontRole: ["字幕字体", "Subtitle font"],
  uninstallCore: ["卸载核心", "Uninstall core"],
  uninstallCoreHint: ["通过系统包管理器卸载 MPV，保留配置。依赖 MPV 的程序会受影响，可能需要系统授权。", "The system package manager will remove MPV and keep settings. This affects other apps using MPV and may require authorization."],
  reapplyConfig: ["重新应用配置","Reapply configuration"],
  newerPreset: ["此预设需要更新版本的 MpvKit。请先更新应用。","This preset requires a newer version of MpvKit. Update the app first."],
  presetUpdated: ["预设已更新","Preset updated"],
  coreCurrent: ["MPV 已是最新版本，无需更新。", "MPV is up to date."],
  coreInstalled: ["MPV 已安装。", "MPV is already installed."],
  reapplyConfigHint: ["按当前设置覆盖配置手改，无备份。", "Replaces manual configuration edits using current settings. No backup."],
  manualConfig: ["配置已手改，当前显示上次保存值。", "Manual edits detected. Showing last saved settings."],
  beforeConfig: ["修改前", "Before"],
  afterConfig: ["修改后", "After"],
  subtitleFont: ["霞鹜文楷屏幕阅读版", "LXGW WenKai Screen"],

  packageInterrupted: ["包管理器窗口已提前关闭，未收到结果。", "Package manager window closed before reporting a result."],
  settings: ["设置","Settings"],
  advanced: ["高级选项", "Advanced options"],
  extras: ["播放增强", "Playback extras"],
  ready: ["已就绪", "Ready"],
  missing: ["需要修复", "Needs repair"],
  notInstalled: ["未安装", "Not installed"],
  install: ["安装", "Install"],
  details: ["查看详情", "View details"],
  cancel: ["取消", "Cancel"],
  close: ["关闭", "Close"],
  retry: ["重试", "Retry"],
  preview: ["确认变更", "Review changes"],
  conflict: ["文件已被修改，未覆盖。请先处理冲突。", "Files have changed and will not be overwritten. Resolve the conflicts first."],
  add: ["新增", "Add"],
  update: ["替换", "Replace"],
  remove: ["移除", "Remove"],
  done: ["操作完成。", "Done."],
  needPlayer: ["请先安装播放器。", "Install the player to continue."],
  downloadCancelled: ["已取消，安装未改变。", "Cancelled. Your installation was not changed."],

  quality: ["画质","Quality"],
  balanced: ["均衡", "Balanced"],
  powerSaving: ["节能","Power saving"],
  highQuality: ["高画质", "High quality"],
  defaultApps: ["默认应用设置", "Default app settings"],
  setDefault: ["设为默认播放器", "Set as default player"],
  partialDefault: ["部分格式已关联", "Default for some formats"],
  allDefault: ["已是默认播放器", "Default player"],
  videoPreview: ["以下视频格式将使用 MPV 打开。当前默认应用如下。", "MPV will open these video formats. Current defaults are listed below."],
  noDefault: ["未设置", "Not set"],
  defaultsFailed: ["未能确认所有视频关联，请在默认应用设置中检查。", "Some associations could not be verified. Check your default app settings."],

  recoverHint: ["恢复上次未完成的操作。", "Recover the unfinished operation."],
  recover: ["恢复操作","Recover"],
  recovery: ["需要恢复", "Recovery required"],
  uninstall: ["一键卸载", "Uninstall all"],

  uiLanguage: ["界面语言", "Display language"],
  system: ["跟随系统", "Use system setting"],
  theme: ["明暗模式", "Appearance mode"],
  light: ["浅色", "Light"],
  dark: ["深色", "Dark"],
  webOnly: ["网页模式无法操作本机，请使用桌面应用。", "Local operations require the desktop app."],
  loading: ["正在检查…", "Checking…"],

  operationFailed: ["操作失败，请查看详情后重试。", "Operation failed. Check the details and retry."],
  networkError: ["下载失败，请检查网络。", "Download failed. Check your connection and try again."],
  stale: ["状态已变化，请重新预览。", "The state changed. Review a new preview."],
  invalidPath: ["无法使用配置目录，请检查路径。", "Configuration path is unavailable. Check the directory."],
} as const;
export type Key = keyof typeof messages;
export type Locale = "zh-Hans" | "en";
export function resolveLocale(choice: string, languages: readonly string[]): Locale {
  if (choice === "zh-Hans" || choice === "en") return choice;
  for (const original of languages) {
    const lang = original.toLowerCase();
    if (lang === "zh" || lang.startsWith("zh-hans") || /^zh-(cn|sg)(-|$)/.test(lang)) return "zh-Hans";
    if (lang === "en" || lang.startsWith("en-")) return "en";
  }
  return "en";
}
export function translator(locale: Locale) {
  return (key: Key, params: Record<string, string | number> = {}) => messages[key][locale === "zh-Hans" ? 0 : 1].replace(/\{(\w+)\}/g, (_, k: string) => String(params[k] ?? ("{" + k + "}")));
}
export function errorKey(error: unknown): Key {
  const code = (error as {code?: string})?.code ?? "";
  if (code === "video_defaults") return "defaultsFailed";
  if (code === "newer_preset") return "newerPreset";
  if (code === "installation_partial") return "partialInstallation";
  if (code === "core_unusable") return "coreUnusable";
  if (code === "mpv_ambiguous") return "mpvAmbiguous";
  if (code === "winget_missing") return "wingetMissing";
  if (code === "package_interrupted") return "packageInterrupted";
  if (code === "update_authorization_cancelled") return "updateCancelled";
  if (code === "update_package_unmanaged") return "updatePackageUnmanaged";
  if (code.startsWith("update_package_") || code === "update_authorization_failed") return "updatePackageFailure";
  if (code.startsWith("winget_") || code === "mpv_install_incomplete") return "wingetFailure";
  if (code === "cancelled") return "downloadCancelled";
  if (code.includes("stale") || code.includes("changed")) return "stale";
  if (code.includes("conflict")) return "conflict";
  if (code === "components_required" || code === "not_installed") return "needPlayer";
  if (code.includes("download") || code.includes("network")) return "networkError";
  if (["config_path", "duplicate_path", "helper_path", "local_path_required", "mpv_path", "path_unavailable", "reserved_path", "unsafe_path", "unsafe_relative_path", "unsafe_target_root", "user_path"].includes(code)) return "invalidPath";
  return "operationFailed";
}
