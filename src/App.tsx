import { ActionModal, SettingRow, FolderIcon, GithubIcon, BackIcon, SettingsIcon } from "./shared";
import { Badge, Alert, ActionIcon, Button, Checkbox, MantineProvider, Modal, NativeSelect, Paper, AppShell, ScrollArea, Tooltip, Accordion, Group, Transition, Text, Title, createTheme } from "@mantine/core";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { errorKey, resolveLocale, translator, type Key } from "./i18n";
import { defaultAppSettings, defaultSettings, type AppSettings, type Asset, type ConfigurationPreview, type Deployment, type Environment, type Installation, type Preview, type Progress, type Report, type Settings, type TaskOutcome } from "./types";
import { TaskProgress } from "./task-progress";
import { useAppUpdates } from "./app-updates";
import { brandTheme } from "./brand";
import "@mantine/core/styles.css";
import "./style.css";

type Appearance = Pick<Environment, "dark" | "highContrast"> & { material: boolean };
const profileKey: Record<string, Key> = { "power-saving": "powerSaving", balanced: "balanced", "high-quality": "highQuality" };
const desktop = isTauri();
function Fold({ title, children, opened, onChange }: { title: string; children: ReactNode; opened?: boolean; onChange?: (value: boolean) => void }) {
  return <Accordion variant="default" order={3} value={opened === undefined ? undefined : opened ? "content" : null} onChange={onChange ? value => onChange(value !== null) : undefined}><Accordion.Item value="content"><Accordion.Control>{title}</Accordion.Control><Accordion.Panel>{children}</Accordion.Panel></Accordion.Item></Accordion>;
}
function PageEntrance({ children }: { children: ReactNode }) {
  const [mounted, setMounted] = useState(false);
  useEffect(() => setMounted(true), []);
  return <Transition mounted={mounted} transition="fade-up" duration={200} timingFunction="ease-out">{styles => <div className="page-content" style={styles}>{children}</div>}</Transition>;
}
export function App() {
  const [appSettings, setAppSettings] = useState(defaultAppSettings);
  const [environment, setEnvironment] = useState<Environment>({languages: [...navigator.languages], dark: matchMedia("(prefers-color-scheme: dark)").matches, highContrast:false, materialAllowed:false});
  const [material, setMaterial] = useState(false);
  const [appSaving, setAppSaving] = useState(false);
  const [info, setInfo] = useState({version:"", platform:""});
  const [report, setReport] = useState<Report | null>(null);
  const [page, setPage] = useState<"configuration"|"settings">("configuration");
  const [booting, setBooting] = useState(true);
  const [busy, setBusy] = useState(false);
  const busyRef = useRef(false);
  const revision = useRef(0);
  const lastRefresh = useRef(0);
  const [error, setError] = useState<unknown>(null);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [taskDone, setTaskDone] = useState(false);
  const [taskTitle, setTaskTitle] = useState<Key>("preview");
  const [executing, setExecuting] = useState(false);
  const retryPreview = useRef<(() => Promise<void>) | null>(null);
  const previewOrigin = useRef<HTMLElement | null>(null);
  const previewWasOpen = useRef(false);
  const [closing,setClosing] = useState(false);
  const closeState = useRef({dirty:false,busy:false});
  const [assets, setAssets] = useState<Asset[]>([]);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [completed, setCompleted] = useState<string[]>([]);
  const [draft, setDraft] = useState<Settings>(defaultSettings);
  const [savedDraft, setSavedDraft] = useState(() => JSON.stringify(defaultSettings));
  const [configuration, setConfiguration] = useState<ConfigurationPreview | null>(null);
  const [selectedFile, setSelectedFile] = useState('mpv.conf');
  const [removeCore, setRemoveCore] = useState(false);
  const [outcome, setOutcome] = useState<TaskOutcome | null>(null);
  const [logsAvailable, setLogsAvailable] = useState(true);
  const locale = resolveLocale(appSettings.language, environment.languages);
  const t = translator(locale);
  const failureText = (cause: unknown) => {
    const key = errorKey(cause), message = (cause as {message?: unknown})?.message;
    return key === "operationFailed" && typeof message === "string" ? message : t(key);
  };
  const dark = !environment.highContrast && (appSettings.theme === "system" ? environment.dark : appSettings.theme === "dark");
  const linux = info.platform === "linux";
  const fontFamily = linux ? 'system-ui, "Noto Sans CJK SC", sans-serif' : '"Segoe UI Variable", "Segoe UI", "Microsoft YaHei UI", sans-serif';
  const theme = useMemo(() => createTheme({ ...brandTheme, respectReducedMotion: true, radius:{sm:"4px"}, components: { Checkbox: Checkbox.extend({vars: () => ({root: dark ? {"--checkbox-icon-color":"#1E1E2E"} : {}})}), Badge: Badge.extend({defaultProps:{radius:"sm",fw:500}}), Accordion: Accordion.extend({defaultProps:{transitionDuration:180}}), Modal: Modal.extend({defaultProps:{radius:8,centered:true,transitionProps:{transition:"fade",duration:160,exitDuration:120}}}), Tooltip: Tooltip.extend({defaultProps:{transitionProps:{transition:"fade",duration:120,exitDuration:90}}}), Button: Button.extend({
    defaultProps: {fw:400, size:"sm"},
    vars: (theme, {variant = "filled", color = theme.primaryColor}) => ({
      root: dark && variant === "filled" && color === theme.primaryColor
        ? {"--button-color":"#1E1E2E", "--button-hover":theme.colors.brand[3]}
        : {},
    }),
  }) }, defaultRadius: 4, fontFamily, headings:{fontFamily,sizes:{h1:{fontSize:"1.65rem"},h2:{fontSize:"1.15rem"},h3:{fontSize:"1rem"}}}}), [dark, fontFamily]);
  const blocked = !desktop || busy || booting;
  const newerPreset = report?.presetStatus === "newer";
  const configBlocked = blocked || !!report?.recoveryRequired || newerPreset;
  const configurationReady = !!report?.componentsReady && !configBlocked;
  const dirty = useMemo(()=>JSON.stringify(draft)!==savedDraft,[draft,savedDraft]);
  const updates = useAppUpdates({desktop, ready:!booting, previews:appSettings.previewUpdates, saving:appSaving, blocked:busy||!!preview||closing, dirty, version:info.version, locale, t, save:enabled=>saveApp({...appSettings,previewUpdates:enabled}), operation:updateOperation});
  const navigationButton = useRef<HTMLButtonElement>(null);
  // Async preview preparation disables its trigger before Mantine can remember it.
  useEffect(() => {
    if (preview) previewWasOpen.current = true;
    else if (!busy && previewWasOpen.current) {
      previewWasOpen.current = false;
      const origin = previewOrigin.current;
      if (origin?.isConnected && !origin.matches(":disabled")) origin.focus({preventScroll:true});
      else navigationButton.current?.focus({preventScroll:true});
    }
  }, [preview, busy]);
  function applyAppearance({dark, highContrast, material}: Appearance) {
    setEnvironment(previous => previous.dark === dark && previous.highContrast === highContrast
      ? previous : {...previous, dark, highContrast});
    setMaterial(material);
  }
  async function appearance(themeOnly = false) {
    if (!desktop) return;
    const next = await invoke<Environment>("desktop_environment", {themeOnly});
    if (!themeOnly) setEnvironment(next);
    applyAppearance(await invoke<Appearance>("apply_appearance"));
  }
  const [videoDefault, setVideoDefault] = useState<"none"|"partial"|"all"|null>(null);
  const defaultQuery = useRef(0), hasPlayer = useRef(false);
  async function refreshDefault() {
    const token = ++defaultQuery.current;
    const status = await invoke<typeof videoDefault>("video_default").catch(()=>null);
    if (token === defaultQuery.current) setVideoDefault(status);
  }
  async function refresh() {
    const token = ++revision.current;
    lastRefresh.current = Date.now();
    let state: Report;
    try { state = await invoke<Report>("setup_status"); }
    catch (cause) { if(token===revision.current)setReport(previous=>previous?{...previous,playerReady:false,componentsReady:false}:null); throw cause; }
    if (token !== revision.current) return state;
    setReport(state);
    hasPlayer.current = state.playerInstalled;
    if (state.playerInstalled) void refreshDefault();
    else { defaultQuery.current++; setVideoDefault(null); }
    return state;
  }
  async function loadDraft() {
    const settings = await invoke<Settings>("read_settings");
    setDraft(settings); setSavedDraft(JSON.stringify(settings));
  }
  async function boot() {
    setBooting(true); setError(null);
    try {
      const results = await Promise.allSettled([
        invoke<AppSettings>("read_app_settings").then(setAppSettings),
        invoke<typeof info>("app_information").then(setInfo),
        invoke<Asset[]>("component_sources").then(setAssets), appearance(),
      ]);
      for (const result of results) if (result.status==="rejected") setError(result.reason);
      await refresh(); await loadDraft();
    } catch (cause) { setError(cause); } finally { setBooting(false); }
  }
  useEffect(() => {
    if (desktop) void boot(); else setBooting(false);
    const update = (themeOnly = false) => { if (desktop) void appearance(themeOnly).catch(() => setMaterial(false)); };
    const focus = () => {
      update();
      if (desktop && !busyRef.current && Date.now() - lastRefresh.current >= 2000) void refresh().catch(setError);
      else if (desktop && !busyRef.current && hasPlayer.current) void refreshDefault();
    };
    window.addEventListener("focus", focus);
    const timer = window.setInterval(() => update(true), 15000);
    const problem = () => { if(desktop) void invoke("log_problem",{code:"frontend_unhandled",phase:"frontend"}).catch(()=>{}); };
    window.addEventListener("error",problem);window.addEventListener("unhandledrejection",problem);
    const listening = desktop ? listen<Appearance>("appearance-changed", event=>applyAppearance(event.payload)) : null;
    return () => { window.removeEventListener("focus",focus);window.removeEventListener("error",problem);window.removeEventListener("unhandledrejection",problem); clearInterval(timer); revision.current++; void listening?.then(unlisten=>unlisten()); };
  }, []);
  useEffect(() => { document.documentElement.lang = locale; }, [locale]);
  useEffect(() => { navigationButton.current?.focus({preventScroll:true}); },[page]);
  async function updateOperation(action: () => Promise<void>) {
    if (busyRef.current) throw new Error("Operation in progress");
    busyRef.current = true; setBusy(true); setError(null);
    try { await action(); } finally { busyRef.current = false; setBusy(false); }
  }
  async function openExternal(command: string) {
    setError(null);
    try {
      await invoke(command);
      if (command === "open_logs_directory") setLogsAvailable(await invoke<boolean>("logs_available"));
    } catch (cause) { reportFailure(cause); }
  }
  function reportFailure(cause: unknown) {
    const {code, phase} = (cause ?? {}) as {code?:string;phase?:string};
    setError(cause);
    void invoke("log_problem", {code:code??"operation_failed",phase:phase??"task"}).catch(()=>{});
  }
  async function run(action: () => Promise<void>) {
    if (busyRef.current) return;
    if (!preview) previewOrigin.current = document.activeElement as HTMLElement;
    busyRef.current = true; setBusy(true); setError(null);
    try { await action(); } catch (cause) { reportFailure(cause); await refresh().catch(()=>{}); }
    finally { busyRef.current = false; setBusy(false); }
  }
  function go(next: typeof page) {
    setPage(next);
    if (next === "settings" && desktop) void invoke<boolean>("logs_available").then(setLogsAvailable).catch(() => {});
    if (next !== "settings" && desktop && !busyRef.current) void refresh().catch(setError);
  }
  closeState.current = {dirty,busy};
  useEffect(() => {
    if (!desktop) return;
    const listening = getCurrentWindow().onCloseRequested(event => {
      if (closeState.current.busy || closeState.current.dirty) {
        event.preventDefault();
        if (!closeState.current.busy) setClosing(true);
      }
    });
    return () => { void listening.then(unlisten=>unlisten()); };
  },[]);
  const saveLabel: Key = report?.configurationInstalled ? "saveConfig" : "installConfig";
  const time = (value: number | null) => value === null ? t("unreadableTime") : new Intl.DateTimeFormat(locale,{dateStyle:"medium",timeStyle:"medium"}).format(new Date(value));
  async function prepareSettings() {
    if (!configurationReady || busyRef.current) return;
    retryPreview.current = () => prepareSettings();
    setTaskDone(false); setOutcome(null); setExecuting(false); setCompleted([]); setTaskTitle(saveLabel);
    await run(async () => {
      setPreview({kind:"download",data:null});
      const [deployment,data] = await invoke<[Deployment,ConfigurationPreview]>("preview_settings",{settings:draft,replaceManual:true});
      setConfiguration(data); setSelectedFile(data.files[0].path);
      setPreview({kind:"playback",data:deployment});
    });
  }
  async function chooseDefaults() {
    if (!linux || videoDefault === null || videoDefault === "all") return openExternal("open_default_apps");
    retryPreview.current = chooseDefaults;
    setTaskTitle("setDefault"); setTaskDone(false); setExecuting(false); setOutcome(null);
    await run(async () => {
      setPreview({kind:"download",data:null});
      setPreview({kind:"defaults",data:await invoke("preview_video_defaults")});
    });
  }
  async function core(action: "install" | "upgrade" | "uninstall") {
    if (busyRef.current) return;
    retryPreview.current = () => core(action); setTaskDone(false); setOutcome(null); setExecuting(false); setConfiguration(null);
    setTaskTitle(action === "uninstall" ? "uninstallCore" : action === "upgrade" ? "upgradeCore" : "installCore");
    await run(async () => {
      setPreview({kind:"download",data:null});
      const data = await invoke<Installation>("preview_core",{action});
      const pending = {kind:"install" as const, data};
      if (action === "uninstall" || data.conflicts.length) setPreview(pending);
      else await execute(pending);
    });
  }
  async function installOnly(reapply = false) {
    if (busyRef.current) return;
    setConfiguration(null); retryPreview.current = () => installOnly(reapply);
    setTaskDone(false); setOutcome(null); setExecuting(false); setCompleted([]); setTaskTitle(reapply ? "reapplyConfig" : report?.generation ? "repairInstallation" : "quickInstall");
    await run(async () => {
      setPreview({kind:"download",data:null});
      setPreview({kind:"install",data:await invoke<Installation>("preview_install",{settings:draft,reapply,language:locale})});
    });
  }
  async function uninstall(keepCoreChoice = false) {
    retryPreview.current = () => uninstall(keepCoreChoice); setTaskDone(false); setOutcome(null); setExecuting(false); if(!keepCoreChoice)setRemoveCore(false); setConfiguration(null); setTaskTitle("uninstall");
    await run(async () => { setPreview({kind:"download",data:null}); setPreview({kind:"install",data:await invoke<Installation>("preview_removal")}); });
  }
  async function recover() {
    retryPreview.current = recover; setTaskDone(false); setOutcome(null); setExecuting(false);
    setTaskTitle("recover");
    await run(async () => { setPreview({kind:"download",data:null}); setPreview({kind:"recovery",data:await invoke<Deployment>("preview_recovery")}); });
  }
  function dismissTask() { if (!busyRef.current) { void invoke("discard_deployment").catch(()=>{}); setPreview(null); setOutcome(null); setTaskDone(false); setError(null); setCompleted([]); } }
  async function execute(pending: Preview) {
    setExecuting(true);
    if (pending.kind === "download") return;
    let applied: TaskOutcome;
    {
      let receiving = true;
      const channel = new Channel<Progress>();
      channel.onmessage = p => {
        if (!receiving) return;
        setProgress(p);
        if (p.phase === "components-installed") setCompleted(items=>[...items,p.component]);
      };
      try { applied = await invoke<TaskOutcome>("apply_deployment",{previewId:pending.data.id,onProgress:channel,removeCore:pending.kind==="install" && pending.data.kind==="remove" && removeCore}); setOutcome(applied); }
      finally { receiving = false; setProgress(null); }
    }
    await refresh().catch(setError);
    if (pending.kind === "playback" || pending.kind === "recovery" || (pending.kind === "install" && applied.stages.some(s=>s.name==="configuration"&&s.success))) { await loadDraft(); }

    setTaskDone(true);
  }
  async function retryFailed() {
    if (preview?.kind === "install" && preview.data.kind === "remove" && outcome) {
      const coreFailed = outcome.stages.some(s=>s.name==="core"&&!s.success);
      const configFailed = outcome.stages.some(s=>s.name==="configuration"&&!s.success);
      if(coreFailed&&!configFailed){ await core("uninstall");return; }
      if(configFailed){ await uninstall(coreFailed);return; }
    }
    await retryPreview.current?.();
  }
  async function saveApp(next: AppSettings) {
    if (appSaving) return;
    const previous = appSettings;
    setAppSettings(next);
    setAppSaving(true); setError(null);
    try { const saved = await invoke<AppSettings>("save_app_settings",{settings:next}); setAppSettings(saved); await appearance(); }
    catch(cause) { setAppSettings(previous); setError(cause); } finally { setAppSaving(false); }
  }
  const action = (label: Key, onClick: () => void, primary = false, disabled = blocked) =>
    <Button type="button" variant={primary ? "filled" : "default"} disabled={disabled} onClick={e=>{previewOrigin.current=e.currentTarget;onClick();}}>{t(label)}</Button>;
  const enhancements = ["uosc", "thumbfast", "subtitle-font"];
  const enhancementsReady = enhancements.every(id=>report?.components.some(c=>c.id===id&&c.ready));
  const enhancementsOutdated = enhancementsReady && assets.some(asset=>report?.components.find(c=>c.id===asset.id)?.version!==asset.version);
  const qualityHint: Record<string, Key> = { "power-saving": "powerHint", balanced: "balancedHint", "high-quality": "qualityHint" };
  function coreSettings() {
    const version = report?.components.find(c=>c.id==="mpv")?.version?.split(" Copyright")[0].replace(/^mpv\s+/i,"");
    return <Paper withBorder className="section" data-component="mpv"><SettingRow
      label={<Group gap={8}>MPV{version && <Badge variant="light" color="gray" title={version}>{version}</Badge>}</Group>}
      description={<Group gap={8} mt={4}>
        <Badge variant="light" color={!report?.playerInstalled?"gray":report.playerReady?"brand":"orange"}>{t(!report?.playerInstalled?"notInstalled":report.playerReady?"ready":"missing")}</Badge>
        {t(linux?"linuxCoreManaged":"windowsCoreManaged")}
      </Group>}>
      {report && (!report.playerInstalled ? action("installCore",()=>void core("install")) : <>
        {action("upgradeCore",()=>void core("upgrade"))}
        <Button type="button" variant="subtle" color="red" disabled={blocked} onClick={()=>void core("uninstall")}>{t("uninstallAction")}</Button>
      </>)}
    </SettingRow></Paper>;
  }
  function playback() {
    const hint = t(qualityHint[draft.profile]??"balancedHint");
    return <>
      {report?.recoveryRequired && <Alert color="orange" mb="md">{t("recovery")}<div className="actions">{action("recover",()=>void recover())}</div></Alert>}
      {newerPreset ? <Alert color="orange" role="status" aria-live="polite" mb="md">{t("newerPreset")}</Alert> : report?.configurationInstalled&&report.presetStatus&&<Alert role="status" aria-live="polite" mb="md"><Text size="sm">{t("presetUpdated")}</Text><div className="actions">{action("reapplyConfig",()=>void installOnly(true),false,!configurationReady)}</div></Alert>}
      {report?.configurationModified&&<Alert color="yellow" mb="md">{t("manualConfig")}</Alert>}
      <Paper withBorder className="section">
        <SettingRow label={t("quality")} id="quality" description={hint}><NativeSelect aria-labelledby="quality-label" value={draft.profile} disabled={configBlocked} data={Object.entries(profileKey).map(([value,k])=>({value,label:t(k)}))} onChange={e=>{const profile=e.currentTarget.value;setDraft(d=>({...d,profile}));}}/></SettingRow>
      </Paper>
      <section aria-labelledby="extras-title" className="section" data-enhancements>
        <Text component="h2" id="extras-title" size="sm" fw={600} mt={24} mb={8}>{t("extras")}</Text>
        <Paper withBorder>
        {enhancements.map(id=>{
          const component = report?.components.find(c=>c.id===id);
          const version = component?.version;
          return <div key={id} data-component={id}>
            <SettingRow label={<Group gap={8}><span>{id==="subtitle-font"?t("subtitleFont"):id}</span>
              {version && <Badge variant="light" color="gray">{id==="thumbfast"?version.slice(0,7):version}</Badge>}</Group>}
              description={t(id==="uosc"?"playbackControls":id==="thumbfast"?"thumbnails":"subtitleFontRole")}>
              <Badge variant="light" color={component?.ready?"brand":version?"orange":"gray"}>{t(component?.ready?"ready":version?"missing":"notInstalled")}</Badge>
            </SettingRow>
          </div>;
        })}
        </Paper>
      </section>
      <Paper withBorder className="section"><Fold title={t("advanced")}>
        <SettingRow label={t("openConfigDirectory")} description={report?.configDirectory}>{action("openDirectory",()=>void openExternal("open_config_directory"),false,blocked||!report?.configDirectoryExists)}</SettingRow>
        {report?.configurationInstalled&&<SettingRow label={t("modifiedAt")}><Text size="sm">{time(report.configModifiedAt)}</Text></SettingRow>}
        {report?.configurationInstalled&&<div className="actions">{action("reapplyConfig",()=>void installOnly(true),false,!configurationReady)}</div>}
        <Fold title={t("sources")}>{assets.map(a=><div className="source-item" key={a.id}><Group gap={8}><Text size="sm">{a.id}</Text><Badge variant="light" color="gray" title={a.version}>{a.id==="thumbfast"?a.version.slice(0,7):a.version}</Badge></Group><code>{a.url}</code><code>SHA-256 {a.sha256}</code></div>)}</Fold>
      </Fold></Paper>

    </>;
  }
  function appPreferences() {
    return <><Paper withBorder className="section">
      <SettingRow label={t("uiLanguage")} id="ui-language"><NativeSelect aria-labelledby="ui-language-label" value={appSettings.language} data={[{value:"system",label:t("system")},{value:"zh-Hans",label:"简体中文"},{value:"en",label:"English"}]} disabled={blocked||appSaving} onChange={e=>void saveApp({...appSettings,language:e.currentTarget.value})}/></SettingRow>
      <SettingRow label={t("theme")} id="app-theme"><NativeSelect aria-labelledby="app-theme-label" value={appSettings.theme} data={[{value:"system",label:t("system")},{value:"light",label:t("light")},{value:"dark",label:t("dark")}]} disabled={blocked||appSaving} onChange={e=>void saveApp({...appSettings,theme:e.currentTarget.value})}/></SettingRow>
      </Paper>{coreSettings()}<Paper withBorder className="section">{updates.about}</Paper>
      <Group gap={8} justify="space-between">
        <Button type="button" variant="subtle" color="gray" leftSection={FolderIcon} disabled={blocked} onClick={()=>void openExternal("open_logs_directory")}>{t("openLogs")}</Button>
        <Button component="a" href="https://github.com/Leovikii/mpvkit" target="_blank" rel="noreferrer" onClick={e=>{if(desktop){e.preventDefault();void openExternal("open_repository");}}} variant="subtle" color="gray" aria-label={t("githubRepository")} leftSection={GithubIcon}>Leovikii</Button>
      </Group>{!logsAvailable&&<Text size="sm" c="dimmed">{t("logsUnavailable")}</Text>}
    </>;
  }
  function previewContent() {
    if (!preview) return null;

    if(preview.kind==="download")return null;
    if (preview.kind === "defaults") return <>
      <Text size="sm">{t("videoPreview")}</Text>
      {preview.data.current.map(([ext,app])=><Group justify="space-between" mt={8} key={ext}><code>{ext}</code><Text size="sm" className="path">{app||t("noDefault")}</Text></Group>)}
    </>;
    if (preview.kind === "install") {
      const data = preview.data;
      return <>
        <Text size="sm">{t(data.kind === "reapply" ? "reapplyConfigHint" : data.kind === "remove" ? "uninstallHint" : data.kind === "core" ? data.coreAction === "uninstall" ? "uninstallCoreHint" : "nativePackageHint" : data.needsCore ? "installWithCore" : "installBundleHint")}</Text>
        {data.kind!=="core"&&<Text size="sm" className="path" my="sm">{data.root}</Text>}
        {data.kind==="remove"&&report?.playerInstalled&&<Checkbox mt="md" label={t("alsoRemoveCore")} checked={removeCore} disabled={busy} onChange={e=>setRemoveCore(e.currentTarget.checked)}/>}
        {deploymentDetails(data)}
      </>;
    }
    return <><Text size="sm">{t(preview.kind==="recovery"?"recoverHint":"writeHint")}</Text><Text size="sm" className="path" my="sm">{preview.data.root}</Text>{deploymentDetails(preview.data)}</>;
  }
  function deploymentDetails(data: Deployment) {
    return <>
      {data.conflicts.length>0&&<Alert color="red">{t("conflict")}<ul>{data.conflicts.map(x=><li key={x}>{x}</li>)}</ul></Alert>}
      {data.changes.length>0&&<Fold title={t("fileChanges",{count:data.changes.length})}><ul className="changes">{data.changes.map(x=><li key={x.path}><span>{t(!x.after?"remove":!x.before?"add":"update")}</span><code>{x.path}</code></li>)}</ul></Fold>}
      {preview?.kind!=="playback"&&data.configurationDiffs.map(diff=><Fold key={diff.path} title={diff.path}>{diff.before&&<><Text size="sm">{t("beforeConfig")}</Text><pre>{diff.before}</pre></>}<Text size="sm">{t("afterConfig")}</Text><pre>{diff.after}</pre></Fold>)}
    </>;
  }
  const hasConflicts = preview && preview.kind !== "download" && preview.kind !== "defaults" && preview.data.conflicts.length > 0;
  const previewAction: Key = preview?.kind==="defaults" ? "setDefault" : preview?.kind==="install" ? preview.data.kind==="reapply" ? "reapplyConfig" : preview.data.kind==="remove" ? "uninstallAction" : preview.data.kind==="core" ? preview.data.coreAction==="uninstall" ? "uninstallAction" : preview.data.coreAction==="upgrade" ? "upgradeCore" : "install" : "install" : preview?.kind==="playback" ? "saveConfig" : "applyChanges";
  return <MantineProvider theme={theme} forceColorScheme={dark?"dark":"light"}>
    <AppShell padding={0} className="app-shell" data-material={material} data-high-contrast={environment.highContrast}>
      <AppShell.Main component="div"><main id="main-content" className="page-surface" aria-busy={busy||booting}><PageEntrance key={page}><ScrollArea className="page-scroll" scrollbars="y" type="auto" scrollbarSize={8} viewportProps={{tabIndex:0,role:"region","aria-label":t(page)}}><div className="page-padding">
        <Group className="page-heading" justify="space-between" wrap="nowrap">
          {page==="settings"&&<Tooltip label={t("back")} events={{hover:true,focus:true,touch:false}}><ActionIcon size="lg" color="gray" ref={navigationButton} type="button" variant="subtle" aria-label={t("back")} onClick={()=>go("configuration")}>{BackIcon}</ActionIcon></Tooltip>}
          <Title order={1}>{t(page)}</Title>
          {page==="configuration"&&<Button ref={navigationButton} type="button" variant="subtle" color="gray" onClick={()=>go("settings")} leftSection={SettingsIcon}>{t("settings")}</Button>}
        </Group>
        {!desktop&&<Alert mb="md">{t("webOnly")}</Alert>}
        {booting?<Text role="status">{t("loading")}</Text>:page==="configuration"?playback():appPreferences()}
        {error!=null&&!preview&&<Alert color="red" mt="md" role="alert">{failureText(error)}{action("retry",()=>void run(async()=>{if(!report)await boot();else await refresh();}))}<Fold title={t("details")}><pre>{JSON.stringify(error,null,2)}</pre></Fold>{!linux&&(error as {code?:string})?.code==="winget_missing"&&action("getWinget",()=>void invoke("open_app_installer").catch(setError))}</Alert>}
      </div></ScrollArea>{page==="configuration"&&<footer className="save-bar"><div>
        {report?.playerInstalled && <Button type="button" className="video-default" disabled={blocked} variant={videoDefault==="all"?"subtle":"default"} color={videoDefault==="all"?"green":"gray"} onClick={()=>void chooseDefaults()} leftSection={videoDefault==="all"?<span aria-hidden="true">✓</span>:undefined}>{t(videoDefault==="all"?"allDefault":videoDefault==="partial"?"partialDefault":videoDefault==="none"?"setDefault":"defaultApps")}</Button>}
        <Group gap={8} justify="flex-end">
        {report?.generation&&(!enhancementsReady||enhancementsOutdated||!report.settingsReady)&&action("repairInstallation",()=>void installOnly(),false,configBlocked)}
        {report?.generation?action("uninstall",()=>void uninstall()):action("quickInstall",()=>void installOnly(),true,configBlocked)}
        {report?.configurationInstalled&&(dirty||report.configurationModified)&&action("saveConfig",()=>void prepareSettings(),true,!configurationReady)}
      </Group></div></footer>}</PageEntrance></main></AppShell.Main>
    </AppShell>{updates.dialog}
    <Modal opened={closing} onClose={()=>setClosing(false)} title={t("exitApp")} closeButtonProps={{"aria-label":t("close")}}><Text>{t("discardDraft")}</Text><div className="dialog-actions"><Button type="button" onClick={()=>void getCurrentWindow().destroy()}>{t("discardAndClose")}</Button><Button type="button" variant="default" data-autofocus onClick={()=>setClosing(false)}>{t("cancel")}</Button></div></Modal>
    <ActionModal opened={preview!==null} onClose={dismissTask} title={t(taskTitle)} busy={busy} closeLabel={t("close")}
    footer={<>
      {completed.length>0&&<Group gap={8} mb="sm"><Text size="sm">{t("completedItems")}</Text>{completed.map(item=><Badge variant="light" key={item}>{item}</Badge>)}</Group>}
        {busy&&progress?.component&&<Badge variant="light" mb={8}>{progress.component}</Badge>}
        {busy&&<TaskProgress label={progress ? t(progress.phase === "download" ? "downloadingUpdate" : progress.phase === "verify-extract" ? "verifyingUpdate" : progress.phase === "package-manager" ? "waitingPackageManager" : progress.phase === "remove-configuration" ? "removingConfiguration" : progress.phase === "install-components" ? "installingComponents" : "preparingUpdate") : t(executing ? "executingTask" : "preparingUpdate")} percent={progress?.phase === "download" && progress.total > 0 ? Math.min(100,Math.floor(progress.received*100/progress.total)) : null} />}
        <Group justify="flex-end" gap={8}>
          {error!=null && retryPreview.current ? <Button type="button" disabled={busy} onClick={()=>void retryPreview.current?.()}>{t("prepareAgain")}</Button> : taskDone&&outcome?.stages.some(s=>!s.success) ? <Button type="button" disabled={busy} onClick={()=>void retryFailed()}>{t("prepareAgain")}</Button> : !taskDone && preview?.kind!=="download" && <Button type="button" disabled={busy||!!hasConflicts} onClick={()=>preview && void run(()=>execute(preview))}>{t(previewAction)}</Button>}
          {busy&&progress?.phase==="download" ? <Button type="button" variant="default" onClick={()=>void invoke("cancel_component_download").catch(setError)}>{t("cancel")}</Button> : <Button type="button" variant="default" data-autofocus disabled={busy} onClick={dismissTask}>{t(taskDone||error!=null?"close":"cancel")}</Button>}
        </Group>
    </>}>
    {taskDone ? <div role="status" aria-live="polite">{outcome?.stages.length ? outcome.stages.map((stage,index)=><Alert key={index} role={stage.success?"status":"alert"} color={stage.success?"green":"orange"} mb="sm" title={t(stage.name==="core"?"coreResult":"configState")}>
        {stage.unchanged ? t(stage.unchanged==="current"?"coreCurrent":"coreInstalled") : <>{t(stage.success?"done":"stageFailed")}{stage.exitCode!==null&&<Text size="sm">{t("exitCode",{code:stage.exitCode})}</Text>}{stage.output&&<Fold title={t("details")}><pre>{stage.output}</pre></Fold>}{stage.error&&<Text size="sm">{failureText(stage.error)}</Text>}{stage.name==="core"&&stage.detected!==null&&<Text size="sm">{t(stage.detected?"coreStillInstalled":"coreNotDetected")}</Text>}</>}
        </Alert>) : t(preview?.kind==="playback"?"saved":"done")}</div> : previewContent()}
      {!taskDone && taskTitle==="setDefault" && !busy && <Button type="button" variant="default" mt="md" onClick={()=>void openExternal("open_default_apps")}>{t("defaultApps")}</Button>}
      {!taskDone&&preview?.kind==="playback"&&report?.configurationModified&&<Alert color="yellow" mt="md">{t("overwriteHint")}</Alert>}
      {!taskDone&&configuration&&preview?.kind==="playback"&&<Fold title={t("viewConfig")}>
        <NativeSelect label={t("configFile")} value={selectedFile} data={configuration.files.map(f=>({value:f.path,label:f.path}))} onChange={e=>setSelectedFile(e.currentTarget.value)}/>
        {configuration.files.filter(f=>f.path===selectedFile).map(f=><div key={f.path}><Group gap={8} mt="sm"><Text size="xs" c="dimmed">{t("modifiedAt")}</Text><Text size="xs">{!f.exists?t("notInstalled"):time(f.modifiedAt)}</Text>{f.retained&&<Badge variant="light">{t("retainedFile")}</Badge>}</Group><pre className="configuration-text">{f.after}</pre>{f.before&&f.before!==f.after&&<Fold title={t("beforeConfig")}><pre>{f.before}</pre></Fold>}</div>)}
      </Fold>}

      {error!=null&&<Alert color="red" mt="md" role="alert">{failureText(error)}<Fold title={t("details")}><pre>{JSON.stringify(error,null,2)}</pre></Fold>{!linux&&(error as {code?:string})?.code==="winget_missing"&&action("getWinget",()=>void invoke("open_app_installer").catch(setError))}</Alert>}
  </ActionModal>
  </MantineProvider>;
}
