// node stills.mjs   photographs the end of each step, for visitors without JavaScript or with reduced motion
import {spawn} from 'child_process';import {mkdtempSync,writeFileSync,rmSync} from 'fs';import {join,dirname} from 'path';import {tmpdir} from 'os';import {fileURLToPath,pathToFileURL} from 'url';
const here=dirname(fileURLToPath(import.meta.url)),page=pathToFileURL(join(here,'../../../c.html')).href;
const dir=mkdtempSync(join(tmpdir(),'raasta-stills-'));const c=spawn(process.env.CHROME||'C:/Program Files/Google/Chrome/Application/chrome.exe',['--headless=new','--remote-debugging-port=0','--user-data-dir='+dir,'--no-first-run','--hide-scrollbars','about:blank'],{stdio:['ignore','ignore','pipe']});
const ws=await new Promise(r=>{let b='';c.stderr.on('data',d=>{b+=d;const m=b.match(/ws:\/\/[^\s]+/);if(m)r(m[0])})});const t=(await(await fetch(`http://127.0.0.1:${new URL(ws).port}/json`)).json()).find(x=>x.type==='page');
const s=new WebSocket(t.webSocketDebuggerUrl);await new Promise(r=>s.onopen=r);let id=0;const p={};s.onmessage=e=>{const m=JSON.parse(e.data);if(m.id)p[m.id](m.result??m.error)};const S=(method,params={})=>new Promise(r=>{p[++id]=r;s.send(JSON.stringify({id,method,params}))});const zz=n=>new Promise(r=>setTimeout(r,n));
await S('Page.enable');
for(const[suf,w,h,dpr,top,ch]of[['',1280,800,1,150,650],['-small',390,844,2,216,610]]){await S('Emulation.setDeviceMetricsOverride',{width:w,height:h,deviceScaleFactor:dpr,mobile:w<700});
  for(let i=1;i<=6;i++){await S('Page.navigate',{url:'about:blank'});await S('Page.navigate',{url:`${page}#still=${i}-bare`});await zz(1100);
    await S('Runtime.evaluate',{expression:"document.querySelector('.stage').scrollIntoView({behavior:'instant'})"});await zz(500);
    const y=(await S('Runtime.evaluate',{expression:"document.querySelector('.stage').getBoundingClientRect().top+scrollY",returnByValue:true})).result.value;
    const r=await S('Page.captureScreenshot',{format:'webp',quality:82,clip:{x:0,y:y+top,width:w,height:ch,scale:1},captureBeyondViewport:true});writeFileSync(join(here,`../still-${i}${suf}.webp`),Buffer.from(r.data,'base64'))}}
await S('Browser.close').catch(()=>{});await zz(500);try{c.kill()}catch{}try{rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:200})}catch{}process.exit(0);
