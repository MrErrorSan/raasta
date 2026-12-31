// node layers.mjs   renders every picture the page uses into ../ and writes ../layers.json (sizes in metres, origins)
import {writeFileSync,readFileSync} from 'fs';import {execFileSync} from 'child_process';import {dirname,join} from 'path';import {fileURLToPath} from 'url';import {tmpdir} from 'os';
const here=dirname(fileURLToPath(import.meta.url)),out=join(here,'..');const q=+(process.argv[2]||1);const only=process.argv[3];
const J=[];const add=(o,ppu,span,ar,at,spp,x)=>J.push({kind:'shot',type:'webp',q:.8,trim:1,w:Math.round(span*ppu),h:Math.round(span*ppu*ar),span,at,spp:Math.max(8,spp*q|0),...x,out:join(out,o+'.webp')});
add('truck',165,12,.78,[.9,1.6,-1],900,{parts:['truck']});
add('hero',172,12,.72,[.3,1.9,0],1000,{parts:['hero'],yaw:21,el:8});
add('back',145,12,.86,[-.2,1.7,-.4],900,{parts:['truck'],yaw:148,light:{dir:[.35,.72,-.70]}});
add('booth',160,11,.8,[-3.4,1.4,-.8],900,{parts:['booth','post']});
add('rest',160,5,1,[2.2,.5,-.4],600,{parts:['rest']});
for(let i=0;i<12;i++)add('arm'+i,130,13,1,[0,2,-1],420,{parts:['arm'],deg:i*7.2});
add('yes',90,18,.8,[.9,1.4,-.6],1200,{parts:['yes'],yaw:-35,ground:-.14,light:{dir:[-.12,.80,.72]}});
add('closed',62,21,.86,[-1.2,1.4,-.4],1500,{parts:['closed'],ground:-.14});
add('wrongway',62,23,.8,[2.2,1.2,.8],1500,{parts:['wrongway'],ground:-.14});
J.push({kind:'wheels',type:'webp',q:.86,w:2400,h:1872,span:12,at:[.9,1.6,-1],spp:Math.max(8,900*q|0),out:join(out,'wheels.webp')});
J.push({kind:'disc',type:'webp',q:.86,w:160,h:160,out:join(out,'disc.webp')});
for(const n of['deviantart.com','wikipedia.org'])J.push({kind:'letters',name:n,type:'webp',q:.9,w:Math.round(4.2*220),h:Math.round(3*220),span:4.2,at:[-.0,3.4,2.4],spp:Math.max(8,500*q|0),out:join(out,'name-'+n.split('.')[0]+'.webp')});
J.push({kind:'geo',out:join(tmpdir(),'geo.png')});
const jobs=only?J.filter(j=>only.split(',').some(n=>j.out.includes(n))||j.kind==='geo'):J;const f=join(tmpdir(),'raasta-jobs.json');writeFileSync(f,JSON.stringify(jobs));
const log=execFileSync(process.execPath,[join(here,'render.mjs'),f],{encoding:'utf8',maxBuffer:1e8});
let M={};try{M=JSON.parse(readFileSync(join(out,'layers.json')))}catch{}
for(const l of log.trim().split('\n')){const m=l.match(/^(.*?) ([\d.]+) s (\{.*\})$/);if(!m){console.log(l);continue}const n=m[1].split(/[\\/]/).pop().replace(/\.\w+$/,'');M[n]=JSON.parse(m[3]).info;console.log(n,m[2]+' s')}
writeFileSync(join(out,'layers.json'),JSON.stringify(M));
