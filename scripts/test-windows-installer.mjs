// Safe page probe: no product installation, registry or user-config writes.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import {spawn, execFileSync} from 'node:child_process';
assert.equal(process.platform, 'win32');
const candidateMode = process.argv[2] === '--candidate';
if (candidateMode) {
 assert.equal(process.env.GITHUB_ACTIONS, 'true');
 assert.equal(process.env.RUNNER_ENVIRONMENT, 'github-hosted');
}
const template = fs.readFileSync('packaging/windows/installer.nsi', 'utf8').replaceAll('\r\n', '\n');
const directory = path.resolve('.local/installer-' + Date.now()); fs.mkdirSync(directory, {recursive:true});
// Match Tauri's NSIS discovery. Hosted Windows runners already provide makensis on PATH.
const directories = process.env.NSIS_PATH ? [process.env.NSIS_PATH] : process.env.PATH.split(path.delimiter);
const compiler = [...directories, path.join(process.env.LOCALAPPDATA, 'tauri/NSIS-3.13')]
  .filter(dir => path.isAbsolute(dir))
  .map(dir => path.join(dir, 'makensis.exe'))
  .find(file => fs.statSync(file, {throwIfNoEntry:false})?.isFile());
assert(compiler, 'Build the Windows bundle first or set NSIS_PATH to the NSIS directory');
console.log('NSIS compiler:', compiler);
const plugins = path.join(process.env.LOCALAPPDATA, 'tauri/NSIS-plugins/nsis_tauri_utils-0.6.1/Plugins/x86-unicode');
const write = (name, text) => fs.writeFileSync(path.join(directory, name), text);
const compile = name => execFileSync(compiler, ['/V2', '/INPUTCHARSET', 'UTF8', path.join(directory, name)], {encoding:'utf8'});
write('launcher.nsi', `Unicode true
RequestExecutionLevel user
SilentInstall silent
OutFile "${directory}\\launcher.exe"
Section
 FileOpen $0 "$EXEDIR\\launch.txt" a
 FileWrite $0 "$CMDLINE$\\r$\\n"
 FileClose $0
SectionEnd
`); compile('launcher.nsi');
const finish = template.slice(template.indexOf('; 8. Ordinary'), template.indexOf('; Uninstaller Pages'));
const strings = template.slice(template.indexOf('LangString installationComplete'), template.indexOf('Function .onInit'));
const init = template.slice(template.indexOf('Function .onInit'), template.indexOf('  !if "${DISPLAYLANGUAGESELECTOR}'));
const success = template.slice(template.indexOf('Function .onInstSuccess'), template.indexOf('Function un.onInit'));
write('probe.nsi', `Unicode true
RequestExecutionLevel user
!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!addplugindir "${plugins}"
!define MAINBINARYNAME "launcher"
Name "MpvKit installer probe"
OutFile "${directory}\\probe.exe"
Var PassiveMode
Var InstallerArgs
Var LaunchArgs
Var ShowFinishPage
Var NoShortcutMode
Var UpdateMode
!insertmacro MUI_PAGE_INSTFILES
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ProbeFinished
${finish}
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"
${strings}
${init}
 StrCpy $INSTDIR "$EXEDIR"
 \${GetOptions} $CMDLINE "/EN" $R0
 \${IfNot} \${Errors}
   StrCpy $LANGUAGE \${LANG_ENGLISH}
 \${EndIf}
 \${GetOptions} $CMDLINE "/ZH" $R0
 \${IfNot} \${Errors}
   StrCpy $LANGUAGE \${LANG_SIMPCHINESE}
 \${EndIf}
FunctionEnd
Function ProbeFinished
 FileOpen $0 "$EXEDIR\\page.txt" w
 SendMessage $mui.FinishPage.Run \${BM_GETCHECK} 0 0 $1
 FileWrite $0 "$LANGUAGE,$1"
 FileClose $0
FunctionEnd
Section
 \${GetOptions} $CMDLINE "/FAIL" $R0
 \${IfNot} \${Errors}
   Abort
 \${EndIf}
 SetAutoClose true
SectionEnd
${success}
`);
compile('probe.nsi');
const sleep = ms => new Promise(r => setTimeout(r, ms));
async function wait(check, label, timeout=5000) {
 const deadline=Date.now()+timeout;
 while(Date.now()<deadline){if(await check())return;await sleep(50);}
 assert.fail(label);
}
function controls(pid, action='read', image=path.join(directory,'probe.exe')) {
 const script = `$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
Add-Type -TypeDefinition '
using System;using System.Text;using System.Runtime.InteropServices;
public class Probe {
 public delegate bool EnumProc(IntPtr h,IntPtr p);
 [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f,IntPtr p);
 [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr h,EnumProc f,IntPtr p);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
}'
$process=Get-Process -Id ${pid}
if($process.Path -ine '${image.replaceAll("'","''")}'){throw 'Unexpected installer image'}
$windows=[Collections.Generic.List[object]]::new()
[Probe]::EnumWindows({param($h,$p) $owner=0;[void][Probe]::GetWindowThreadProcessId($h,[ref]$owner);if($owner -eq ${pid}){
 [Probe]::EnumChildWindows($h,{param($c,$unused) $s=[Text.StringBuilder]::new(512);[void][Probe]::GetWindowText($c,$s,512);$windows.Add(@{handle=$c.ToInt64();id=[Probe]::GetDlgCtrlID($c);text=$s.ToString()});return $true},[IntPtr]::Zero)|Out-Null
};return $true},[IntPtr]::Zero)|Out-Null
${action==='uncheck'?`$check=$windows|Where-Object {$_.text -match '启动 MpvKit|Launch MpvKit'}|Select-Object -First 1;if(!$check){throw 'Missing checkbox'};[void][Probe]::SendMessage([IntPtr]$check.handle,0xF1,[IntPtr]::Zero,[IntPtr]::Zero)`:''}
${action==='finish'?`$button=$windows|Where-Object id -eq 1|Select-Object -First 1;if(!$button){throw 'Missing Finish button'};[void][Probe]::SendMessage([IntPtr]$button.handle,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)`:''}
ConvertTo-Json -InputObject @($windows.ToArray()) -Compress
`;
 return JSON.parse(execFileSync('powershell.exe', ['-NoProfile','-OutputFormat','Text','-EncodedCommand',Buffer.from(script,'utf16le').toString('base64')], {encoding:'utf8'}));
}
const results=[];
for (const {args,launch,interactive,unchecked,failed} of [
 {args:['/ZH'],launch:true,interactive:true}, {args:['/EN'],launch:false,interactive:true,unchecked:true},
 {args:['/P'],launch:false}, {args:['/UPDATE','/P','/R','/ARGS','fixture-argument'],launch:true},
 {args:['/S'],launch:false}, {args:['/S','/R'],launch:true}, {args:['/FAIL'],launch:false,failed:true},
]) {
 for (const name of ['launch.txt','page.txt']) fs.rmSync(path.join(directory,name),{force:true});
 const child=spawn(path.join(directory,'probe.exe'),args,{stdio:'ignore',windowsHide:!interactive});
 try {
  if (interactive) {
   await wait(()=>fs.existsSync(path.join(directory,'page.txt')),'finish page');
   assert.equal(fs.readFileSync(path.join(directory,'page.txt'),'utf8'),args.includes('/EN')?'1033,1':'2052,1');
   assert(!fs.existsSync(path.join(directory,'launch.txt')),'no launch before Finish');
   const buttons=controls(child.pid); assert(buttons.some(b=>b.text.includes(args.includes('/EN')?'Launch MpvKit':'启动 MpvKit')));
   assert(buttons.some(b=>b.text===(args.includes('/EN')?'Installation complete':'安装完成')));
   if (unchecked) controls(child.pid,'uncheck'); controls(child.pid,'finish');
  }
  if (failed) { await sleep(700); assert(!fs.existsSync(path.join(directory,'page.txt'))); child.kill(); }
  else await wait(()=>child.exitCode!==null,'probe exits');
  if (launch) {
   await wait(()=>fs.existsSync(path.join(directory,'launch.txt')),'single launch'); await sleep(200);
   const lines=fs.readFileSync(path.join(directory,'launch.txt'),'utf8').trim().split(/\r?\n/); assert.equal(lines.length,1);
   if(args.includes('/UPDATE')) assert(lines[0].includes('fixture-argument'));
  } else { await sleep(200); assert(!fs.existsSync(path.join(directory,'launch.txt'))); }
  if (!interactive) assert(!fs.existsSync(path.join(directory,'page.txt')),'no finish page');
  results.push({args,passed:true});
 } finally { if(child.exitCode===null) child.kill(); }
}
write('result.json',JSON.stringify({passed:true,results},null,2));console.log('NSIS page probe passed: '+directory);

