// Render the actual product UI against isolated in-memory IPC fixtures.
import { createRoot } from 'react-dom/client';
import { useState } from 'react';
import { MantineProvider, Group, NativeSelect, Text } from '@mantine/core';
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { emit } from '@tauri-apps/api/event';
import { defaultSettings, defaultAppSettings } from '../../src/types';
import { sampleFiles } from './sample-config';
import pkg from '../../package.json';
import './preview.css';
const params = new URLSearchParams(location.search);
const linux = params.get('updates') === 'linux';
const assets = [{id:'uosc',version:'5.13.0'},{id:'thumbfast',version:'3b02f84d6f1fd2fd94110357e06b989883420a8c'},{id:'subtitle-font',version:'1.530'}].map(asset=>({...asset,size:100,url:'https://example.invalid/'+asset.id,sha256:'0'.repeat(64)}));
const clone = value => structuredClone(value);
const files = (settings,language=configured?installedLanguage:preferences.language) => sampleFiles({...settings,quality:settings.profile,language});
const pause = () => new Promise(resolve=>setTimeout(resolve,180));
let preferences, settings, installedLanguage, installed, configured, core, scenario, pending, cancelled, modified, fileTime, presetStatus;
let appearance = {dark:false,highContrast:false,material:false};
const counts = {languages:0,appInstalls:0,prepare:0,downloads:0,confirm:0,writes:0,coreLaunches:0,corePreviews:0,removalPreviews:0};
function reset(value) {
  scenario=value; presetStatus=value==='preset-newer'?'newer':value==='preset-update'?'outdated':null; pending=null; cancelled=false; modified=value==='conflict';
  installedLanguage='zh-Hans';
  preferences={...defaultAppSettings,language:'zh-Hans'}; settings=clone(defaultSettings);
  core=value!=='no-core'; configured=['ready','conflict','config-error','preset-update','preset-newer'].includes(value);
  installed=Object.fromEntries(assets.map(asset=>[asset.id, {version:['fresh','no-core','download-error'].includes(value)?null:asset.version,ready:!['fresh','no-core','download-error'].includes(value)&&!(value==='broken'&&asset.id==='uosc')&&!(value==='partial'&&asset.id!=='uosc')} ]));
  if(value==='update')installed.uosc.version='5.12.0';
  fileTime=configured?Date.parse('2026-10-28T10:00:00Z'):null;
  counts.prepare=0;counts.downloads=0;counts.confirm=0;counts.writes=0;counts.coreLaunches=0;counts.corePreviews=0;counts.removalPreviews=0;
}
reset('fresh');
const report = () => ({root:'/example/config/mpv',playerDirectory:linux?'/usr/bin':'C:/Program Files/MPV Player',configDirectory:'/example/config/mpv',configDirectorySource:'Example',generation:Object.values(installed).some(item=>item.version)?'example':null,components:[{id:'mpv',version:core?'mpv 0.41.0':null,ready:core,issues:[]},...assets.map(asset=>({id:asset.id,...installed[asset.id],issues:[]}))],playerReady:core,playerInstalled:core,componentsReady:core&&Object.values(installed).every(item=>item.ready),settingsReady:configured,configurationInstalled:configured,presetStatus,configurationModified:modified,configModifiedAt:fileTime,recoveryRequired:false,issues:[],rootExists:true,configDirectoryExists:true});
const deployment = paths => ({id:crypto.randomUUID(),root:'/example/config/mpv',conflicts:[],configurationDiffs:[],noChanges:false,changes:paths.map(path=>({path,before:configured?'old':null,after:'new'}))});
async function stream(channel, action) {
  const id=channel.id;let index=0;
  const send=message=>window.__TAURI_INTERNALS__.runCallback(id,{index:index++,message});
  try{return await action(send);} finally{window.__TAURI_INTERNALS__.runCallback(id,{index,end:true});}
}
window.isTauri=true;
mockWindows('main');
mockIPC(async (command,args={})=>{
  if(command==='video_default')return window.__preview.video;
  if(command==='preview_video_defaults'){
    pending={kind:'defaults'};
    return {id:'video',current:['.mp4','.mkv','.webm','.avi','.mov','.mpeg'].map(ext=>[ext,ext==='.mp4'?'other.desktop':'mpv.desktop'])};
  }
  if(command==='setup_status')return clone(report());
  if(command==='read_app_settings')return clone(preferences);
  if(command==='save_app_settings'){preferences=clone(args.settings);return clone(preferences);}
  if(command==='desktop_environment'&&!args.themeOnly)counts.languages++;
  if(command==='desktop_environment')return {languages:args.themeOnly?[]:['zh-CN'],dark:appearance.dark,highContrast:appearance.highContrast,materialAllowed:false};
  if(command==='apply_appearance')return clone(appearance);
  if(command==='app_information')return {version:pkg.version,license:'GPL-3.0-or-later',repository:'https://github.com/Leovikii/mpvkit',platform:linux?'linux':'windows'};
  if(command==='component_sources')return assets;
  if(command==='read_settings')return clone(settings);
  if(presetStatus==='newer'&&['preview_settings','preview_install'].includes(command))throw {code:'newer_preset'};
  if(command==='preview_settings'){
    if(!report().componentsReady)throw {code:'components_required'};
    pending={kind:'configuration',settings:clone(args.settings)};
    return [deployment(Object.keys(files(args.settings))),{files:Object.entries(files(args.settings)).map(([path,after])=>({path,after,before:configured?files(settings)[path]:'',modifiedAt:fileTime,retained:configured&&files(settings)[path]===after,exists:configured}))}];
  }
  if(command==='log_problem')return;
  if(command==='logs_available')return true;
  if(command==='preview_core'){counts.corePreviews++;pending={kind:'core',action:args.action};return {...deployment([]),kind:'core',coreAction:args.action,needsCore:false};}
  if(command==='preview_removal'){counts.removalPreviews++;pending={kind:'remove'};return {...deployment(['mpv.conf','scripts/uosc/main.lua','watch_later/resume']),kind:'remove',coreAction:null,needsCore:false};}
  if(command==='preview_install'){
    if(window.__preview.wingetMissing)throw {code:"winget_missing"};
    counts.prepare++;cancelled=false;
    const selected=assets.filter(asset=>!installed[asset.id].ready||installed[asset.id].version!==asset.version).map(asset=>asset.id);
    pending={kind:'installation',components:selected,settings:clone(args.settings),language:!configured||args.reapply?args.language:installedLanguage};
    return {...deployment([...selected.map(id=>'scripts/'+id+'.lua'),'mpv.conf']),kind:args.reapply?'reapply':'install',needsCore:!core,coreAction:core?null:'install'};
  }
  if(command==='cancel_component_download'){cancelled=true;return;}
  if(command==='discard_deployment'){pending=null;return;}
  if(command==='preview_recovery'){pending={kind:'recovery'};return deployment(['scripts/uosc/main.lua']);}
  if(command==='apply_deployment'){
    counts.confirm++;const operation=pending;if(!operation)throw {code:'stale_preview'};
    if(window.__preview.stale)throw {code:'stale_preview'};
    if(operation.kind==='defaults'){
      if(window.__preview.videoFailure)throw {code:'video_defaults'};
      window.__preview.video='all';pending=null;return {stages:[]};
    }
    return stream(args.onProgress,async send=>{
      const stages=[];
      const native=action=>{counts.coreLaunches++;if(action==='upgrade'&&window.__preview.coreCurrent)return {name:'core',success:true,unchanged:'current',exitCode:-1978335189,detected:true};const success=!window.__preview.coreFailure;if(success)core=action!=='uninstall';return {name:'core',success,exitCode:success?0:1,error:null,detected:core};};
      if(operation.kind==='core'){send({component:'mpv',phase:'package-manager',received:0,total:0});await pause();stages.push(native(operation.action));}
      else if(operation.kind==='remove'){
        if(args.removeCore)stages.push(native('uninstall'));
        const success=!window.__preview.cleanupFailure;
        if(success){for(const id of Object.keys(installed))installed[id]={version:null,ready:false};configured=false;}
        stages.push({name:'configuration',success,exitCode:null,error:success?null:{code:'remove_partial',message:'Example cleanup failure'},detected:null});
      }
      else if(operation.kind==='installation'){
        cancelled=false;
        if(!core){send({component:'mpv',phase:'package-manager',received:0,total:0});await pause();const stage=native('install');stages.push(stage);if(!stage.success){pending=null;return {stages};}}

        for(const id of operation.components){counts.downloads++;for(const received of [0,42,100]){send({component:id,phase:'download',received,total:100});await pause();if(cancelled)throw {code:'cancelled'};}send({component:id,phase:'verify-extract',received:100,total:100});}
        if(scenario==='download-error')throw {code:'download_failed'};
        send({component:operation.components.join(', '),phase:'install-components',received:0,total:0});await pause();
        if(window.__preview.partial){window.__preview.partial=false;stages.push({name:'configuration',success:false,exitCode:null,error:{code:'write_failed',message:'Example write failure'},detected:null});pending=null;return {stages};}
        for(const id of operation.components)installed[id]={version:assets.find(asset=>asset.id===id).version,ready:true};
        installedLanguage=operation.language;settings=operation.settings;configured=true;presetStatus=null;modified=false;fileTime=Date.now();
        stages.push({name:'configuration',success:true,exitCode:null,error:null,detected:null});
      }else if(operation.kind==='configuration'){
        await pause();if(scenario==='config-error'){scenario='core';throw {code:'write_failed',message:'Example write failure'};}
        settings=operation.settings;configured=true;modified=false;fileTime=Date.now();
      }
      counts.writes++;pending=null;return {stages};
    });
  }
  if(window.__preview.hold && (command.startsWith('open_')||command==='check_app_update'))await new Promise(resolve=>window.__preview.resume=resolve);
  if(command==='check_app_update')return args.preview||window.__preview.autoUpdate?{status:'available',update:{id:'example',version:'0.2.3',notes:'# Example release notes / 更新日志示例\n## Changes\n- **MPV** `mpv.conf`\n- <img src=x>\n\n'+'Update details\n'.repeat(30),date:'2026-12-07T00:00:00Z',method:linux?'pacman':'installer'}}:{status:'noRelease',update:null};
  if(command==='prepare_app_update'||command==='install_app_update')return stream(args.onProgress,async send=>{
    if(command==='prepare_app_update'){
      for(const percent of [0,42,100]){send({phase:'download',percent:params.has('updateUnknown')?null:percent});await pause();}
      if(params.get('updateFailure')==='download')throw {code:'update_download'};
      send({phase:'verify',percent:null});await pause();if(params.get('updateFailure')==='verify')throw {code:'update_metadata'};
      return {id:'example',changes:[linux?'mpvkit-bin 0.2.3-1 (x86_64)':'MpvKit x64']};
    }
    counts.appInstalls++;send({phase:'install',percent:null});await pause();
    if(params.get('updateFailure')==='cancel')throw {code:'update_authorization_cancelled'};
    if(params.get('updateFailure')==='install')throw {code:'update_install'};
  });
  if(command==='open_app_installer'){window.__preview.storeOpened=true;return;}
  if(command==='discard_app_update'||command.startsWith('open_'))return;
  throw Error('Unexpected preview command: '+command);
},{shouldMockEvents:true});
window.__preview={video:"none",counts,report,completeCore(action){core=action!=='uninstall';window.dispatchEvent(new Event('focus'));},setAppearance(dark,notify){appearance={...appearance,dark};if(notify)return emit('appearance-changed',clone(appearance));},stale:false,partial:false,coreFailure:false,cleanupFailure:false};
const {App}=await import('../../src/App');
function Preview(){
  const [value,setValue]=useState('fresh');const [revision,setRevision]=useState(0);
  return <><MantineProvider><Group className="preview-tools" gap={8}><Text size="xs">{pkg.version}</Text><Text size="xs">模拟操作 / Simulated actions</Text><NativeSelect aria-label="预览场景 / Scenario" value={value} onChange={event=>{reset(event.currentTarget.value);setValue(event.currentTarget.value);setRevision(index=>index+1);}} data={[
    ['fresh','仅核心 / Core only'],['no-core','全未安装 / Empty installation'],['partial','部分组件 / Partial'],['core','等待配置 / Components ready'],['ready','配置已保存 / Configured'],['preset-newer','较新预设 / Newer preset'],['preset-update','预设更新 / Preset updated'],['broken','组件损坏 / Damaged'],['conflict','配置手改 / Manual edits'],['download-error','下载失败 / Download failure'],['config-error','保存失败 / Save failure'],['update','有更新 / Updates']
  ].map(([value,label])=>({value,label}))}/></Group></MantineProvider><App key={revision}/></>;
}
createRoot(document.getElementById('root')).render(<Preview/>);
