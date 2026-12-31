import {writeFileSync} from 'fs';const o=process.argv[2],J=[];
const W=[['nav','nav',''],['strip','strip','www.'],['A-s','start','www.'],['devi','mid','devi'],['ant','mid','ant'],['art','mid','art'],['com','last','.com'],['com-s','end','.com'],['wiki','mid','wiki'],['pedia','mid','pedia'],['org','last','.org'],['org-s','end','.org']];
for(const[n,part,text]of W)for(const turn of[0,90])(!process.argv[4]||process.argv[4].split(',').includes(n))&&J.push({kind:'wagon',part,text,turn,out:`${o}/w-${n}-${turn}.webp`,q:.9});
for(const[n,text]of[['all-da','www.deviantart.com'],['all-wiki','www.wikipedia.org']])for(const small of[0,1])for(const turn of[0,90])J.push({kind:'whole',text,small,turn,out:`${o}/w-${n}${small?'-s':''}-${turn}.webp`,q:.9});
for(const t of[0,90])J.push({kind:'arm',turn:t,out:`${o}/arm-${t}.webp`});
for(const k of['cap','housing','cradle','booth','server'])J.push({kind:k,out:`${o}/${k}.webp`});
writeFileSync(process.argv[3],JSON.stringify(J));