if (candidateMode) {
 const version=JSON.parse(fs.readFileSync('package.json','utf8')).version;
 const candidate=path.resolve(`.local/release/MpvKit_${version}_x64-setup.exe`);
 const installRoot=path.join(process.env.LOCALAPPDATA,'Programs','MpvKit');
 const executable=path.join(installRoot,'mpvkit.exe');
 const uninstall=path.join(installRoot,'uninstall.exe');
 const fingerprint=file=>createHash('sha256').update(fs.readFileSync(file)).digest('hex');
 const start=(image,args=[])=>spawn(image,args,{stdio:'ignore',windowsHide:args.includes('/S')});
 async function finish(child,label) {
  await wait(()=>child.exitCode!==null||child.signalCode!==null,label,90000);
  assert.equal(child.exitCode,0,label);
 }
 const appProcesses=()=>{
  const script=`Get-Process mpvkit -ErrorAction SilentlyContinue | Where-Object Path -EQ '${executable.replaceAll("'","''")}' | Select-Object -ExpandProperty Id; exit 0`;
  return execFileSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',script],{encoding:'utf8'})
   .trim().split(/\s+/).filter(Boolean).map(Number);
 };
 const stopApp=async()=>{
  for(const id of appProcesses()){
   try{process.kill(id);}catch(error){if(error.code!=='ESRCH')throw error;}
  }
  await wait(()=>appProcesses().length===0,'installed process exits');
 };
 const removed=()=>!fs.existsSync(executable)&&!fs.existsSync(uninstall)&&
  execFileSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',
   "Test-Path -LiteralPath 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MpvKit'"],{encoding:'utf8'}).trim()==='False';
 assert(!fs.existsSync(installRoot),'candidate tests need a clean hosted runner');
 assert(fs.existsSync(candidate+'.sig'),'updater signature is required');
 const fresh=start(candidate);
 try {
  await wait(()=>fresh.exitCode===null&&controls(fresh.pid,'read',candidate).some(item=>/启动 MpvKit|Launch MpvKit/.test(item.text)),
   'ordinary installer reaches Finish',90000);
  assert.deepEqual(appProcesses(),[]);
  controls(fresh.pid,'finish',candidate);
  await finish(fresh,'ordinary install');
  await wait(()=>appProcesses().length===1,'Finish launches MpvKit once',45000);
  const expected=fingerprint(executable);
  await stopApp();
  await finish(start(candidate,['/S']),'silent reinstall');
  assert.equal(fingerprint(executable),expected);
  assert.deepEqual(appProcesses(),[]);
  await finish(start(uninstall,['/S']),'first uninstall');
  await wait(removed,'first uninstall removes files and registration',30000);
  for(const [baseline,digest] of [
   ['0.2.0','17c22fdfab547b43c412892a59451c416707e50bb5ad277433c1e1a622c4bc9e'],
   ['0.2.1','73f35bb93284082c1ae69c411e714c85a6ba6b4e68560d40700fb1caead46596'],
  ]) {
   const file='MpvKit_'+baseline+'_x64-setup.exe',previous=path.join(directory,file);
   execFileSync('curl.exe',['--fail','--silent','--show-error','--location','--max-time','90','--output',previous,
    'https://github.com/Leovikii/mpvkit/releases/download/v'+baseline+'/'+file]);
   assert.equal(fingerprint(previous),digest);
   await finish(start(previous,['/S']),'install previous release');
   assert.notEqual(fingerprint(executable),expected);
   const old=start(executable);
   await wait(()=>appProcesses().includes(old.pid),'previous app starts',45000);
   await finish(start(candidate,['/UPDATE','/P','/R']),'updater-mode install');
   await wait(()=>{const running=appProcesses();return running.length===1&&!running.includes(old.pid);},'updater restarts once',45000);
   assert.equal(fingerprint(executable),expected);
   console.log('PASS: signed NSIS fresh install, Finish launch, reinstall, cross-version updater mode and restart from '+baseline);
   await stopApp();
   await finish(start(uninstall,['/S']),'uninstall after upgrade');
   await wait(removed,'clean after upgrade',30000);
  }
 } finally {
  if(fresh.exitCode===null&&fresh.signalCode===null)fresh.kill();
  await stopApp();
  if(fs.existsSync(uninstall))await finish(start(uninstall,['/S']),'candidate uninstall');
  await wait(removed,'candidate uninstall removes files and registration',30000);
 }
}
