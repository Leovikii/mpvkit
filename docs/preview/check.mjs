// Actual two-page UI with in-memory IPC; package and filesystem writes remain simulated.
import assert from 'node:assert/strict';
import { chromium } from 'playwright';
import { pathToFileURL, fileURLToPath } from 'node:url';
import path from 'node:path';
const output=fileURLToPath(new URL('../../.local/ui-preview/',import.meta.url));
const browser=await chromium.launch({...(process.env.MPVKIT_BROWSER?{executablePath:process.env.MPVKIT_BROWSER}:{channel:'msedge'}),headless:true});
try {
 const page=await browser.newPage({viewport:{width:560,height:760},reducedMotion:'reduce'});
 await page.clock.install();
 page.setDefaultTimeout(15000);
 const errors=[],requests=[];
 page.on('pageerror',e=>errors.push(e.message));page.on('request',r=>{if(/^https?:/.test(r.url()))requests.push(r.url());});
 await page.goto(pathToFileURL(path.join(output,'preview.html')).href);
 const button=name=>page.getByRole('button',{name,exact:true}),dialog=page.getByRole('dialog');
 const viewport=page.locator('.page-scroll .mantine-ScrollArea-viewport');
 const buttonTextSafe=async()=>assert.deepEqual(await page.locator('.mantine-Button-root:visible').evaluateAll(buttons=>buttons.flatMap(button=>{
  const label=button.querySelector('.mantine-Button-label');if(!label?.textContent.trim())return [];
  const range=document.createRange();range.selectNodeContents(label);
  const text=range.getBoundingClientRect(),box=label.getBoundingClientRect(),root=button.getBoundingClientRect();
  return text.top>=box.top-0.5&&text.bottom<=box.bottom+0.5&&text.top-root.top>=4&&root.bottom-text.bottom>=4&&text.left-root.left>=4&&root.right-text.right>=4&&Math.abs(box.top+box.bottom-root.top-root.bottom)<=1
   ? [] : [{text:label.textContent,label:box.toJSON(),glyph:text.toJSON(),button:root.toJSON()}];
 })) ,[],'button glyphs fit their label with at least 4px edge clearance');
 const scenario=async value=>{await page.getByLabel('预览场景 / Scenario').selectOption(value);await page.locator('main[aria-busy=false]').waitFor();};
 const confirm=async name=>{await dialog.locator('.task-footer').getByRole('button',{name,exact:true}).click();};
 const close=async()=>{await confirm('关闭');await dialog.waitFor({state:'hidden'});};
 const alignedControls=async()=>assert(await page.locator('.setting-row:visible').evaluateAll(rows=>rows.length>0&&rows.every(row=>{
  const control=row.querySelector('.row-control');if(!control)return true;
  const style=getComputedStyle(row),edge=row.getBoundingClientRect().right-parseFloat(style.paddingRight)-parseFloat(style.borderRightWidth);
  return Math.abs(control.getBoundingClientRect().right-edge)<2;
 })),'row controls must share the right edge, including wrapped rows');
 await page.locator('main[aria-busy=false]').waitFor();
 await page.evaluate(()=>__preview.setAppearance(true,true));
 await page.locator('html[data-mantine-color-scheme=dark]').waitFor();
 const checkPrimary=async (target,dark=true)=>{
  const colors=()=>target.evaluate(e=>[getComputedStyle(e).color,getComputedStyle(e).backgroundColor]);
  const foreground=dark?'rgb(30, 30, 46)':'rgb(255, 255, 255)';
  await page.mouse.move(0,0);
  await target.waitFor();
  assert.deepEqual(await colors(),[foreground,dark?'rgb(203, 166, 247)':'rgb(136, 57, 239)']);
  await target.hover();
  assert.deepEqual(await colors(),[foreground,dark?'rgb(218, 190, 250)':'rgb(117, 40, 215)']);
  await page.mouse.move(0,0);
 };
 await checkPrimary(button('一键安装'));
 await page.screenshot({path:path.join(output,'install-dark.png')});
 await button('一键安装').click();await checkPrimary(dialog.getByRole('button',{name:'安装',exact:true}));
 await confirm('取消');await dialog.waitFor({state:'hidden'});
 await scenario('ready');
 await page.evaluate(()=>__preview.setAppearance(true,true));
 const association=async(value,label)=>{
  await page.evaluate(v=>{__preview.video=v;window.dispatchEvent(new Event('focus'));},value);
  await button(label).waitFor();
 };
 await association('all','已是默认播放器');
 await association('partial','部分格式已关联');
 await association(null,'默认应用设置');
 await association('none','设为默认播放器');
 const footer=page.locator('.save-bar');
 assert.doesNotMatch(await footer.innerText(),/已保存/);
 assert.equal((await button('设为默认播放器').boundingBox()).y,(await button('一键卸载').boundingBox()).y);
 const stable=async(target,check=false)=>{
  const first=page.locator('.page-heading + *').first(),last=page.locator('.setting-row').last();
  const positions=()=>Promise.all([first,last].map(row=>row.evaluate(e=>e.offsetTop)));
  const before=await positions();
  await page.evaluate(()=>{__preview.hold=true;__preview.resume=null;});
  await target.evaluate(e=>e.click());
  await page.waitForFunction(()=>!!__preview.resume);
  if(check)await page.getByRole('status').filter({hasText:'正在检查'}).waitFor();
  await page.waitForTimeout(80);
  assert.deepEqual(await positions(),before);
  assert.equal(await page.locator('main').getAttribute('aria-busy'),'false');
  assert(check||await target.isEnabled());
  await page.evaluate(()=>{__preview.hold=false;__preview.resume();});
  if(check)await button('检查更新').waitFor();
  assert.deepEqual(await positions(),before);
 };
 await stable(button('设为默认播放器'));
 await button('高级选项').click();await button('打开').waitFor();await stable(button('打开'));
 await button('一键卸载').click();await dialog.getByRole('checkbox').check();
 assert.equal(await dialog.locator('.mantine-Checkbox-icon').evaluate(e=>getComputedStyle(e).color),'rgb(30, 30, 46)');
 await confirm('取消');await dialog.waitFor({state:'hidden'});
 await button('设置').click();
 await stable(button('打开日志文件夹'));await stable(page.getByRole('link',{name:'在 GitHub 查看 MpvKit 仓库'}));
 await stable(button('检查更新'),true);
 await page.evaluate(()=>__preview.coreCurrent=true);await button('更新').click();
 await dialog.getByText('MPV 已是最新版本，无需更新。',{exact:false}).waitFor();
 assert.doesNotMatch(await dialog.innerText(),/未完成|退出码|重新准备/);
 assert.equal(await dialog.getByRole('alert').count(),0);
 const surface=async(color)=>assert.equal(await dialog.locator('.mantine-Alert-root').first().evaluate(e=>getComputedStyle(e).backgroundColor),color);
 await surface('rgba(166, 227, 161, 0.14)');await close();
 await page.evaluate(()=>{__preview.coreCurrent=false;__preview.coreFailure=true;});
 await button('更新').click();await dialog.getByRole('alert').waitFor();await surface('rgba(250, 179, 135, 0.14)');await close();
 await page.evaluate(()=>__preview.coreFailure=false);
 await button('返回').click();await scenario('no-core');assert.equal(await page.locator('.video-default').count(),0);
 await scenario('fresh');await page.evaluate(()=>__preview.setAppearance(true,true));
 await page.evaluate(()=>__preview.setAppearance(false,false));
 const reads=await page.evaluate(()=>__preview.counts.languages);
 await page.clock.fastForward(15000);
 assert.equal(await page.evaluate(()=>__preview.counts.languages),reads);
 await page.evaluate(()=>window.dispatchEvent(new Event('focus')));
 assert.equal(await page.evaluate(()=>__preview.counts.languages),reads+1);
 await page.locator('html[data-mantine-color-scheme=light]').waitFor();
 await checkPrimary(button('一键安装'),false);
 assert.equal(await page.getByLabel('HDR 输出',{exact:true}).count(),0);assert.equal(await page.getByLabel('自动连播',{exact:true}).count(),0);assert.equal(await page.getByLabel('全部播放结束后',{exact:true}).count(),0);
 assert.equal(await page.locator('.sidebar').count(),0);assert(await page.getByLabel('画质',{exact:true}).isEnabled());
 await page.getByLabel('画质',{exact:true}).selectOption('high-quality');
 await button('设置').click();assert.equal(await page.locator('input[type=text]').count(),0);
 assert.equal(await page.getByText('Copyright & license',{exact:true}).count(),0);assert.equal(await page.getByText('github.com/Leovikii/mpvkit',{exact:true}).count(),0);
 assert.equal(await page.getByRole('link',{name:'在 GitHub 查看 MpvKit 仓库'}).getAttribute('href'),'https://github.com/Leovikii/mpvkit');
 await button('返回').click();assert.equal(await page.getByLabel('画质',{exact:true}).inputValue(),'high-quality');
 await button('一键安装').click();await dialog.locator('.changes').waitFor({state:'attached'});
 assert.equal((await page.evaluate(()=>__preview.counts)).downloads,0,'preview must not download');assert.equal((await page.evaluate(()=>__preview.counts)).writes,0);await confirm('取消');await dialog.waitFor({state:'hidden'});
 await button('一键安装').click();await dialog.locator('.changes').waitFor({state:'attached'});await confirm('安装');await dialog.getByText('操作完成。',{exact:false}).first().waitFor();await close();
 assert((await page.evaluate(()=>__preview.report())).settingsReady);
 await page.getByLabel('画质',{exact:true}).selectOption('balanced');await button('保存配置').click();await dialog.getByRole('button',{name:'查看配置文件内容'}).waitFor();assert(await dialog.locator('.configuration-text').isHidden());await button('查看配置文件内容').click();await dialog.locator('.configuration-text').waitFor();await confirm('保存配置');await dialog.getByText('已保存',{exact:true}).waitFor();await close();assert.doesNotMatch(await footer.innerText(),/已保存/);
 await scenario('no-core');await button('一键安装').click();await dialog.getByText('未找到 MPV，将先安装 MPV，再安装播放配置。',{exact:true}).waitFor();
 const same=await dialog.elementHandle();assert.equal((await page.evaluate(()=>__preview.counts)).coreLaunches,0);
 await dialog.locator('.task-footer').getByRole('button',{name:'安装',exact:true}).evaluate(e=>{e.click();e.click();});
 await dialog.getByText('操作完成。',{exact:true}).first().waitFor();assert(await same.evaluate(e=>e.isConnected));assert.equal((await page.evaluate(()=>__preview.counts)).confirm,1);await close();
 const state=await page.evaluate(()=>__preview.report());assert(state.settingsReady&&state.componentsReady);
 await button('一键卸载').click();await dialog.getByRole('checkbox',{name:'同时卸载 MPV',exact:true}).waitFor();assert(!await dialog.getByRole('checkbox').isChecked());
 await dialog.getByRole('checkbox').check();await confirm('卸载');await dialog.getByText('操作完成。',{exact:true}).first().waitFor();await close();assert(!(await page.evaluate(()=>__preview.report())).playerInstalled);
 await scenario('no-core');await page.getByLabel('画质',{exact:true}).selectOption('high-quality');
 await page.evaluate(()=>__preview.coreFailure=true);await button('一键安装').click();await dialog.locator('.changes').waitFor({state:'attached'});await confirm('安装');await dialog.getByText('未完成',{exact:false}).first().waitFor();
 assert(!(await page.evaluate(()=>__preview.report())).settingsReady);await close();assert.equal(await page.getByLabel('画质',{exact:true}).inputValue(),'high-quality');
 await page.evaluate(()=>__preview.coreFailure=false);
 await scenario('ready');await page.evaluate(()=>__preview.coreFailure=true);await button('一键卸载').click();await dialog.getByRole('checkbox').check();await confirm('卸载');await dialog.getByText('未完成',{exact:false}).first().waitFor();
 assert(!(await page.evaluate(()=>__preview.report())).settingsReady);assert((await page.evaluate(()=>__preview.report())).playerInstalled);
 await page.evaluate(()=>__preview.coreFailure=false);await confirm('重新准备');await dialog.getByText('通过系统包管理器卸载 MPV',{exact:false}).waitFor();await confirm('卸载');await dialog.getByText('操作完成。',{exact:false}).first().waitFor();await close();
 assert.equal((await page.evaluate(()=>__preview.counts)).removalPreviews,1);assert.equal((await page.evaluate(()=>__preview.counts)).corePreviews,1);
 await scenario('ready');await page.evaluate(()=>__preview.cleanupFailure=true);await button('一键卸载').click();await dialog.getByRole('checkbox').check();await confirm('卸载');await dialog.getByText('未完成',{exact:false}).first().waitFor();
 assert(!(await page.evaluate(()=>__preview.report())).playerInstalled);await page.evaluate(()=>__preview.cleanupFailure=false);await confirm('重新准备');await dialog.locator('.changes').waitFor({state:'attached'});assert.equal(await dialog.getByRole('checkbox').count(),0);await confirm('卸载');await dialog.getByText('操作完成。',{exact:false}).first().waitFor();await close();
 assert.equal((await page.evaluate(()=>__preview.counts)).coreLaunches,1);
 await scenario('config-error');await page.getByLabel('画质',{exact:true}).selectOption('high-quality');await button('保存配置').click();await dialog.getByRole('button',{name:'查看配置文件内容'}).waitFor();assert(await dialog.locator('.configuration-text').isHidden());await confirm('保存配置');await dialog.getByRole('button',{name:'重新准备',exact:true}).waitFor();assert(await dialog.getByRole('alert').isVisible());assert.equal(await dialog.getByRole('button',{name:'重试',exact:true}).count(),0);await confirm('关闭');assert.equal(await page.getByLabel('画质',{exact:true}).inputValue(),'high-quality');
 await scenario('fresh');await button('一键安装').click();await dialog.locator('.changes').waitFor({state:'attached'});assert.equal((await page.evaluate(()=>__preview.counts)).downloads,0);
 await confirm('安装');await dialog.getByRole('button',{name:'取消',exact:true}).click();await dialog.getByRole('button',{name:'重新准备',exact:true}).waitFor();assert.equal((await page.evaluate(()=>__preview.counts)).writes,0);await close();
 await scenario('no-core');await button('设置').click();await button('安装').waitFor();
 assert.deepEqual(await page.locator('[data-component=mpv] button').allTextContents(),['安装']);
 for(const name of ['安装','更新']){
  await button(name).evaluate(e=>{e.click();e.click();});
  await dialog.getByText('操作完成。',{exact:false}).first().waitFor();await close();
 }
 await button('卸载').click();await dialog.getByText('通过系统包管理器卸载 MPV',{exact:false}).waitFor();
 assert.equal(await page.evaluate(()=>__preview.counts.coreLaunches),2);
 await confirm('取消');await dialog.waitFor({state:'hidden'});
 await scenario('preset-update');
 await page.getByRole('status').getByText('预设已更新',{exact:true}).waitFor();
 assert.equal(await dialog.count(),0,'preset notice does not open a modal');
 await page.getByLabel('画质',{exact:true}).selectOption('high-quality');
 await page.getByRole('status').getByRole('button',{name:'重新应用配置',exact:true}).click();
 await dialog.getByText('按当前设置覆盖配置手改，无备份。',{exact:true}).waitFor();
 await confirm('取消');await dialog.waitFor({state:'hidden'});
 assert(await page.getByRole('status').getByText('预设已更新',{exact:true}).isVisible());
 await page.getByRole('status').getByRole('button',{name:'重新应用配置',exact:true}).click();
 await confirm('重新应用配置');await dialog.getByText('操作完成。',{exact:true}).first().waitFor();await close();
 assert.equal((await page.evaluate(()=>__preview.report())).presetStatus,null);
 assert.equal(await page.getByLabel('画质',{exact:true}).inputValue(),'high-quality');
 await scenario('preset-newer');
 await page.getByText('此预设需要更新版本的 MpvKit。请先更新应用。',{exact:true}).waitFor();
 assert(await page.getByLabel('画质',{exact:true}).isDisabled());
 await button('高级选项').click();assert(await button('重新应用配置').isDisabled());
 assert(await button('一键卸载').isEnabled());assert(await button('设置').isEnabled());
 await scenario('ready');
 const extras=page.getByRole('region',{name:'播放增强',exact:true});
 for(const [value,statuses] of [['fresh',['未安装','未安装','未安装']],['partial',['已就绪','需要修复','需要修复']],['broken',['需要修复','已就绪','已就绪']],['ready',['已就绪','已就绪','已就绪']]]){
  await scenario(value);
  assert.deepEqual(await extras.locator('.row-control').allTextContents(),statuses);
  for(const label of ['uosc','thumbfast','霞鹜文楷屏幕阅读版'])assert(await extras.getByText(label,{exact:true}).isVisible());
  assert.equal(await page.getByRole('button',{name:'组件明细',exact:true}).count(),0);
 }
 for(const language of ['zh-Hans','en']){
  await button('设置').click();await page.getByLabel('界面语言',{exact:true}).selectOption(language);
  const settings=language==='en'?'Settings':'设置',back=language==='en'?'Back':'返回';
  for(const theme of ['light','dark']){
   await page.getByLabel(language==='en'?'Appearance mode':'明暗模式',{exact:true}).selectOption(theme);
   for(const size of [{width:480,height:600},{width:560,height:760},{width:720,height:800}]){
    await page.setViewportSize(size);
    for(const scale of ['', '200%']){
     await page.evaluate(scale=>document.documentElement.style.fontSize=scale,scale);
     assert(await viewport.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'settings overflow');
     await alignedControls();
     await buttonTextSafe();
     const core=page.locator('[data-component=mpv]');
     assert.deepEqual(await core.getByRole('button').allTextContents(),language==='en'?['Update','Uninstall']:['更新','卸载']);
     if(theme==='dark'&&!scale){
      const colors=await core.locator('.mantine-Badge-root').evaluateAll(items=>items.map(e=>{const c=getComputedStyle(e);return [c.backgroundColor,c.color,c.borderRadius,c.fontWeight];}));
      assert.deepEqual(colors,[['rgba(255, 255, 255, 0.08)','rgb(201, 201, 201)','4px','500'],['rgba(203, 166, 247, 0.14)','rgb(203, 166, 247)','4px','500']]);
     }
     await page.screenshot({path:path.join(output,`settings-${language}-${theme}-${size.width}-${scale?'200':'100'}.png`),animations:'disabled'});
     await button(back).click();await page.getByLabel(language==='en'?'Quality':'画质',{exact:true}).waitFor();
     assert(await viewport.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'configuration overflow');
     await alignedControls();
     await buttonTextSafe();
     assert(await page.locator('.save-bar').evaluate(e=>e.scrollWidth<=e.clientWidth+1&&e.getBoundingClientRect().bottom<=innerHeight+1));
     await page.screenshot({path:path.join(output,`${language}-${theme}-${size.width}-${scale?'200':'100'}.png`),animations:'disabled'});
     if(size.width===480&&scale){
      await button(language==='en'?'Advanced options':'高级选项').click();
      await button(language==='en'?'Reapply configuration':'重新应用配置').click();await dialog.locator('.changes').waitFor({state:'attached'});
      await buttonTextSafe();
      assert(await page.locator('.mantine-Modal-inner').evaluate(e=>e.scrollHeight<=e.clientHeight+1),'task modal has no outer native scrollbar');
      assert(await dialog.locator('.task-footer').evaluate(e=>e.getBoundingClientRect().bottom<=innerHeight),'task footer stays visible');
      await page.screenshot({path:path.join(output,`dialog-${language}-${theme}-200.png`),animations:'disabled'});
      await confirm(language==='en'?'Cancel':'取消');await dialog.waitFor({state:'hidden'});
     }
     await button(settings).click();
    }
   }
  }
  await page.evaluate(()=>document.documentElement.style.fontSize='');await button(back).click();
 }
 await page.emulateMedia({reducedMotion:'no-preference'});await button('Settings').click();assert.equal(await page.locator('.page-content').evaluate(e=>getComputedStyle(e).transitionDuration),'0.2s');
 await page.setViewportSize({width:480,height:600});
 assert(await viewport.evaluate(e=>e.scrollHeight>e.clientHeight),'settings fixture overflows vertically');
 await page.locator('.page-scroll .mantine-ScrollArea-thumb').waitFor({state:'visible'});
 await viewport.focus();await page.keyboard.press('End');await page.waitForTimeout(400);
 assert(await viewport.evaluate(e=>e.scrollTop>0),'keyboard scroll works');
 await page.screenshot({path:path.join(output,'scrollbar.png'),animations:'disabled'});
 await page.emulateMedia({reducedMotion:'reduce',forcedColors:'active'});await button('Back').click();assert.equal(await page.locator('.page-content').evaluate(e=>getComputedStyle(e).transitionDuration),'0s');
 await page.screenshot({path:path.join(output,'forced-colors.png'),animations:'disabled'});
 await page.emulateMedia({forcedColors:'none'});
 await page.setViewportSize({width:1040,height:760});
 await page.evaluate(()=>{__preview.wingetMissing=true;__preview.autoUpdate=true;});
 await scenario('no-core');
 for(const selector of ['.page-heading','.save-bar > div']){
  const box=await page.locator(selector).boundingBox();
  assert.equal(box.width,720);assert(Math.abs(box.x+box.width/2-520)<2);
 }
 await button('一键安装').click();
 const store=button('获取应用安装程序');
 await store.click();assert(await page.evaluate(()=>__preview.storeOpened));
 assert(await dialog.getByRole('alert').isVisible());
 assert.equal(await dialog.evaluate(e=>getComputedStyle(e).borderRadius),'8px');
 await page.clock.fastForward(3500);
 await dialog.locator('header').getByRole('button',{name:'关闭'}).click();
 await dialog.waitFor({state:'hidden'});
 await button('设置').click();await button('查看更新').click();
 await dialog.getByText('0.2.3',{exact:true}).waitFor();
 const notes=dialog.locator('section.update-notes');
 assert.equal(await notes.locator('h2,h3').count(),2);
 assert.equal(await notes.locator('li').count(),2);
 assert.equal(await notes.locator('strong').innerText(),'MPV');
 assert.equal(await notes.locator('code').innerText(),'mpv.conf');
 assert.equal(await notes.locator('img').count(),0);
 await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});
 for(const query of ['?updateFailure=verify','?updates=linux','']){
  await page.goto(pathToFileURL(path.join(output,'preview.html')).href+query);
  await page.locator('main[aria-busy=false]').waitFor();
  if(query.includes('linux')){
   await button('设为默认播放器').click();await dialog.getByText('other.desktop').waitFor();
   await confirm('取消');await dialog.waitFor({state:'hidden'});assert.equal(await page.evaluate(()=>__preview.counts.confirm),0);
   await page.evaluate(()=>__preview.videoFailure=true);
   await button('设为默认播放器').click();await confirm('设为默认播放器');await dialog.getByRole('alert').waitFor();
   assert(await dialog.getByRole('button',{name:'默认应用设置'}).isEnabled());
   await page.evaluate(()=>__preview.videoFailure=false);
   await confirm('重新准备');await confirm('设为默认播放器');await dialog.getByText('操作完成。').waitFor();await close();
   await button('已是默认播放器').waitFor();
  }
  await page.evaluate(()=>__preview.autoUpdate=true);
  await button('设置').click();await button('检查更新').click();
  if(query.includes('linux')){
   await confirm('下载更新');await dialog.getByText('安装预览',{exact:true}).waitFor();
   assert.equal(await page.evaluate(()=>__preview.counts.appInstalls),0);
   await confirm('安装');
  }else {
   await page.evaluate(()=>__preview.setAppearance(true,true));
   await page.locator('html[data-mantine-color-scheme=dark]').waitFor();
   await checkPrimary(dialog.getByRole('button',{name:'下载并安装',exact:true}));
   await confirm('下载并安装');
  }
  if(query.includes('verify'))await dialog.getByRole('alert').waitFor();
  else await dialog.getByText('已更新，正在重启…',{exact:true}).waitFor();
  assert.equal(await page.evaluate(()=>__preview.counts.appInstalls),query.includes('verify')?0:1);
 }
 assert.deepEqual(errors,[]);assert.deepEqual(requests,[]);
 console.log('PASS: two pages, pre-edit/drafts, one confirmation including missing core, combined configuration, save, full uninstall, GitHub attribution, removed legacy UI, 480/560/720, bilingual light/dark, 200% text and motion.');
}finally{await browser.close();}
