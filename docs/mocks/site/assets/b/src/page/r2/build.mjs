import {readFileSync as r,writeFileSync as w} from 'fs';
const road=r('road.js','utf8');
const {line,strips,slots,stillTrain,barrier,posts,armShade,armImg,capImg,server,label,picture,PIVOT}=new Function(road+';return{line,strips,slots,stillTrain,barrier,posts,armShade,armImg,capImg,server,label,picture,PIVOT}')();
// ---- the story as strips of road (no motion, or no JavaScript)
const RW=110,YR=95,D='#5e1020';
const strip=(cut)=>{const o=line(-3000,YR).to(4000,YR).done(),P=RW*.657,d=RW*.343,x0=500+RW*.62;const L=[];for(let k=-40;k<40;k++)if(!cut||k)L.push([3000+x0+k*P-d/2,3000+x0+k*P+d/2]);
 const dd=cut?`M-3000 ${YR}H${x0-P/2}M${x0+P/2} ${YR}H4000`:o.d;return strips(dd,RW,'crimson')+slots(o,L,RW,'crimson')};
const gate=shut=>{if(shut)return barrier(500,YR,RW);const py=YR-PIVOT*RW;return posts(500,YR,RW)+armShade(500,py,RW,0)+`<g transform="translate(500 ${py})">${armImg(RW,0)}</g>`+capImg(500,py,RW)};
const booth=(name,v)=>{const x=100,y=195,W=372,H=174,k=W/3;return `${picture('booth',x-.4*k,y-.4*k,3.8*k,2.2*k)}`+label('Your internet provider reads',x+30,y+48,18,'#fff','start',500)+label(name,x+30,y+88,30,'#fff','start',800)+label(v,x+30,y+128,18,'#fff','start',700)};
const still=(b,shut,p,cut,alt,vx=0)=>`<svg viewBox="${vx} -20 640 ${p?430:190}" role="img" aria-label="${alt}">${strip(cut)}${p}${vx?'':gate(shut)}${b}</svg>`;
const f=RW*.62/2.85,F=500-RW*.2;
const S=[
['Your provider reads the name of every site.','Most names go straight through.',still(stillTrain('wiki',F,YR,f),false,booth('www.wikipedia.org','Not on its list. It lets it pass.'),false,'Wikipedia’s address at an open barrier')],
['Then you open DeviantArt.','Its name is read on the way, like all the others.',still(stillTrain('da',F,YR,f),false,booth('www.deviantart.com','On its list.'),false,'DeviantArt’s address at the barrier while its name is read')],
['The connection is cut.','Your browser says “This site can’t be reached. The connection was reset.”',still(stillTrain('da',F-12,YR,f),true,booth('www.deviantart.com','On its list. It cuts the connection.'),true,'The barrier is shut and the road behind it is cut')],
['Press Connect in Raasta.','It finds a method that opens your test sites.','<figure><img src="assets/app/main-off-light.webp" width="720" height="768" alt="The Raasta window: Off, with a big Connect button"><img src="assets/app/main-connected-light.webp" width="720" height="768" alt="The Raasta window: Connected"></figure>'],
['Raasta changes how the connection starts.','The filter reads what comes and misses the name.',still(stillTrain('da',F,YR,f*.97,{split:1,G:14}),false,booth('www. devi ant art .com','Not a name on its list. It lets it pass.'),false,'DeviantArt’s address in pieces at an open barrier')],
['You’re through. The rest goes as usual.','Same road, same connection.',still(stillTrain('da',930,YR,f),false,'',false,'DeviantArt’s address, whole again, past the barrier',400)]];
const stills='<ol class="stills">'+S.map(([h,p,s])=>`\n<li><div><h2>${h}</h2><p>${p}</p></div>${s}</li>`).join('')+'\n</ol>';
// ---- pictures of the fork and of the VPN's way, for a page without JavaScript
const dash=(o,from=0,to=1e9,keep=()=>1)=>{const P=RW*.657,d=RW*.343,L=[];for(let s=from;s<Math.min(to,o.len)-d;s+=P)if(keep(o.xy(s))&&keep(o.xy(s+d)))L.push([s,s+d]);return L};
const cx=320,xa=160,xb=480,ys=70,yt=300,h=(yt-ys)*.52,A=line(cx,-60).to(cx,ys).bend(cx,ys+h,xa,yt-h,xa,yt).to(xa,620).done(),B=line(cx,ys-30).to(cx,ys).bend(cx,ys+h,xb,yt-h,xb,yt).to(xb,430).done();
const apart=q=>q[1]<ys-8||2*Math.abs(q[0]-cx)>RW*1.02,only=q=>q[1]>ys&&apart(q);
const forkPic=`<svg class="pic" viewBox="0 0 640 560" role="img" aria-label="The road splits in two. One way goes on; the other ends at a shut barrier.">${strips(A.d+B.d,RW,'deep')}${slots(A,dash(A,20,1e9,apart),RW,'deep')}${slots(B,dash(B,(B.len-13)%(RW*.657),1e9,only),RW,'deep')}${barrier(xb,430-RW*.42,RW,true)}</svg>`;
const M=line(100,-60).to(100,640).done(),V=line(100,-40).via([100,110,120],[540,110,120],[540,470,120],[100,470,120],[100,620]).done(),my=290;
const vpnPic=`<svg class="pic" viewBox="0 0 640 580" role="img" aria-label="With Raasta the road goes straight on. With a VPN it goes round through the VPN company’s server.">${strips(V.d,RW,'crimson','#6d1428','#360610')}${strips(M.d,RW,'crimson')}${slots(M,dash(M,30,1e9,q=>Math.abs(q[1]-my)>70),RW,'crimson')}${label('With',100,my-14,24,D)}${label('Raasta',100,my+14,24,D)}${label('With a VPN',330,110,24,'#fff')}${server(540,my,RW)}${label('The VPN',450,my-15,24,'#fff','end',600)}${label('company’s server',450,my+15,24,'#fff','end',600)}</svg>`;
const Q=[['How does it work?','Your browser says the site’s name out loud when it starts a secure connection (this is called SNI). Some providers run a filter (DPI) that reads it and cuts the connection. Raasta runs zapret2, a free engine that changes how those first packets look. After that, your traffic goes as usual.'],
['What does it send about me?','Nothing. It opens your test sites to check them, and from 0.0.2 it asks GitHub once a week whether there is an update. You can turn that off.'],
['What if I quit it?','The bypass stops with it and your connection goes direct, as before. The same if it crashes.'],
['My antivirus removed a file.','Raasta shows which one. Restore it from quarantine, then press Retry.'],
['How do I remove it?','Settings, Apps, Raasta, Uninstall. It removes the engine files and asks whether to delete your settings.'],
['Am I allowed to use it?','That depends on the rules where you live and your provider’s terms. Raasta can’t tell you.']];
const asks=Q.map(([q,a])=>`    <details><summary>${q}<svg viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="3" aria-hidden="true"><path d="M1 9h16"/><path class="v" d="M9 1v16"/></svg></summary><p>${a}</p></details>`).join('\n');
let js=r('page.js','utf8').replace('/*ROAD*/',()=>road);if(process.argv[2]==='final')js=js.replace(/\/\*DEV\*\/[^]*?\/\*\/DEV\*\//g,'');
const out=process.argv[3]||new URL('../../../../../b.html',import.meta.url);
let t=r('src.html','utf8').replace('<!--STILLS-->',()=>stills).replace('<!--ASKS-->',()=>asks).replace('<!--FORK-->',()=>forkPic).replace('<!--VPN-->',()=>vpnPic).replace('/*JS*/',()=>js);
w(out,t);console.log('built',t.length);
