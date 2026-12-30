// node render.mjs '<job json>' out.png   or   node render.mjs jobs.json   ([{...job, out}])
// Drives your own Chrome, headless, with the graphics card. Needs nothing installed.
import {spawn} from 'child_process';import {mkdtempSync,writeFileSync,rmSync,readFileSync} from 'fs';import {join,dirname,resolve} from 'path';import {tmpdir} from 'os';import {fileURLToPath,pathToFileURL} from 'url';
const here=dirname(fileURLToPath(import.meta.url));const a=process.argv.slice(2);
const jobs=a[0].endsWith('.json')?JSON.parse(readFileSync(a[0])):[{...JSON.parse(a[0]),out:a[1]}];
const dir=mkdtempSync(join(tmpdir(),'raasta-render-'));const chrome=process.env.CHROME||'C:/Program Files/Google/Chrome/Application/chrome.exe';
const c=spawn(chrome,['--headless=new','--remote-debugging-port=0','--user-data-dir='+dir,'--no-first-run','--use-angle=d3d11','--enable-gpu','--ignore-gpu-blocklist','--allow-file-access-from-files','--disable-background-timer-throttling','--disable-renderer-backgrounding','about:blank'],{stdio:['ignore','ignore','pipe']});
const ws=await new Promise(r=>{let b='';c.stderr.on('data',d=>{b+=d;const m=b.match(/ws:\/\/[^\s]+/);if(m)r(m[0])})});
const t=(await(await fetch(`http://127.0.0.1:${new URL(ws).port}/json`)).json()).find(x=>x.type==='page');
const s=new WebSocket(t.webSocketDebuggerUrl);await new Promise(r=>s.onopen=r);let id=0;const p={};
s.onmessage=e=>{const m=JSON.parse(e.data);if(m.id)p[m.id](m.result??m.error);else if(m.method==='Runtime.exceptionThrown')console.log('EXC',m.params.exceptionDetails.exception?.description||m.params.exceptionDetails.text);else if(m.method==='Runtime.consoleAPICalled')console.log('>',m.params.args.map(a=>a.value).join(' '))};
const S=(method,params={})=>new Promise(r=>{p[++id]=r;s.send(JSON.stringify({id,method,params}))});
const ev=async x=>{const r=await S('Runtime.evaluate',{expression:x,awaitPromise:true,returnByValue:true});return r.result?.value??('ERR '+JSON.stringify(r))};
await S('Page.enable');await S('Runtime.enable');
for(const j of jobs){await S('Page.navigate',{url:pathToFileURL(join(here,'render.html')).href});await new Promise(r=>setTimeout(r,700));const t0=Date.now();
  const r=await ev(`run(${JSON.stringify(j)})`);if(r!=='ok'){console.log(r);continue}
  const d=await ev('window.out');writeFileSync(resolve(j.out),Buffer.from(d.split(',')[1],'base64'));console.log(j.out,((Date.now()-t0)/1000).toFixed(1)+' s',await ev('JSON.stringify({gpu:window.gpu,trace:window.secs,tris:window.tris,info:window.info})'))}
await S('Browser.close').catch(()=>{});await new Promise(r=>setTimeout(r,600));try{c.kill()}catch{}try{rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:200})}catch{}process.exit(0);
